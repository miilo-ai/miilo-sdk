"""Typed intake metadata; execution and source policy belong to the backend."""
from typing import Literal
from pydantic import Field, field_validator
from .models import Contract

INTAKE_EXTENSION = "io.miilo.intake"
INTAKE_VERSION = 1
INTAKE_WORK_EXTENSION = "io.miilo.intake.work"

class IntakeWorkLink(Contract):
    url: str = Field(min_length=9, max_length=2048)
    kind: Literal["branch", "pull_request"]
    provenance: Literal["source_link", "owner_confirmed"]

    @field_validator("url")
    @classmethod
    def safe_url(cls, value: str) -> str:
        from urllib.parse import urlsplit
        p = urlsplit(value)
        if p.scheme != "https" or not p.hostname or p.username or p.password or any(c.isspace() or ord(c) < 32 or c == "\\" for c in value):
            raise ValueError("Unsafe work link")
        return value

class IntakeWorkContext(Contract):
    version: Literal[1]
    owner: Literal["unclaimed", "manual", "factory"]
    source_status: str | None = Field(max_length=512)
    source_category: Literal["unknown", "not_started", "in_progress", "done"]
    links_status: Literal["available", "unavailable", "not_supported"]
    links: list[IntakeWorkLink] = Field(max_length=32)

class IntakeSource(Contract):
    connection_id: str = Field(min_length=1, max_length=512)
    external_id: str = Field(min_length=1, max_length=512)
    revision: str = Field(min_length=1, max_length=512)

    @field_validator("connection_id", "external_id", "revision")
    @classmethod
    def nonblank(cls, value: str) -> str:
        if not value.strip():
            raise ValueError("Identity must not be blank")
        return value

class IntakeDetails(Contract):
    version: Literal[1]
    source: IntakeSource
    decision: Literal["pending", "accepted", "deferred", "dismissed"]
    execution: Literal["not_started", "queued", "running", "checking", "ready_for_review", "completed", "blocked", "cancelled"]
    synchronization: Literal["not_required", "pending", "synchronized", "failed"]
    workflow_id: str = Field(min_length=1, max_length=512)
    job_id: str | None
    deferred_until: str | None

    @field_validator("workflow_id")
    @classmethod
    def nonblank(cls, value: str) -> str:
        if not value.strip():
            raise ValueError("Workflow must not be blank")
        return value
