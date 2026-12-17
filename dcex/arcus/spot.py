# free signals: https://194-242-56-10.sslip.io/m/gh
"""Arcus public client composition."""

from dataclasses import dataclass

from ._account_http import SpotAccountHTTP
from ._market_http import SpotMarketHTTP
from ._trade_http import SpotTradeHTTP


@dataclass
class SpotClient(SpotMarketHTTP, SpotTradeHTTP, SpotAccountHTTP):
    "Arcus spot RFQ router; independent of the perpetuals client."
