"""Shared fixtures: an isolated SQLite database per test and an authenticated client."""

import os
import tempfile

_TMP = tempfile.mkdtemp(prefix="localrun-tests-")
os.environ["DATA_PATH"] = os.path.join(_TMP, "data")
os.environ["STORAGE_PATH"] = os.path.join(_TMP, "storage")
os.environ.setdefault("JWT_SECRET_KEY", "test-secret")
os.makedirs(os.environ["DATA_PATH"], exist_ok=True)
os.makedirs(os.environ["STORAGE_PATH"], exist_ok=True)

import pytest  # noqa: E402
from fastapi.testclient import TestClient  # noqa: E402
from sqlmodel import SQLModel  # noqa: E402

import app.models  # noqa: E402,F401
from core.database import engine  # noqa: E402
from database.seeders import DatabaseSeeder  # noqa: E402
from main import create_app  # noqa: E402

assert _TMP in str(engine.url), "tests must never touch the real database"

ADMIN_PASSWORD = "s3cret-pass"


@pytest.fixture(autouse=True)
def fresh_db():
    """Recreate the schema and seed data before every test."""
    SQLModel.metadata.drop_all(engine)
    SQLModel.metadata.create_all(engine)
    DatabaseSeeder.run()
    yield


@pytest.fixture
def client():
    """Test client without lifespan (no bootstrap, no Docker)."""
    return TestClient(create_app())


@pytest.fixture
def completed_setup(client):
    """Complete the initial setup with a known password."""
    response = client.post(
        "/setup/complete",
        json={
            "installation_name": "test",
            "new_password": ADMIN_PASSWORD,
            "new_password_confirmation": ADMIN_PASSWORD,
        },
    )
    assert response.status_code == 200, response.text
    return response


@pytest.fixture
def auth_headers(client, completed_setup):
    """Bearer header for the admin user."""
    response = client.post("/auth/login", json={"password": ADMIN_PASSWORD})
    assert response.status_code == 200, response.text
    return {"Authorization": f"Bearer {response.json()['access_token']}"}
