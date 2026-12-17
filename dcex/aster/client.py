# 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
"""Aster sync client module."""

from dataclasses import dataclass

from ._account_http import AccountHTTP
from ._market_http import MarketHTTP
from ._trade_http import TradeHTTP


@dataclass
class Client(MarketHTTP, AccountHTTP, TradeHTTP):
    """Aster V3 sync client."""
