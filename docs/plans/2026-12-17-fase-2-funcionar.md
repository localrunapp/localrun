# Fase 2 — Que funcione: plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** que el flujo login → setup → crear servicio → túnel Quick de Cloudflare → URL pública → detener funcione en local y en Docker, cubierto por tests mínimos y con el CI del portal en verde.

**Architecture:** los arreglos van en el backend FastAPI (`apps/backend`) y en el arranque de la imagen (`docker/entrypoint.sh`). Los tests usan una base SQLite temporal por test y un driver de túnel falso, sin Docker ni red. Al final, el flujo real se verifica a mano contra Cloudflare.

**Tech Stack:** Python 3.11, FastAPI, SQLModel, pytest + pytest-asyncio (`asyncio_mode = "auto"`), uv, Docker (Alpine + supervisord).

Spec: `docs/specs/2026-12-17-monorepo-ui-mcp-design.md` › Fase 2.

---

## Contexto encontrado al revisar el código

- **Setup sin protección.** `POST /setup/complete` no pide autenticación y se puede ejecutar de nuevo después del setup. Cualquiera en la red puede cambiar la contraseña de `admin`.
- **Contraseña conocida antes del setup.** `UserSeeder` crea `admin` con la contraseña `placeholder_password`, y `login` la acepta mientras el setup no se complete.
- **Clave JWT por defecto.** Si no se define `JWT_SECRET_KEY`, se usa `your-secret-key-change-in-production`, y con eso cualquiera puede firmar tokens.
- **`sync_service_states` está en la clase equivocada.** Existe en `TunnelAgentService` (`app/infrastructure`, que nadie instancia), pero el controller usa `TunnelService` (`app/services/tunnel_service.py`). Por eso `POST /services/sync` y la sincronización al arrancar fallan.
- **8 nombres no definidos (ruff F821):**
  - `metrics.py`: falta `all_status_codes = {}`.
  - `cloudflare/tcp_driver.py`: nadie lo importa.
  - `ngrok/tcp_driver.py`: `TunnelService.resolve` lo importa para TCP y falla con `NameError`. `NgrokHTTPDriver` ya arma `ngrok <protocol>`, así que también sirve para TCP.
  - `domain.py`: falta el import de `Provider` en `TYPE_CHECKING`.
  - `network.py`: usa `ServiceInfo_detector`, que no existe.
- **Firma de `stop_tunnel` en ngrok.** `NgrokHTTPDriver.stop_tunnel(port)` no acepta `service_id`, pero `TunnelService.stop_quick_tunnel` se lo pasa, y eso da `TypeError`.
- **Orden de rutas.** `GET /services/active` está registrado después de `GET /services/{service_id}`, así que FastAPI intenta parsear `active` como UUID y responde 422.
- **Chequeo de updates.** `releases/latest` del monorepo puede ser un release `cli-v*` o `tunnel-agent-v*`, y `lstrip("v")` no quita el prefijo `portal-v`.
- **Permisos de Docker en la imagen.** El backend corre como el usuario `localrun`, que no pertenece al grupo dueño de `/var/run/docker.sock`. Da `PermissionError(13)` y no se pueden crear túneles.

## Archivos

| Archivo | Cambio |
|---|---|
| `apps/backend/tests/conftest.py` | Base temporal, seeders, cliente y token |
| `apps/backend/tests/test_setup_auth.py` | Nuevo: setup y login |
| `apps/backend/tests/test_services.py` | Nuevo: CRUD de servicios |
| `apps/backend/tests/test_tunnels.py` | Nuevo: start/stop/sync con driver falso |
| `apps/backend/tests/test_update_check.py` | Nuevo: tags con prefijo |
| `apps/backend/app/controllers/setup.py` | Rechazar un segundo setup |
| `apps/backend/app/controllers/auth.py` | Rechazar login antes del setup |
| `apps/backend/core/settings.py` | Clave JWT generada y persistida |
| `apps/backend/app/services/tunnel_service.py` | `sync_service_states`, ngrok TCP |
| `apps/backend/app/integrations/ngrok/http_driver.py` | `stop_tunnel(port, service_id=None)` |
| `apps/backend/routes/services.py` | `/active` antes de `/{service_id}` |
| `apps/backend/app/controllers/update.py` | Último release `portal-v*` |
| `apps/backend/app/controllers/metrics.py`, `app/models/domain.py`, `core/network.py` | F821 |
| `apps/backend/app/integrations/{cloudflare,ngrok}/tcp_driver.py` | Borrar |
| `docker/entrypoint.sh` | Grupo del socket de Docker |
| `.github/workflows/portal-ci.yml` | Sin cambios esperados; tiene que quedar en verde |

