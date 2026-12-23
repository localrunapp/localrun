SERVICE = {
    "name": "web",
    "protocol": "http",
    "port": 3000,
    "provider_key": "cloudflare",
    "healthcheck_enabled": False,
}


def create_service(client, headers, **overrides):
    response = client.post("/services", json={**SERVICE, **overrides}, headers=headers)
    assert response.status_code in (200, 201), response.text
    return response.json()


def test_requires_auth(client, completed_setup):
    assert client.get("/services").status_code == 401


def test_create_list_get(client, auth_headers):
    created = create_service(client, auth_headers)
    assert created["status"] == "stopped"
    listed = client.get("/services", headers=auth_headers).json()
    assert [service["id"] for service in listed] == [created["id"]]
    fetched = client.get(f"/services/{created['id']}", headers=auth_headers)
    assert fetched.status_code == 200


def test_duplicate_port_rejected(client, auth_headers):
    create_service(client, auth_headers)
    response = client.post("/services", json=SERVICE, headers=auth_headers)
    assert response.status_code == 400


def test_update_and_delete(client, auth_headers):
    created = create_service(client, auth_headers)
    updated = client.put(f"/services/{created['id']}", json={"name": "api"}, headers=auth_headers)
    assert updated.status_code == 200
    assert updated.json()["name"] == "api"
    deleted = client.delete(f"/services/{created['id']}", headers=auth_headers)
    assert deleted.status_code in (200, 204)
    assert client.get(f"/services/{created['id']}", headers=auth_headers).status_code == 404


def test_active_route_is_not_shadowed(client, auth_headers):
    assert client.get("/services/active", headers=auth_headers).status_code == 200
