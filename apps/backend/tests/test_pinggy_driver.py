import itertools
from types import SimpleNamespace

import docker
import pytest

from app.integrations.pinggy import pinggy_driver
from core.tunnel_driver import TunnelConfig, TunnelCreationException

BANNER = (
    "You are not authenticated.\n"
    "Your tunnel will expire in 60 minutes. Upgrade to Pinggy Pro. https://dashboard.pinggy.io\n"
)


class FakeContainer:
    id = "0123456789abcdef"
    status = "running"

    def __init__(self, output):
        self.output, self.removed = output, False

    def logs(self, tail=50):
        return self.output.encode()

    def reload(self):
        pass

    def stop(self, timeout=None):
        pass

    def remove(self, force=False):
        self.removed = True


@pytest.fixture
def start(monkeypatch):
    """Create a tunnel whose container prints the given output."""

    async def run(output, **options):
        container, calls = FakeContainer(output), {}

        def get(name):
            raise docker.errors.NotFound("missing")

        def create(*args, **kwargs):
            calls.update(kwargs)
            return container

        client = SimpleNamespace(
            containers=SimpleNamespace(get=get, run=create), images=SimpleNamespace(pull=lambda image: None)
        )
        monkeypatch.setattr(pinggy_driver.docker, "from_env", lambda: client)
        driver = pinggy_driver.PinggyDriver()
        config = TunnelConfig(port=3000, provider="pinggy", service_id="service-1", **options)
        return container, calls, driver.create_tunnel(config)

    return run


@pytest.mark.parametrize("url", [
    "https://jkpxs-203-0-113-9.run.pinggy-free.link",
    "https://vyksn-203-0-113-9.free.pinggy.net",
    "https://rnabc-203-0-113-9.a.free.pinggy.link",
    "https://mysite.a.pinggy.link",
])
async def test_public_url_is_read_from_the_output(start, url):
    _, _, creation = await start(BANNER + url + "\n")
    assert (await creation).public_url == url


async def test_password_reaches_the_container(start):
    _, calls, creation = await start("https://mysite.a.pinggy.link", password="open-sesame")
    await creation
    assert calls["environment"]["TUNNEL_PASSWORD"] == "open-sesame"


async def test_container_is_removed_when_no_url_appears(start, monkeypatch):
    clock = itertools.count(0, 20)
    monkeypatch.setattr(pinggy_driver.time, "time", lambda: next(clock))
    monkeypatch.setattr(pinggy_driver.asyncio, "sleep", lambda seconds: _done())
    container, _, creation = await start(BANNER)
    with pytest.raises(TunnelCreationException):
        await creation
    assert container.removed


async def _done():
    return None