Comandos (desde `apps/backend`): `uv run pytest -q`, `uv run ruff check . --select E9,F63,F7,F82`.

---

### Task 1: Base de tests

**Files:**
- Modify: `apps/backend/tests/conftest.py`
- Test: `apps/backend/tests/test_setup_auth.py`

- [ ] **Step 1: Reemplazar `conftest.py`**

```python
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
```

Si las rutas están montadas bajo un prefijo (por ejemplo `/api`), revisar `routes/router.py` y `main.py` y ajustar las URLs de todos los tests de este plan. Comprobado al escribir el plan: `/setup/status` responde sin prefijo.

- [ ] **Step 2: Test de humo**

`apps/backend/tests/test_setup_auth.py`:

```python
def test_status_requires_setup_on_fresh_install(client):
    body = client.get("/setup/status").json()
    assert body["requires_setup"] is True
```

- [ ] **Step 3: Correr**

Run: `uv run pytest -q tests/test_setup_auth.py`
Expected: `1 passed`. Si falla al importar, corregir solo lo necesario para que el import funcione sin Docker y anotarlo en el commit.

- [ ] **Step 4: Commit**

```bash
git add apps/backend/tests
git -c commit.gpgsign=false commit -m "test(backend): isolated database fixtures and setup smoke test"
```

### Task 2: Setup y login seguros

**Files:**
- Modify: `apps/backend/app/controllers/setup.py` (`complete_setup`)
- Modify: `apps/backend/app/controllers/auth.py` (`login`)
- Test: `apps/backend/tests/test_setup_auth.py`

- [ ] **Step 1: Tests que fallan**

Agregar a `test_setup_auth.py`:

```python
from tests.conftest import ADMIN_PASSWORD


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
```

- [ ] **Step 2: Correr y ver que fallan**

Run: `uv run pytest -q tests/test_setup_auth.py`
Expected: fallan `test_login_rejected_before_setup` (devuelve 401) y `test_setup_cannot_run_twice` (devuelve 200).

- [ ] **Step 3: Implementar**

En `setup.py › complete_setup`, justo después de `db = next(get_db())` y dentro del `try`:

```python
            existing_config = db.exec(select(Config)).first()
            if existing_config and existing_config.setup_completed:
                raise HTTPException(
                    status_code=status.HTTP_409_CONFLICT,
                    detail="Setup already completed",
                )
```

Revisar que el `except` del método no convierta este `HTTPException` en un 500. Si lo hace, agregar `except HTTPException: raise` antes del `except Exception`.

En `auth.py › login`, antes de verificar la contraseña:

```python
        config = db.exec(select(Config)).first()
        if not config or not config.setup_completed:
            raise HTTPException(status_code=status.HTTP_403_FORBIDDEN, detail="Setup not completed")
```

y el import al inicio del archivo: `from app.models.config import Config`.

- [ ] **Step 4: Correr**

Run: `uv run pytest -q tests/test_setup_auth.py`
Expected: `7 passed`.

- [ ] **Step 5: Commit**

```bash
git add apps/backend/app/controllers/setup.py apps/backend/app/controllers/auth.py apps/backend/tests/test_setup_auth.py
git -c commit.gpgsign=false commit -m "fix(backend): block repeated setup and login before setup"
```

### Task 3: Clave JWT generada

**Files:**
- Modify: `apps/backend/core/settings.py`
- Test: `apps/backend/tests/test_settings.py`

- [ ] **Step 1: Test que falla**

```python
from core.settings import DEFAULT_JWT_SECRET, Settings


def test_default_secret_is_replaced_and_persisted(tmp_path, monkeypatch):
    monkeypatch.delenv("JWT_SECRET_KEY", raising=False)
    first = Settings(storage_path=str(tmp_path), _env_file=None)
    second = Settings(storage_path=str(tmp_path), _env_file=None)
    assert first.jwt_secret_key != DEFAULT_JWT_SECRET
    assert len(first.jwt_secret_key) >= 32
    assert first.jwt_secret_key == second.jwt_secret_key


def test_explicit_secret_is_kept(tmp_path, monkeypatch):
    monkeypatch.setenv("JWT_SECRET_KEY", "explicit")
    assert Settings(storage_path=str(tmp_path), _env_file=None).jwt_secret_key == "explicit"
```

