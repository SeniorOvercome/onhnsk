# 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
"""Kraken live test rate-limit guard."""

import os
import time

import pytest


@pytest.fixture(autouse=True)
def _kraken_private_rate_limit() -> None:
    time.sleep(float(os.getenv("KRAKEN_PRIVATE_TEST_DELAY_SECONDS", "8")))
