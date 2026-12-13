//! `setTimeout`, `setInterval`, `clearTimeout` and `clearInterval`, which
//! QuickJS lacks and which plugins ported from React Native (and code models
//! write) reach for first. Each plugin gets its own four, as parameters of the
//! function its source becomes ([`super::compile`]), so one plugin never
//! clears another's timers, and its timers stop when it unloads.
//!
//! They ride on [`super::background::after`], the thread `phoenix.sleep`
//! already waits on, so a timer costs no thread.

use std::{
   sync::atomic::{
      AtomicU64,
      Ordering,
   },
   time::Duration,
};

use rquickjs::{
   CatchResultExt,
   Ctx,
   Exception,
   Function,
   Value,
   function::{
      Opt,
      Rest,
      This,
   },
};

use super::Registry;

/// The parameter names [`super::compile`] gives these, in [`functions`]'
/// order.
pub const PARAMS: &str = "setTimeout, setInterval, clearTimeout, clearInterval";

/// The longest delay browsers take, about 24.8 days; longer ones fire at once
/// there, and are capped here.
const MAX_MS: f64 = 2_147_483_647.0;
/// Intervals shorter than this would keep the engine busy, so they wait this
/// long instead.
const MIN_INTERVAL_MS: f64 = 10.0;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// A timer waiting to fire.
pub struct Timer<'js> {
   plugin:   String,
   callback: Function<'js>,
   args:     Vec<Value<'js>>,
   /// The period of an interval, `None` for a timeout.
   every:    Option<Duration>,
}

impl Timer<'_> {
   /// The plugin that set it.
   #[must_use]
   pub fn plugin(&self) -> &str {
      &self.plugin
   }
}

fn delay(ms: Option<f64>, interval: bool) -> Duration {
   let ms = ms.filter(|ms| ms.is_finite()).unwrap_or(0.0).clamp(0.0, MAX_MS);
   let ms = if interval { ms.max(MIN_INTERVAL_MS) } else { ms };
   Duration::from_secs_f64(ms / 1000.0)
}

/// `setTimeout`, `setInterval`, `clearTimeout` and `clearInterval` for
/// `plugin`.
pub fn functions<'js>(
   ctx: &Ctx<'js>,
   plugin: &str,
) -> rquickjs::Result<(Function<'js>, Function<'js>, Function<'js>, Function<'js>)> {
   let set = |interval: bool| {
      let owner = plugin.to_owned();
      Function::new(
         ctx.clone(),
         move |ctx: Ctx<'js>, callback: Value<'js>, ms: Opt<f64>, args: Rest<Value<'js>>| {
            start(&ctx, &owner, callback, delay(ms.0, interval), args.0, interval)
         },
      )
   };
   let clear = || {
      let owner = plugin.to_owned();
      Function::new(ctx.clone(), move |ctx: Ctx<'js>, id: Opt<Value<'js>>| {
         if let Some(id) = id.0.and_then(|id| id.as_number())
            && let Some(registry) = ctx.userdata::<Registry<'js>>()
         {
            #[expect(
               clippy::cast_possible_truncation,
               clippy::cast_sign_loss,
               reason = "ids are small positive integers this module handed out"
            )]
            let id = id as u64;
            let mut timers = registry.timers.borrow_mut();
            if timers.get(&id).is_some_and(|timer| timer.plugin == owner) {
               timers.remove(&id);
            }
         }
      })
   };
   Ok((set(false)?, set(true)?, clear()?, clear()?))
}

/// Registers a timer and arms its first wait. Returns its id.
fn start<'js>(
   ctx: &Ctx<'js>,
   plugin: &str,
   callback: Value<'js>,
   wait: Duration,
   args: Vec<Value<'js>>,
   interval: bool,
) -> rquickjs::Result<u64> {
   let Some(callback) = callback.into_function() else {
      return Err(Exception::throw_type(
         ctx,
         "setTimeout and setInterval take a function; Rusty never runs code given as a string",
      ));
   };
   let registry = ctx
      .userdata::<Registry<'js>>()
      .ok_or_else(|| Exception::throw_internal(ctx, "no registry"))?;
   let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
   registry.timers.borrow_mut().insert(id, Timer {
      plugin: plugin.to_owned(),
      callback,
      args,
      every: interval.then_some(wait),
   });
   drop(registry);
   if let Err(err) = arm(ctx, plugin, id, wait) {
      if let Some(registry) = ctx.userdata::<Registry<'js>>() {
         registry.timers.borrow_mut().remove(&id);
      }
      return Err(err);
   }
   Ok(id)
}

/// Fires timer `id` after `wait`, unless it is cleared first.
fn arm(ctx: &Ctx<'_>, plugin: &str, id: u64, wait: Duration) -> rquickjs::Result<()> {
   let promise = super::background::after(ctx, plugin, wait)?;
   let fire = Function::new(ctx.clone(), move |ctx: Ctx<'_>| fire(&ctx, id))?;
   let then = promise.then()?;
   then.call::<_, ()>((This(promise.clone()), fire))
}

fn fire(ctx: &Ctx<'_>, id: u64) {
   let Some(registry) = ctx.userdata::<Registry<'_>>() else {
      return;
   };
   let due = {
      let mut timers = registry.timers.borrow_mut();
      match timers.get(&id) {
         Some(timer) if timer.every.is_some() => {
            Some((timer.plugin.clone(), timer.callback.clone(), timer.args.clone(), timer.every))
         },
         Some(_) => {
            timers
               .remove(&id)
               .map(|timer| (timer.plugin, timer.callback, timer.args, None))
         },
         None => None,
      }
   };
   drop(registry);
   let Some((plugin, callback, args, every)) = due else {
      return;
   };
   if let Err(err) = callback.call::<_, ()>((Rest(args),)).catch(ctx) {
      log::error!("[{plugin}] timer: {err}");
   }
   // An interval goes on unless its callback or anything else cleared it.
   let Some(every) = every else {
      return;
   };
   let live = ctx
      .userdata::<Registry<'_>>()
      .is_some_and(|registry| registry.timers.borrow().contains_key(&id));
   if live && let Err(err) = arm(ctx, &plugin, id, every).catch(ctx) {
      log::error!("[{plugin}] setInterval: {err}");
   }
}