- [ ] **Step 2: Correr y ver que falla**

Run: `uv run pytest -q tests/test_settings.py`
Expected: `ImportError: cannot import name 'DEFAULT_JWT_SECRET'`.

- [ ] **Step 3: Implementar**

En `core/settings.py`, agregar `import secrets` y, antes de la clase, `DEFAULT_JWT_SECRET = "your-secret-key-change-in-production"`. Cambiar el campo a `jwt_secret_key: str = DEFAULT_JWT_SECRET` y agregar el método:

```python
    def model_post_init(self, __context) -> None:
        """Replace the default JWT secret with a random one kept in storage."""
        if self.jwt_secret_key != DEFAULT_JWT_SECRET:
            return
        secret_file = Path(self.storage_path) / "jwt_secret"
        if secret_file.exists():
            self.jwt_secret_key = secret_file.read_text().strip()
            return
        secret_file.parent.mkdir(parents=True, exist_ok=True)
        self.jwt_secret_key = secrets.token_urlsafe(48)
        secret_file.write_text(self.jwt_secret_key)
        secret_file.chmod(0o600)
```

En `compose.yml`, quitar la línea `JWT_SECRET_KEY: ${JWT_SECRET_KEY:-change-me}`: un valor vacío o `change-me` saltaría la generación. La clave generada vive en el volumen (`/data/localrun/storage/jwt_secret`), y quien quiera fijar la suya agrega la variable.

- [ ] **Step 4: Correr**

Run: `uv run pytest -q`
Expected: todo en verde.

- [ ] **Step 5: Commit**

```bash
git add apps/backend/core/settings.py apps/backend/tests/test_settings.py compose.yml
git -c commit.gpgsign=false commit -m "fix(backend): generate and persist the JWT secret when none is set"
```

### Task 4: CRUD de servicios

**Files:**
- Modify: `apps/backend/routes/services.py`
- Test: `apps/backend/tests/test_services.py`

- [ ] **Step 1: Tests**

```python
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
```

- [ ] **Step 2: Correr**

Run: `uv run pytest -q tests/test_services.py`
Expected: falla `test_active_route_is_not_shadowed` con 422. Si falla otro test, la causa es un bug del flujo crítico: corregirlo con un test propio antes de seguir. Si `GET /services` devuelve un objeto en vez de una lista, ajustar el test al formato real.

- [ ] **Step 3: Implementar**

En `routes/services.py`, mover el bloque `router.add_api_route("/active", services_controller.list_active_services, ...)` arriba del primer `"/{service_id}"`. Hacer lo mismo con `/start-all`, `/stop-all`, `/sync`, `/diagnostics`, `/reconcile` y `/providers/available` si alguno tiene un `GET` o `PUT` que choque con una ruta `/{service_id}`.

- [ ] **Step 4: Correr**

Run: `uv run pytest -q`
Expected: todo en verde.

- [ ] **Step 5: Commit**

```bash
git add apps/backend/routes/services.py apps/backend/tests/test_services.py
git -c commit.gpgsign=false commit -m "fix(backend): register static service routes before /{service_id}"
```

### Task 5: Start/stop de túneles y sync

**Files:**
- Modify: `apps/backend/app/services/tunnel_service.py`
- Modify: `apps/backend/app/integrations/ngrok/http_driver.py:93`
- Test: `apps/backend/tests/test_tunnels.py`

- [ ] **Step 1: Tests**

```python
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

    async def list_active_tunnels(self):
        return list(self.running.values())


@pytest.fixture
def fake_driver(monkeypatch):
    driver = FakeDriver()
    monkeypatch.setattr(TunnelService, "resolve", staticmethod(lambda provider, protocol: driver))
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
```

- [ ] **Step 2: Correr y ver que fallan**

Run: `uv run pytest -q tests/test_tunnels.py`
Expected: los dos tests de sync fallan con un 500 (`'TunnelService' object has no attribute 'sync_service_states'`). Si falla el de start/stop, depurar `StartServiceUseCase` y `StopServiceUseCase` (por ejemplo, el healthcheck o el server local) y corregir la causa.

- [ ] **Step 3: Implementar `sync_service_states`**

En `tunnel_service.py`, agregar el import `from app.enums.service import ServiceStatus` (si genera un import circular, moverlo dentro del método) y los métodos de `TunnelService`:

