from types import SimpleNamespace

import pytest

from app.integrations.cloudflare import tunnel_driver
from app.services.tunnel_service import TunnelService
from core.tunnel_driver import TunnelConfig, TunnelCreationException

URL = "https://some-words.trycloudflare.com"


class FakeContainer:
    id = "0123456789abcdef"
    status = "running"
    attrs = {"Args": []}

    def __init__(self, name, labels, logs):
        self.name, self.labels, self._logs, self.removed = name, labels, logs, False

    def logs(self, tail=100):
        return self._logs.encode()

    def remove(self, force=False):
        self.removed = True


class FakeContainers:
    """Minimal Docker API that filters by label like the daemon does."""

    def __init__(self):
        self.items, self.logs, self.environment = [], f"INF |  {URL}  |", None

    def get(self, name):
        raise tunnel_driver.NotFound("missing")

    def run(self, image, name, labels, environment, **kwargs):
        self.environment = environment
        self.items.append(FakeContainer(name, labels, self.logs))
        return self.items[-1]

    def list(self, filters=None):
        wanted = filters["label"]
        wanted = [wanted] if isinstance(wanted, str) else wanted
        return [
            item for item in self.items
            if not item.removed and all(item.labels.get(label.split("=")[0]) == label.split("=")[1] for label in wanted)
        ]


@pytest.fixture
def containers(monkeypatch):
    fake = FakeContainers()
    monkeypatch.setattr(tunnel_driver, "docker_client", SimpleNamespace(containers=fake))
    monkeypatch.setattr(tunnel_driver.CloudflaredHTTPDriver, "get_cloudflared_container", lambda self: None)
    return fake


def config(host="localhost", **options):
    return TunnelConfig(port=3000, protocol="http", host=host, service_id="service-1", **options)


@pytest.mark.parametrize("host,target", [
    ("localhost", "host.docker.internal"),
    ("127.0.0.1", "host.docker.internal"),
    ("192.168.1.20", "192.168.1.20"),
])
async def test_loopback_targets_reach_the_docker_host(containers, host, target):
    info = await tunnel_driver.CloudflaredHTTPDriver().create_tunnel(config(host))
    assert info.public_url == URL
    assert containers.environment["TARGET_HOST"] == target


async def test_created_tunnel_is_listed_until_it_stops(containers):
    driver = tunnel_driver.CloudflaredHTTPDriver()
    await driver.create_tunnel(config())
    assert [tunnel.port for tunnel in await driver.list_active_tunnels()] == [3000]
    assert await driver.stop_tunnel(3000, service_id="service-1") is True
    assert await driver.list_active_tunnels() == []


async def test_missing_url_fails_instead_of_inventing_one(containers, monkeypatch):
    monkeypatch.setattr(tunnel_driver.CloudflaredHTTPDriver, "get_quick_tunnel_url", lambda *args: None)
    with pytest.raises(TunnelCreationException):
        await tunnel_driver.CloudflaredHTTPDriver().create_tunnel(config())
    assert containers.items[0].removed


async def test_unreachable_docker_is_an_error_not_an_empty_list(monkeypatch):
    monkeypatch.setattr(tunnel_driver, "docker_client", None)
    with pytest.raises(AttributeError):
        await tunnel_driver.CloudflaredHTTPDriver().list_active_tunnels()


async def test_password_reaches_the_tunnel_container(containers):
    await tunnel_driver.CloudflaredHTTPDriver().create_tunnel(config(password="open-sesame"))
    assert containers.environment["TUNNEL_PASSWORD"] == "open-sesame"


async def test_password_on_own_domain_fails_instead_of_publishing_unprotected(containers):
    with pytest.raises(TunnelCreationException, match="password"):
        await tunnel_driver.CloudflaredHTTPDriver().create_tunnel(
            config(password="open-sesame", domain="example.com", subdomain="app")
        )
    assert containers.items == []


async def test_service_password_is_part_of_the_tunnel_config(monkeypatch):
    received = []

    class Driver:
        async def create_tunnel(self, tunnel_config):
            received.append(tunnel_config)
            return SimpleNamespace(public_url=URL, process_id="1")

    service = SimpleNamespace(
        id="service-1", provider_key="cloudflare", protocol="http", port=3000, host="localhost",
        domain="example.com", subdomain="app", tunnel_password="open-sesame", healthcheck_enabled=True,
        healthcheck_path="/", healthcheck_timeout=5, healthcheck_expected_status=200,
    )
    monkeypatch.setattr(TunnelService, "resolve", staticmethod(lambda provider, protocol: Driver()))
    await TunnelService().start_quick_tunnel(service)
    await TunnelService().start_named_tunnel(service)
    assert [item.password for item in received] == ["open-sesame", "open-sesame"]
