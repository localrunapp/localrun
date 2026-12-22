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