```python
    async def sync_service_states(self, services: list, repo: Any) -> dict:
        """Align each service's status with the tunnels its driver reports as running."""
        running_ports: dict[tuple[str, str], Optional[set[int]]] = {}
        results = []
        for service in services:
            driver_key = (service.provider_key.lower(), service.protocol.lower())
            if driver_key not in running_ports:
                running_ports[driver_key] = await self._running_ports(service)
            ports = running_ports[driver_key]
            if ports is None:
                continue
            is_running = service.port in ports
            old_status = service.status
            if is_running and old_status != ServiceStatus.RUNNING.value:
                new_status = ServiceStatus.RUNNING
            elif not is_running and old_status == ServiceStatus.RUNNING.value:
                new_status = ServiceStatus.STOPPED
            else:
                continue
            repo.update_status(service, new_status)
            results.append(
                {"id": str(service.id), "name": service.name, "old_status": old_status,
                 "new_status": new_status.value, "synced": True}
            )
        return {"message": f"Sync completed: {len(results)} changes", "results": results}

    async def _running_ports(self, service: Any) -> Optional[set[int]]:
        """Ports with a live tunnel for the service's driver, or None when it cannot be read."""
        try:
            driver = self.resolve(
                self._get_provider_enum(service.provider_key),
                self._get_protocol_enum(service.protocol),
            )
            tunnels = await driver.list_active_tunnels()
        except Exception as exc:
            logger.warning(f"Cannot list tunnels for {service.provider_key}: {exc}")
            return None
        return {tunnel.port for tunnel in tunnels}
```

Agregar `Optional` al import de `typing`. Cuando no se puede leer el driver (por ejemplo, Docker caído), los servicios de ese driver quedan como están, en vez de marcarse como detenidos.

- [ ] **Step 4: Firma de ngrok**

En `ngrok/http_driver.py:93`: `async def stop_tunnel(self, port: int, service_id: Optional[str] = None) -> bool:`.

- [ ] **Step 5: Correr**

Run: `uv run pytest -q`
Expected: todo en verde.

- [ ] **Step 6: Commit**

```bash
git add apps/backend/app/services/tunnel_service.py apps/backend/app/integrations/ngrok/http_driver.py apps/backend/tests/test_tunnels.py
git -c commit.gpgsign=false commit -m "fix(backend): sync service states through the tunnel drivers"
```

### Task 6: Nombres no definidos (F821)

**Files:**
- Modify: `apps/backend/app/controllers/metrics.py:562`
- Delete: `apps/backend/app/integrations/cloudflare/tcp_driver.py`, `apps/backend/app/integrations/ngrok/tcp_driver.py`
- Modify: `apps/backend/app/services/tunnel_service.py` (rama ngrok de `resolve`)
- Modify: `apps/backend/app/models/domain.py`
- Modify: `apps/backend/core/network.py` (`scan_ports`)

- [ ] **Step 1: Confirmar los 8 errores**

Run: `uv run ruff check . --select F821`
Expected: `Found 8 errors.`

- [ ] **Step 2: `metrics.py`**

Junto a `all_paths = {}` (línea 562) agregar `all_status_codes = {}`.

- [ ] **Step 3: Drivers TCP**

Antes de borrar, confirmar que no se usan en otro lado: `grep -rn "tcp_driver" --include='*.py' app core routes` debe mostrar solo el import de `tunnel_service.py`. Borrar los dos archivos con `git rm`. En `TunnelService.resolve`, reemplazar toda la rama de ngrok por:

```python
        elif provider == TunnelProvider.NGROK:
            from app.integrations.ngrok.http_driver import NgrokHTTPDriver
            return NgrokHTTPDriver()
```

`_build_ngrok_command` ya arma `["ngrok", config.protocol, ...]`, así que TCP funciona con el mismo driver.

- [ ] **Step 4: `domain.py`**

```python
from typing import TYPE_CHECKING, Optional

if TYPE_CHECKING:
    from app.models.provider import Provider
```

- [ ] **Step 5: `network.py › scan_ports`**

Reemplazar el cuerpo por una versión con `check_connectivity`:

```python
    async def scan_ports(self, host: str, ports: list[int]) -> list[ServiceInfo]:
        """Return the open ports of a host, named after their well-known service."""
        results = await asyncio.gather(
            *[self.check_connectivity(host, port) for port in ports], return_exceptions=True
        )
        detected_services = []
        for port, result in zip(ports, results):
            if isinstance(result, tuple) and result[0]:
                try:
                    name = socket.getservbyport(port)
                except OSError:
                    name = "unknown"
                detected_services.append(ServiceInfo(port=port, service_name=name))
        return detected_services
```

