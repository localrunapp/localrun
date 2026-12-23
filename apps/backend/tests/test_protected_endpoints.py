import pytest
from starlette.websockets import WebSocketDisconnect

SOCKETS = ["/ws/terminal/client?server_id=abc", "/system/logs/stream"]


@pytest.mark.parametrize("path", SOCKETS)
@pytest.mark.parametrize("token", [None, "not-a-token"])
def test_socket_rejects_anonymous_clients(client, completed_setup, path, token):
    if token:
        path += ("&" if "?" in path else "?") + f"token={token}"
    with pytest.raises(WebSocketDisconnect) as error:
        with client.websocket_connect(path) as socket:
            socket.receive_json()
    assert error.value.code == 1008


@pytest.mark.parametrize("path", SOCKETS)
def test_socket_accepts_a_valid_token(client, auth_headers, path):
    token = auth_headers["Authorization"].removeprefix("Bearer ")
    path += ("&" if "?" in path else "?") + f"token={token}"
    with client.websocket_connect(path) as socket:
        assert socket.receive_json()["type"] in ("status", "initial_logs")


@pytest.mark.parametrize(
    "method,path",
    [
        ("GET", "/system/logs"),
        ("GET", "/system/logs/recent"),
        ("GET", "/system/logs/stats"),
        ("DELETE", "/system/logs"),
        ("POST", "/api/v1/update/docker"),
        ("GET", "/api/v1/update/check"),
    ],
)
def test_endpoint_requires_login(client, completed_setup, method, path):
    assert client.request(method, path).status_code in (401, 403)


@pytest.mark.parametrize(
    ("method", "path"),
    [
        ("GET", "/analytics/tunnel/any"),
        ("GET", "/analytics/tunnel/any/realtime"),
        ("DELETE", "/analytics/cleanup"),
    ],
)
def test_tunnel_analytics_require_login(client, method, path):
    assert client.request(method, path).status_code == 401


def test_cloudflare_token_is_not_accepted_in_the_url(client, auth_headers):
    response = client.post("/providers/cloudflare/test?token=secret", headers=auth_headers)
    assert response.status_code == 422
