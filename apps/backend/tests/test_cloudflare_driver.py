from types import SimpleNamespace

import pytest

from app.integrations.cloudflare import tunnel_driver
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


def config(host="localhost"):
    return TunnelConfig(port=3000, protocol="http", host=host, service_id="service-1")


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
