"""FR-001 manifest activation against a mock of the activation endpoint.

The mock stands in for filament-core-service `POST /api/v1/modules/activate`:
it keeps modules and contribution tables in memory and treats the same
`(name, version, content hash)` as an idempotent no-op (that service's FR-034).
"""

from __future__ import annotations

import hashlib
import json
import threading
import urllib.request
import uuid
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from typing import Any

import pytest
from support.strict_yaml import load_yaml_strict

import spec_artifacts_process as pack

ACTIVATE_PATH = "/api/v1/modules/activate"
TABLES = ("archetypes", "object_types", "artifact_types", "grammars")


class MockActivationService(ThreadingHTTPServer):
    def __init__(self) -> None:
        super().__init__(("127.0.0.1", 0), _Handler)
        self.modules: dict[str, tuple[str, str, str]] = {}
        self.tables: dict[str, list[str]] = {table: [] for table in TABLES}

    def activate(self, manifest: dict[str, Any]) -> dict[str, Any]:
        name, version = manifest["name"], manifest["version"]
        digest = hashlib.sha256(
            json.dumps(manifest, sort_keys=True).encode()
        ).hexdigest()
        known = self.modules.get(name)
        if known and known[1:] == (version, digest):
            return {"skipped": True, "module": {"id": known[0]}}
        module_id = str(uuid.uuid4())
        self.modules[name] = (module_id, version, digest)
        for table in TABLES:
            self.tables[table] += [entry["name"] for entry in manifest.get(table, [])]
        return {"skipped": False, "module": {"id": module_id}}


class _Handler(BaseHTTPRequestHandler):
    server: MockActivationService

    def do_POST(self) -> None:
        if self.path != ACTIVATE_PATH:
            self.send_error(404)
            return
        body = self.rfile.read(int(self.headers["Content-Length"]))
        payload = json.dumps(self.server.activate(json.loads(body))).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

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


def _activate(server: MockActivationService) -> tuple[int, dict[str, Any]]:
    request = urllib.request.Request(
        f"http://127.0.0.1:{server.server_port}{ACTIVATE_PATH}",
        data=json.dumps(_manifest()).encode(),
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(request, timeout=10) as response:
        return response.status, json.loads(response.read())


@pytest.mark.trace("FR-001-AC-2")
def test_activation_against_empty_service_succeeds(service) -> None:
    status, result = _activate(service)
    assert status == 200
    assert result["skipped"] is False
    assert list(service.modules) == ["spec-artifacts-process"]


@pytest.mark.trace("FR-001-AC-3")
def test_reactivation_is_a_noop(service) -> None:
    _, first = _activate(service)
    rows = {table: list(names) for table, names in service.tables.items()}
    status, second = _activate(service)
    assert status == 200
    assert second["skipped"] is True
    assert second["module"]["id"] == first["module"]["id"]
    assert service.tables == rows


@pytest.mark.trace("FR-001-AC-4")
def test_each_declared_contribution_has_one_row(service) -> None:
    _activate(service)
    manifest = _manifest()
    for table in ("archetypes", "object_types", "artifact_types"):
        declared = [entry["name"] for entry in manifest[table]]
        assert declared, table
        assert service.tables[table] == declared, table
        assert len(set(declared)) == len(declared), f"duplicate name in {table}"
