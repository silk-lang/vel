# State machines

`std.machine` turns a chart written as one literal into a checked machine. The chart is a constant: mistakes in it are compile errors, and its graph is known before the program runs. Running it needs no thread and no clock, so it behaves the same in a server, in a UI and in a test.

```vel
import std.machine as machine { seconds }
import std.mem.allocator { AllocRef }
import std.mem.system { SystemAllocator }

enum State { Cart, Charging(u32), Paid(u64), Declined }
enum Event { Add(u32), Checkout, Charged(u64), Failed, Retry }
enum Task { Charge(u32) }
struct Order { total: u32 }

const CHECKOUT = machine.define<State, Event, Order, Task>({
  .id = "checkout",
  .states = {
    .Cart = {
      .on = {
        .Add(price) = |m| { m.context.total += price },
        .Checkout = |m| m.context.total > 0 ? .To(.Charging(1)) : .Reject("the cart is empty"),
      },
    },
    .Charging(attempt) = {
      .invoke = |m| .Charge(m.context.total),
      .after = { { seconds(30), .To(.Declined) } },
      .on = {
        .Charged(receipt) = |m| .To(.Paid(receipt)),
        .Failed = |m| attempt < 3 ? .To(.Charging(attempt + 1)) : .To(.Declined),
      },
    },
    .Declined = { .on = { .Retry = .To(.Charging(1)) } },
    .Paid = { .final = true },
  },
})

fn main() -> i32 {
  var system = SystemAllocator.new()
  var order = CHECKOUT.start(AllocRef.from(&mut system), {})
  if (order.can(.Checkout)) return 1
  order.send(.Add(40))
  order.send(.Checkout)
  order.send(.Charged(7))
  return order.isDone() && order.isIn(.Paid) ? 0 : 2
}
```

States, events and tasks are ordinary enums, so the names in a chart are checked and `match` works on all of them. A state holds the data that only makes sense while it is active, here the attempt. The context holds the rest. States, events and tasks must be Copy. The context can be anything.

`Context` and `Task` can be left out: `machine.define<State, Event>({ ... })`.

## Transitions

`.on` maps events to what happens. Write `.To(state)` for a plain transition, or a function when there is something to decide or do. A key can name the payload of its event and of its state, and every function below the key sees those names. `.Failed | .Declined = ...` answers several events at once, and `_ = ...` all that are not listed.

A function gets the running machine `m`. It can change `m.context`, and returns one of these. A function that returns nothing means `Stay`.

| Result | Meaning |
| --- | --- |
| `.To(state)` | Leave the current state and enter this one, even when it is the same state again |
| `.Stay` | Handled, nothing moves |
| `.Update(state)` | Replace the data of an active state. Its timers and task go on |
| `.Reject(why)` | Refuse the event. `send` returns `.Rejected(why)` |
| `.Ignore` | Not handled here. The parent is asked next |
| `.History(state)`, `.DeepHistory(state)` | Return to the child that was active when this state was left, or to all levels below it |

`m.send(event)` queues an event until the step is over. `m.perform(task)` asks for work. `m.sendAfter(delay, event)` sets a timer that outlives the state, and `m.cancel(id)` removes it.

A state can also have:

- `.after`: transitions that are taken once the state has been active for a while.
- `.always`: a transition that is tried on entry and after every step. A state that always moves on is a choice.
- `.entry` and `.exit`: functions that run when the state is entered or left.
- `.invoke`: a task that runs while the state is active.
- `.final`: reaching it finishes the parent, whose `.done` is taken. At the top level it finishes the machine.
- `.tags` and `.description`: words for the program (`m.hasTag("busy")`) and for readers of the graph.

## Hierarchy and regions

`.states` nests states, one of which is active: `.initial`, or the first one listed. `.regions` nests states that are active side by side. An event goes to the active leaf in every region first and then to the parents, until one handles it.

A transition leaves and enters only what lies between the state that owns it and its target. Their closest common parent stays, and so do regions the target is not in.

The chart itself takes `.on`, `.after` and `.entry` too, and `.invariants`: conditions the context meets after every step. When one is broken the machine stops with `.Failed(.Invariant(name))`.

## Time and tasks

An actor never waits and never does I/O. `advance` moves its clock and fires what comes due, and `nextDeadline` says when that is. `nextAction` hands out the work, oldest first:

- `.Perform(task)`: do this once.
- `.Start { id, task }`: a state with `.invoke` was entered. Report the result with `complete(id, event)`.
- `.Stop(id)`: the state was left. Results that still arrive are dropped.

## Running on fibers

`std.machine.live` does all of that with the Vel runtime. Tasks are handled by one `effect fn`, which may return an event for the machine. Leaving a state interrupts its task.

```vel
effect fn work(task: Task) -> Option<Event> ? Runtime {
  match task {
    .Charge(sum) => {
      run sleepMs(200)
      return .Some(sum < 1000 ? .Charged(1) : .Failed)
    },
  }
}

const inbox = expectOk(Inbox<Event>.new(a, 16))
run play(&mut order, &inbox, work)
```

Any fiber can `run inbox.send(event)` on a clone of the inbox. `play` returns when the machine is done or the inbox is closed. The runtime keeps the time, so a test on `LocalScheduler` runs thirty seconds at once.

## Graphs

`std.machine.graph` draws a machine. It includes the transitions inside functions, because the compiler reads them.

- `graph.svg(a, &CHECKOUT)`: a finished picture that follows the light or dark theme of the reader. `graph.svgOf(a, &order)` marks the active states.
- `graph.mermaid(a, &CHECKOUT)` and `graph.dot(a, &CHECKOUT)`: text for Markdown and Graphviz.
- `graph.model(a, &CHECKOUT)` and `graph.modelOf(a, &order)`: the names, labels and edges, to draw something else.
- `xstate.json(a, &CHECKOUT)` from `std.machine.xstate`: a config for XState 6 and the Stately editor. Conditions, functions and tasks appear in it by name.

An edge that a function may or may not take is marked as conditional.

## Exploring

`std.machine.explore` tries a list of events in every state that can be reached, with the real functions, the real context and waiting as one more step.

```vel
const events: [3]Event = { .Add(5), .Checkout, .Failed }
const walk = try explore.walk(a, &CHECKOUT, {}, &events, 1000)
if let .Some(index) = walk.to(.Declined) {
  const steps = try walk.path(a, index)  // Add(5), Checkout, then wait
}
```

`walk.broken()` finds the shortest way to a broken invariant. `isComplete` is false when the limit ended the walk early.

## Saving

`store.save(&order, a, &mut bytes)` writes an actor with its timers and running tasks, and `store.load(a, &CHECKOUT, bytes)` continues it. No entry function runs again, and tasks that were running are asked for again under the same id. Take every `nextAction` before saving.

A chart has a `.version`. After raising it, read an old save with the old types and choose where to go on:

```vel
const old = try store.read<OldState, OldEvent, OldOrder>(a, bytes)
var order = CHECKOUT.startAt(a, { .total = old.context.total }, .Cart)
```

`store.peek(bytes)` tells the machine and version without the types. `actor.snapshot(a)` and `machine.resume(a, &snapshot)` do the same without bytes.