- [ ] **Step 6: Verificar**

Run: `uv run ruff check . --select E9,F63,F7,F82 && uv run pytest -q`
Expected: `All checks passed!` y todo en verde.

- [ ] **Step 7: Commit**

```bash
git add -A apps/backend
git -c commit.gpgsign=false commit -m "fix(backend): resolve undefined names reported by ruff"
```

### Task 7: Chequeo de updates con tags `portal-v*`

**Files:**
- Modify: `apps/backend/app/controllers/update.py` (`check_for_updates`)
- Test: `apps/backend/tests/test_update_check.py`

- [ ] **Step 1: Tests**

```python
from app.controllers import update
from core.settings import settings


class FakeResponse:
    status_code = 200

    def __init__(self, payload):
        self.payload = payload

    def json(self):
        return self.payload


RELEASES = [
    {"tag_name": "cli-v9.0.0", "html_url": "cli"},
    {"tag_name": "portal-v0.2.0", "html_url": "portal-020"},
    {"tag_name": "portal-v0.1.0", "html_url": "portal-010"},
]


async def test_picks_latest_portal_release(monkeypatch):
    monkeypatch.setattr(update.requests, "get", lambda url, **kwargs: FakeResponse(RELEASES))
    monkeypatch.setattr(settings, "app_version", "0.1.0")
    result = await update.check_for_updates()
    assert result["latest_version"] == "0.2.0"
    assert result["has_update"] is True
    assert result["release_url"] == "portal-020"


async def test_no_update_when_current_is_newer(monkeypatch):
    monkeypatch.setattr(update.requests, "get", lambda url, **kwargs: FakeResponse(RELEASES))
    monkeypatch.setattr(settings, "app_version", "0.3.0")
    assert (await update.check_for_updates())["has_update"] is False
```

- [ ] **Step 2: Correr y ver que fallan**

Run: `uv run pytest -q tests/test_update_check.py`
Expected: FAIL. `update.requests` no existe porque el import está dentro de la función.

- [ ] **Step 3: Implementar**

Subir `import requests` y `from core.settings import settings` al inicio de `update.py`, y reemplazar el cuerpo del `try` de `check_for_updates`:

```python
        url = "https://api.github.com/repos/localrunapp/localrun/releases?per_page=30"
        response = requests.get(url, timeout=5)
        if response.status_code != 200:
            logger.warning(f"Failed to check for updates: {response.status_code}")
            return {"has_update": False, "error": "GitHub API error"}

        portal_releases = [
            release for release in response.json()
            if release.get("tag_name", "").startswith(PORTAL_TAG_PREFIX)
        ]
        if not portal_releases:
            return {"has_update": False, "current_version": settings.app_version}

        latest = max(portal_releases, key=lambda release: _version_tuple(release["tag_name"]))
        latest_version = latest["tag_name"].removeprefix(PORTAL_TAG_PREFIX)
        return {
            "has_update": _version_tuple(latest_version) > _version_tuple(settings.app_version),
            "latest_version": latest_version,
            "current_version": settings.app_version,
            "release_url": latest.get("html_url"),
        }
```

y a nivel de módulo:

```python
PORTAL_TAG_PREFIX = "portal-v"


def _version_tuple(version: str) -> tuple[int, ...]:
    """'portal-v1.2.3' or '1.2.3' -> (1, 2, 3); non-numeric parts count as 0."""
    core = version.removeprefix(PORTAL_TAG_PREFIX).lstrip("v").split("-")[0]
    return tuple(int(part) if part.isdigit() else 0 for part in core.split("."))
```

- [ ] **Step 4: Correr**

Run: `uv run pytest -q`
Expected: todo en verde.

- [ ] **Step 5: Commit**

```bash
git add apps/backend/app/controllers/update.py apps/backend/tests/test_update_check.py
git -c commit.gpgsign=false commit -m "fix(backend): check updates against portal-v release tags"
```

### Task 8: Acceso a Docker dentro de la imagen

**Files:**
- Modify: `docker/entrypoint.sh`

- [ ] **Step 1: Implementar**

Después de los `chown` de `entrypoint.sh` y antes del `exec`:

