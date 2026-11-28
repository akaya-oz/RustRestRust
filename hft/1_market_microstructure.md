# Market Microstructure: How Markets Match Orders

Market microstructure is the study of how orders become trades and how that process
produces the prices we see. The key idea is that a market is not a single price
tag: it is a live queue of buyers and sellers, connected by rules and a matching
engine.

This tutorial follows a small fictional stock, **ACME**. Prices are in dollars and
quantities are shares. The examples are simplified; actual rules vary by venue,
asset, and order type.

## 1. Buyers and sellers submit orders

An **order** tells a trading venue what you want to do. Two basic choices are:

- A **market order** asks to buy or sell immediately at the best prices currently
  available. It prioritizes execution, not a particular price. If the quantity is
  larger than the available amount at the best price, it may fill at several
  progressively worse prices. In a fast or thin market, the final price can differ
  substantially from the price you saw when sending it.
- A **limit order** says the worst price you are willing to accept. A buy limit at
  $100 can execute at $100 or less; a sell limit at $101 can execute at $101 or
  more. It controls price, but execution is not guaranteed: it may wait, fill
  partially, or never fill. The unfilled part can usually be canceled, subject to
  venue rules.

“Market” does not always mean “instant.” A market order can execute in pieces,
and special conditions or a trading halt can delay or prevent execution.

## 2. Bid, ask, and the spread

At any moment, the **bid** is the highest displayed price someone is willing to
pay. The **ask** (or **offer**) is the lowest displayed price someone is willing
to accept.

Think of the bid as the buyers' side of the book and the ask as the sellers'
side. A bid is not a promise that a buyer will pay more than that price; an ask
is not a promise that a seller will accept less. They are the best currently
displayed offers from each side. If you want to buy immediately, you usually
trade with a seller at the ask. If you want to sell immediately, you usually
trade with a buyer at the bid. A limit order can instead wait on its side of
the book: for example, a buy limit at $100.00 joins the bids if the best ask is
$100.05.

Suppose ACME's best quotes are:

| Side | Price | Shares waiting |
|---|---:|---:|
| Best bid | $100.00 | 500 |
| Best ask | $100.05 | 300 |

The **bid-ask spread** is the ask minus the bid:

`$100.05 - $100.00 = $0.05`

The spread is the gap between the best displayed buying and selling prices. A
buyer who immediately buys from the ask pays $100.05, while a seller who
immediately sells to the bid receives $100.00 (before fees and other costs).
That difference is one reason an immediate round trip can lose money even if
the quote does not move.

The midpoint here is $100.025. It is a useful reference, but it is not necessarily
a price at which anyone can trade.

## 3. The order book: Level 1 and Level 2

The **order book** is the venue's current collection of resting orders, commonly
shown with bids on one side and asks on the other.

- **Level 1 (L1)** usually shows the best bid and best ask, often with their
  displayed sizes, plus the latest trade. It answers: “What are the best quotes
  right now?”
- **Level 2 (L2)** shows more price levels and displayed size at each level. It
  answers: “How much displayed interest is available behind the best prices?”

### Reading a Level 1 quote

For example, an L1 display might show:

| Best bid | Bid size | Best ask | Ask size | Last trade |
|---:|---:|---:|---:|---:|
| $100.00 | 500 | $100.05 | 300 | $100.02 |

This says the best displayed buyers are bidding $100.00 for a total of 500
shares, and the best displayed sellers are asking $100.05 for 300 shares. The
last trade at $100.02 is historical: it records an execution that already
happened. It is not necessarily a price you can trade at now. A buyer seeking
immediate execution would look to the ask; a seller would look to the bid.

If the ask changes to $100.10, L1 tells you the new best ask, but not what other
ask prices are waiting behind it. That could happen because the $100.05 ask
traded or was canceled, leaving the next ask at $100.10.

For example, ACME's simplified L2 book might look like this:

| Bid price | Bid shares | Ask price | Ask shares |
|---:|---:|---:|---:|
| $100.00 | 500 | $100.05 | 300 |
| $99.95 | 800 | $100.10 | 700 |
| $99.90 | 1,200 | $100.15 | 900 |

Read down each side from the best price outward. A market buy for 600 shares
would take 300 at $100.05 and, if the book stayed unchanged, 300 at $100.10.
A market sell for 1,000 shares would take 500 at $100.00 and 500 at $99.95.
The L2 sizes help estimate the price levels those orders might reach; they
cannot guarantee those shares will remain available until the order arrives.

The size at one price can also combine multiple orders. For instance, three
displayed buy orders for 200, 150, and 150 shares at $100.00 may appear in L2
as a single 500-share level. Depending on the feed and venue, L2 may show only
aggregated size rather than each order's identity or exact queue position.

Each row is a **price level**. Several orders at the same price may be combined
into one displayed size. L2 is not necessarily a complete picture of all
potential buying and selling: some orders may be hidden, reserve (iceberg)
orders may reveal only part of their quantity, and activity on other venues may
not appear in a single venue's book.

## 4. Market depth and likely price impact

