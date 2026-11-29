"""FR-001 manifest activation.

A mock stands in for filament-core-service `POST /api/v1/modules/activate`; it
keeps activated modules in memory and applies no manifest schema.
"""

from __future__ import annotations

import json
import threading
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from typing import Any

import pytest
from support.strict_yaml import load_yaml_strict

import spec_artifacts_process as pack

ACTIVATE_PATH = "/api/v1/modules/activate"


class MockActivationService(ThreadingHTTPServer):
    def __init__(self) -> None:
        super().__init__(("127.0.0.1", 0), _Handler)
        self.modules: dict[str, str] = {}


class _Handler(BaseHTTPRequestHandler):
    server: MockActivationService

    def do_POST(self) -> None:
        if self.path != ACTIVATE_PATH:
            self.send_error(404)
            return
        body = self.rfile.read(int(self.headers["Content-Length"]))
        manifest = json.loads(body)
        self.server.modules[manifest["name"]] = manifest["version"]
        self.send_response(200)
        self.send_header("Content-Length", "0")
        self.end_headers()

    def log_message(self, format: str, *args: Any) -> None:
        pass


@pytest.fixture
def service():
    server = MockActivationService()
    thread = threading.Thread(target=server.serve_forever)
    thread.start()
    yield server
    server.shutdown()
    thread.join()
    server.server_close()


def _manifest() -> dict[str, Any]:
    return load_yaml_strict(pack.MANIFEST_PATH.read_text())


@pytest.mark.trace("FR-001-AC-2")
def test_activation_against_empty_service_succeeds(service) -> None:
    assert service.modules == {}
    request = urllib.request.Request(
        f"http://127.0.0.1:{service.server_port}{ACTIVATE_PATH}",
        data=json.dumps(_manifest()).encode(),
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(request, timeout=10) as response:
        assert response.status == 200
    assert list(service.modules) == ["spec-artifacts-process"]


@pytest.mark.trace("FR-001-AC-4")
def test_declared_lists_are_non_empty_with_unique_names() -> None:
    manifest = _manifest()
    for key in ("archetypes", "object_types", "artifact_types"):
        names = [entry["name"] for entry in manifest[key]]
        assert names, key
        assert len(set(names)) == len(names), f"duplicate name in {key}"
