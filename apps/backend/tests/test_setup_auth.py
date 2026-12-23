from tests.conftest import ADMIN_PASSWORD


def test_status_requires_setup_on_fresh_install(client):
    body = client.get("/setup/status").json()
    assert body["requires_setup"] is True


def test_login_rejected_before_setup(client):
    response = client.post("/auth/login", json={"password": "placeholder_password"})
    assert response.status_code == 403


def test_setup_cannot_run_twice(client, completed_setup):
    response = client.post(
        "/setup/complete",
        json={
            "installation_name": "evil",
            "new_password": "attacker-pass",
            "new_password_confirmation": "attacker-pass",
        },
    )
    assert response.status_code == 409


def test_login_ok(client, completed_setup):
    response = client.post("/auth/login", json={"password": ADMIN_PASSWORD})
    assert response.status_code == 200
    assert response.json()["access_token"]


def test_login_wrong_password(client, completed_setup):
    response = client.post("/auth/login", json={"password": "nope"})
    assert response.status_code == 401


def test_me_with_token(client, auth_headers):
    response = client.get("/auth/me", headers=auth_headers)
    assert response.status_code == 200
    assert response.json()["username"] == "admin"


def test_me_with_invalid_token(client, completed_setup):
    response = client.get("/auth/me", headers={"Authorization": "Bearer not-a-token"})
    assert response.status_code == 401