**Market depth** describes how much quantity is available at different prices.
In the example, an immediate buyer can buy 300 shares at $100.05. To buy 600,
the buyer would take those 300 and then 300 at $100.10, assuming the book stays
unchanged.

The quantity-weighted average price for that 600-share purchase would be:

`(300 × $100.05 + 300 × $100.10) / 600 = $100.075`

This illustrates **slippage**: the average execution price can be worse than the
best ask because the order consumes multiple levels. More displayed depth often
means a large order has less immediate price impact, all else being equal. But
depth can change or disappear before an order arrives, and displayed size is not
a promise that it will still be there.

## 5. How orders meet: matching engines

A **matching engine** is the venue's software that processes incoming orders,
maintains its book, and determines whether orders can trade under that venue's
rules.

If a new order can trade against an opposite-side order already in the book, it
is **marketable**:

1. A market buy generally matches against the lowest available asks.
2. A market sell generally matches against the highest available bids.
3. A limit order can match only at prices allowed by its limit.
4. Any unfilled quantity may rest in the book if its instructions allow it.

For example, a buy limit for 400 ACME shares at $100.05 can take the 300 shares
offered at $100.05. The remaining 100 shares cannot trade against the $100.10
ask because that would exceed the buyer's limit. It may rest as a bid at $100.05.

The matching engine's exact behavior depends on venue rules, order instructions,
and market state. A **trade** is the resulting matched execution; the order book
then changes as quantities are removed, added, or canceled.

## 6. Price-time priority: who gets served first?

Many electronic books use **price-time priority**:

1. Better prices have priority. Higher bids rank ahead of lower bids; lower asks
   rank ahead of higher asks.
2. Among orders at the same price, the order that arrived earlier generally has
   priority.

Suppose two buyers each bid for 100 ACME shares at $100.00. If Alice's order was
accepted first, a later sell order that can trade with only 100 shares will
usually match Alice's order first.

This is often summarized as **price first, then time**. It is a common model, not
a universal guarantee: venues can have different allocation rules, and order
types or special programs may affect priority. The relevant venue's rulebook
defines what actually happens.

## 7. Quotes, trades, and market data feeds

Market data reports what is happening in the market. Keep these messages
distinct:

- A **quote** describes available buying or selling interest, such as a bid or
  ask and its size. A quote can change or be canceled without a trade.
- A **trade** reports an executed transaction, usually including its price,
  quantity, and time. A trade says that a match happened; it does not by itself
  show all the orders still waiting.
- A **market data feed** is the stream of updates that carries quotes, trades,
  and sometimes other events from a venue or data provider.

Feeds may provide a book **snapshot** (a starting view) and then incremental
**updates** (changes to that view). To reconstruct a live book correctly, a
consumer must apply updates in the right sequence and handle gaps according to
the feed's rules; missing an update can leave the local book inaccurate.

There are also different views of the market. A venue feed describes activity
on that venue. A consolidated feed may combine information from multiple venues,
depending on the market and data product. Feeds can differ in coverage, timing,
detail, and whether they include only top-of-book or deeper levels. In
fast-moving markets, updates may already be stale by the time they are displayed.

## 8. Put it together: one order-book story

Start with this ACME book:

| Bid price | Bid shares | Ask price | Ask shares |
|---:|---:|---:|---:|
| $100.00 | 500 | $100.05 | 300 |
| $99.95 | 800 | $100.10 | 700 |

Now a buyer sends a **market order for 400 shares**:

1. The matching engine takes 300 shares at the best ask, $100.05.
2. The remaining 100 shares execute at the next ask, $100.10.
3. A trade feed reports the executions (possibly as one or more trade messages).
4. The ask-side book is reduced: the $100.05 level is gone, and 600 shares remain
   at $100.10.
5. The best bid is still $100.00, but the best ask is now $100.10. The spread has
   widened from $0.05 to $0.10, assuming no other orders arrived.

The market order prioritized getting filled, but its final 100 shares paid more.
A limit order capped the acceptable price, but might not have filled completely.
Quotes describe the displayed opportunities; trades describe completed matches;
the feed carries those changes to market participants.

## 9. A quick mental model

When looking at market data, ask:

1. **What are the best bid and ask?** Their difference is the spread.
2. **How much size is displayed at those prices?** That is top-of-book depth.
3. **What sits behind them?** L2 shows additional displayed price levels.
4. **Would this order take liquidity or add it?** Liquidity is the available
   resting orders in the book. An order **takes liquidity** when it immediately
   matches with one or more of those orders; it **adds liquidity** when it rests
   in the book and makes a new displayed price or adds size to an existing one.
   For example, with a $100.00 bid and a $100.05 ask, a market buy takes shares
   from the ask, while a buy limit at $100.00 can join the bid and add displayed
   buying interest. A market sell takes from the bid; a sell limit at $100.10
   can join the asks. A marketable limit order may take some liquidity and, if
   any quantity remains and its instructions allow it, add that remainder to
   the book.
5. **What does the message represent?** A quote is an offer, a trade is an
   execution, and a feed is the transport of market events.

These are building blocks, not a recommendation to trade. Real execution can
also depend on fees, routing, venue rules, hidden liquidity, latency, and market
halts.