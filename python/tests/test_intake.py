import json
from pathlib import Path
import pytest
from pydantic import ValidationError
from miilo_adapter_sdk import IntakeDetails

def test_shared_intake_fixture_and_unsupported_version():
    data = json.loads((Path(__file__).parents[2] / "protocol/fixtures/intake-details.json").read_text())
    value = IntakeDetails.model_validate(data)
    assert value.model_dump(by_alias=True) == data
    data["version"] = 2
    with pytest.raises(ValidationError):
        IntakeDetails.model_validate(data)


def test_work_context_roundtrip_and_unsafe_link():
    from miilo_adapter_sdk import IntakeWorkContext
    data = json.loads((Path(__file__).parents[2] / "protocol/fixtures/intake-work.json").read_text())
    assert IntakeWorkContext.model_validate(data).model_dump(by_alias=True) == data
    data["links"][0]["url"] = "https://user:password@example.com/pull/42"
    with pytest.raises(ValidationError):
        IntakeWorkContext.model_validate(data)
