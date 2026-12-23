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
