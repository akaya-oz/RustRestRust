# Strategy Development: A Basic Market Maker

A **market maker** posts limit orders on both sides of a market: a bid to buy
and an ask to sell. If both orders fill at favorable prices, the maker may earn
some of the spread. But either side can fill on its own, prices can move before
the other side fills, and fees, adverse selection, and inventory risk can
outweigh the spread. A market-making strategy is therefore a loop of quoting,
tracking fills, managing inventory, and measuring results—not a guaranteed way
to earn the spread.

The examples below use one fictional asset, prices in dollars, and whole units.
They describe mechanics, not a recommendation to trade. Real venues have
different tick sizes, fees, order rules, and market-data behavior.

## 1. Start with a reference price and a spread

Let `b` be the best market bid and `a` the best market ask. When both are valid,
the midpoint and displayed spread are:

```text
midpoint = (b + a) / 2
market spread = a - b
```

For a best bid of `$100.00` and best ask of `$100.10`, the midpoint is `$100.05`
and the market spread is `$0.10`. The midpoint is a reference, not necessarily
a price at which a trade is available or a reliable estimate of fair value.

A simple maker chooses a quote center `c` and a quote half-width `h`:

```text
our bid = c - h
our ask = c + h
our quote spread = 2h
```

With `c = $100.05` and `h = $0.03`, the quotes are `$100.02` bid and `$100.08`
ask. Before sending them, round prices to valid instrument ticks and check
venue rules and the current book. The bid must remain below the ask; quotes
must also respect any applicable price bands and position limits.

The width is a trade-off. Tighter quotes may be more competitive, but leave
less room for fees, price movement, and losses from trading with better-informed
participants. Wider quotes may improve the margin on a fill, but can reduce the
chance of being filled. A practical model can start with a base width and
account for expected costs and risk:

```text
half-width = base_width + cost_allowance + risk_allowance
```

This is a conceptual decomposition, not a formula that guarantees profitability.
The best width depends on the instrument, venue, market conditions, and actual
fill behavior. Measure it with realistic data and include maker/taker fees,
rebates, and execution slippage.

## 2. Skew quotes to manage inventory

**Inventory** is the net quantity held. A positive quantity is a long position;
a negative quantity is a short position. If the strategy is already long, more
buy fills increase its exposure, while sell fills reduce it. Posting symmetric
quotes around the midpoint ignores this difference.

An introductory inventory-aware rule shifts the quote center away from the
midpoint:

```text
skew = inventory_sensitivity × (position - target_position)
quote_center = reference_price - skew
bid = quote_center - half-width
ask = quote_center + half-width
```

Here, `inventory_sensitivity` has units of price per unit of position. If the
position is above target, the center moves down: the bid becomes less attractive
and the ask becomes more attractive, encouraging sells relative to buys. If
the position is below target, the center moves up, encouraging buys. The
half-width still controls how far apart the two quotes are. This simple linear
rule illustrates the direction of the adjustment; a real strategy must
calibrate it to the instrument and its risk limits.

Inventory management also needs explicit bounds and operating rules:

- Set a maximum long and short position. Stop or reduce quotes that could
  increase exposure beyond the allowed limit.
- Consider open orders as well as current fills when estimating possible
  exposure. An outstanding buy can fill while the strategy is preparing another
  quote.
- Near a limit, reduce or cancel exposure-increasing orders and favor orders
  that move inventory toward target. Cancellation is not instantaneous, so
  account for fills that arrive while a cancel is pending.
- Define what to do when market data is stale, incomplete, crossed, or
  inconsistent. Do not treat missing or invalid prices as a usable reference.
- Monitor inventory value as well as quantity: the same number of units can
  represent different risk at different prices.

These controls limit exposure; they do not ensure that an order fills or that
the position can be closed at a desired price.

## 3. Track position from executions

For each fill, record its execution identifier, side, quantity, price, fees,
and timestamp. Apply the fill exactly once to the position:

```text
signed_fill = quantity for a buy; -quantity for a sell
new_position = old_position + signed_fill
```

Keep **filled position** separate from **working orders**. An accepted or
acknowledged order is not a fill. Orders can fill partially, be canceled, or
receive a fill while cancellation is in flight. Use execution reports as the
source of truth for fills, handle duplicate messages idempotently, and reconcile
local state with the venue when possible.

For example, start flat, buy 10 units, then sell 4. The position is `+10` after
the buy and `+6` after the sale. The remaining 6 units are still exposed to
price changes. A position ledger should make it possible to explain that `+6`
from the underlying executions, rather than deriving it from the latest quote
or the number of orders sent.

Use integer price ticks and integer quantities in core order and position
records where the instrument allows it. For cash and fees, use a representation
with explicit currency precision (such as integer minor units or a decimal
type), rather than relying on binary floating-point equality.

## 4. Calculate basic P&L

For a simple linear instrument, update cash for every fill, then mark the
position to a chosen reference price:

```text
cash = cash - signed_fill × fill_price - fees_paid
equity = cash + position × mark_price
P&L = equity - initial_equity
```

A buy has positive `signed_fill`, so it uses cash; a sell has negative
`signed_fill`, so it adds cash. The mark could be the midpoint for a simple
report, but document which mark is used. Marking at the midpoint does not mean
the position can be liquidated there: liquidation can incur spread, slippage,
fees, and market impact.

Example, ignoring fees and assuming starting cash and position are both zero
(so initial equity is zero):

1. Buy 10 units at `$100.00`: cash is `-$1,000.00`, position is `+10`.
2. Sell 4 units at `$100.10`: cash is `-$599.60`, position is `+6`.
3. Mark at a midpoint of `$100.05`: equity is
   `-$599.60 + 6 × $100.05 = $1.00`, so marked P&L is `$1.00`.

The `$1.00` consists of `$0.40` realized on the 4 units sold (before fees) and
`$0.60` unrealized on the 6 units still held. Together, they equal the cash
flows plus the marked value of the remaining position. Fees reduce P&L; rebates
may increase it. For contracts with multipliers, funding, financing, or other
cash flows, include those according to the instrument's contract rules.

Keep the initial-equity baseline consistent, especially if starting with cash
or an existing position. Keep realized and unrealized P&L as separate views,
and avoid counting a fill both as a cash flow and again as a separate profit.

## 5. Evaluate the whole strategy

Spread capture on individual fills is not the same as strategy profit. Review
P&L alongside inventory and execution measures, for example:

- realized and unrealized P&L, with fees and rebates shown;
- position and exposure over time, including peak long and short inventory;
- fill rates, partial fills, and time spent with working orders;
- the market price after each fill, to identify adverse selection;
- performance by market condition, and risk measures such as drawdown.

Test with recorded market data while accounting for queue priority, latency,
partial fills, cancellations, fees, and changing book depth. A backtest that
assumes every quote fills whenever the market touches its price can materially
overstate results.

The inventory-skew idea is explored in more formal optimal market-making models,
including Avellaneda and Stoikov's *High-frequency trading in a limit order
book*: <https://math.cims.nyu.edu/~avellane/HighFrequencyTrading.pdf>. Such
models make assumptions about price changes and fill probabilities; their
outputs are not plug-in settings for a live strategy.