import docker
import pytest

from app.services.tunnel_service import TunnelService
from core.tunnel_driver import TunnelInfo, TunnelStatus
from tests.test_services import create_service


class FakeDriver:
    """In-memory tunnel driver."""

    def __init__(self):
        self.running = {}

    async def create_tunnel(self, config):
        info = TunnelInfo(
            tunnel_id=f"quick-{config.port}",
            public_url=f"https://fake-{config.port}.trycloudflare.com",
            local_target=f"{config.host}:{config.port}",
            port=config.port,
            status=TunnelStatus.RUNNING,
            provider="cloudflare",
            protocol=config.protocol,
            process_id="abc123",
        )
        self.running[config.port] = info
        return info

    async def stop_tunnel(self, port, service_id=None):
        return self.running.pop(port, None) is not None


@pytest.fixture
def fake_driver(monkeypatch):
    driver = FakeDriver()
    monkeypatch.setattr(TunnelService, "resolve", staticmethod(lambda provider, protocol: driver))
    monkeypatch.setattr(
        TunnelService,
        "_running_tunnels",
        staticmethod(lambda: {(info.provider, port) for port, info in driver.running.items()}),
    )
    return driver


def test_start_and_stop_quick_tunnel(client, auth_headers, fake_driver):
    service = create_service(client, auth_headers)
    started = client.post(f"/services/{service['id']}/start", headers=auth_headers)
    assert started.status_code == 200, started.text
    running = client.get(f"/services/{service['id']}", headers=auth_headers).json()
    assert running["status"] == "running"
    assert running["public_url"] == "https://fake-3000.trycloudflare.com"

    stopped = client.post(f"/services/{service['id']}/stop", headers=auth_headers)
    assert stopped.status_code == 200, stopped.text
    assert client.get(f"/services/{service['id']}", headers=auth_headers).json()["status"] == "stopped"
    assert fake_driver.running == {}


def test_sync_marks_dead_tunnel_as_stopped(client, auth_headers, fake_driver):
    service = create_service(client, auth_headers)
    client.post(f"/services/{service['id']}/start", headers=auth_headers)
    fake_driver.running.clear()
    response = client.post("/services/sync", headers=auth_headers)
    assert response.status_code == 200, response.text
    assert client.get(f"/services/{service['id']}", headers=auth_headers).json()["status"] == "stopped"


def test_sync_marks_live_tunnel_as_running(client, auth_headers, fake_driver):
    service = create_service(client, auth_headers, port=4000)
    fake_driver.running[4000] = TunnelInfo(
        tunnel_id="quick-4000", public_url="https://x", local_target="localhost:4000",
        port=4000, status=TunnelStatus.RUNNING, provider="cloudflare", protocol="http",
    )
    client.post("/services/sync", headers=auth_headers)
    assert client.get(f"/services/{service['id']}", headers=auth_headers).json()["status"] == "running"


def test_sync_keeps_states_when_docker_is_down(client, auth_headers, fake_driver, monkeypatch):
    def fail():
        raise docker.errors.DockerException("down")

    service = create_service(client, auth_headers)
    client.post(f"/services/{service['id']}/start", headers=auth_headers)
    monkeypatch.setattr(TunnelService, "_running_tunnels", staticmethod(fail))
    assert client.post("/services/sync", headers=auth_headers).status_code == 200
    assert client.get(f"/services/{service['id']}", headers=auth_headers).json()["status"] == "running"