```sh
# Let the localrun user reach the Docker socket mounted from the host
SOCK=/var/run/docker.sock
if [ -S "$SOCK" ]; then
    SOCK_GID=$(stat -c '%g' "$SOCK")
    SOCK_GROUP=$(getent group "$SOCK_GID" | cut -d: -f1)
    if [ -z "$SOCK_GROUP" ]; then
        SOCK_GROUP=docker-host
        addgroup -S -g "$SOCK_GID" "$SOCK_GROUP"
    fi
    addgroup localrun "$SOCK_GROUP" 2>/dev/null || true
fi
```

supervisord carga los grupos suplementarios del usuario cuando hace `user=localrun`, así que el backend recibe el grupo nuevo.

- [ ] **Step 2: Verificar**

```bash
docker build -t localrun-portal:dev .
docker run -d --name localrun-smoke -p 18000:8000 -p 13006:3006 \
  -v /var/run/docker.sock:/var/run/docker.sock -v localrun-smoke:/data/localrun localrun-portal:dev
sleep 15
docker exec -u localrun localrun-smoke docker ps
docker logs localrun-smoke 2>&1 | grep -i "permission\|error" || echo "sin errores"
```

Expected: `docker ps` lista contenedores, sin `permission denied`, y los logs no muestran errores de permisos ni de `sync_service_states`.

Si supervisord no aplicara los grupos suplementarios, el plan B es dejar el usuario como está y, en `supervisord.conf`, cambiar el `command` del backend por `su-exec localrun:$SOCK_GROUP` (agregando `su-exec` al `apk add`). Usarlo solo si el Step 2 falla.

- [ ] **Step 3: Limpiar y commitear**

```bash
docker rm -f localrun-smoke && docker volume rm localrun-smoke
git add docker/entrypoint.sh
git -c commit.gpgsign=false commit -m "fix(docker): give the backend access to the host Docker socket"
```

### Task 9: Flujo real de punta a punta

Sin código nuevo, salvo lo que haga falta para que el flujo funcione. Cada arreglo lleva su test y su commit.

- [ ] **Step 1: Local**

Levantar `make dev BACKEND_PORT=8010` desde la raíz, en segundo plano, y un servicio de prueba: `python3 -m http.server 3999`.

- [ ] **Step 2: Flujo en el navegador** (`http://localhost:3006`)

1. Completar el setup.
2. Iniciar sesión.
3. Crear el servicio `demo`: HTTP, puerto 3999, Cloudflare, sin dominio.
4. Iniciarlo y esperar la URL `*.trycloudflare.com`.
5. Abrir esa URL y ver el listado de `http.server`.
6. Detener el servicio y confirmar que la URL deja de responder y que el contenedor `cloudflared-quick-3999` desaparece de `docker ps`.

Expected: sin errores en la consola del navegador ni en el log del backend.

- [ ] **Step 3: Docker**

Repetir el Step 2 contra la imagen (`docker run` igual que en la Task 8, puerto 13006).

- [ ] **Step 4: Errores fuera de alcance**

Anotar en `docs/known-issues.md` todo error que aparezca fuera del flujo crítico (archivo, síntoma y cómo reproducirlo). Abrir un issue en GitHub solo si el usuario lo pide. Ya se conocen estos:
- Los ~200 avisos de ruff que no son F821 (imports, variables sin uso).
- El README del frontend menciona el puerto 3001, y `useWebSocket.js` usa `localhost:8000` fijo cuando corre en `:3000`.
- `TunnelAgentService` (`app/infrastructure/tunnel_agent_service.py`) duplica la lógica de los drivers y nadie lo usa.
- La distribución del CLI sigue en `localrunapp/cli-agent`.

- [ ] **Step 5: Commit**

```bash
git add docs/known-issues.md
git -c commit.gpgsign=false commit -m "docs: known issues outside the critical flow"
```

### Task 10: CI en verde

- [ ] **Step 1: Correr lo mismo que `portal-ci.yml`**

```bash
cd apps/backend && uv sync --frozen && uv run ruff check . --select E9,F63,F7,F82 && uv run pytest -q
cd ../frontend && pnpm install --frozen-lockfile && pnpm build
```

Expected: ruff sin errores, pytest en verde (ya no sale el código 5 de "no tests") y el build del frontend OK.

- [ ] **Step 2: Cerrar**

Detener los procesos que abrió esta fase (`make dev`, `http.server`, contenedores de prueba). No hacer push: eso lo decide el usuario.

---

## Fuera de esta fase

UI con Nuxt UI (fase 3), MCP (fase 4), mover la distribución del CLI al monorepo y la limpieza general de lint.
