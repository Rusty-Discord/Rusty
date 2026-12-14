//! A box and a line behind a message, and its author's name color, that
//! plugins ask for. The box copies the props Phoenix gives a message row that
//! mentions you, so it looks like Discord's own mention highlight.

use std::sync::Mutex;

use phoenix_ui_mobile::{
   Op,
   Prop,
   Props,
   prop,
};
use phoenix_wire::Value;

use crate::patches::{
   Patches,
   aids::{
      self,
      MessagePart,
      message_part,
   },
};

/// The props of a message row that draw a mention's box and line.
const ROW_LOOK: [Prop; 5] = [
   prop!("background"),
   prop!("borderColor"),
   prop!("borderLeft"),
   prop!("borderSides"),
   prop!("borderWidth"),
];
/// How far up from a message's content its row is.
const ROW_DEPTH: usize = 12;
/// The box is the line's color at this alpha, like Discord's mention box.
const BOX_ALPHA: i64 = 0x26;

/// The look of a row Phoenix drew for a mention, once one was seen.
static TEMPLATE: Mutex<Option<Props>> = Mutex::new(None);

impl Patches {
   /// Draws `message`'s box and line in `color`, or takes them down.
   pub fn set_highlight(&mut self, message: &str, color: Option<i64>, out: &mut Vec<Op>) {
      let old = match color {
         Some(color) => self.highlights.insert(message.to_owned(), color),
         None => self.highlights.remove(message),
      };
      if old == color {
         return;
      }
      for row in self.message_rows(message) {
         self.paint_row(row, message, color, out);
      }
   }

   /// Colors `message`'s author name, or gives it back Phoenix's color.
   pub fn set_author_tint(&mut self, message: &str, color: Option<i64>, out: &mut Vec<Op>) {
      let old = match color {
         Some(color) => self.author_tints.insert(message.to_owned(), color),
         None => self.author_tints.remove(message),
      };
      if old == color {
         return;
      }
      let content = self.tints.get(message).copied();
      for (id, (owner, props)) in &self.texts {
         if *owner != message || !self.is_author_text(*id) {
            continue;
         }
         let wanted = match color {
            Some(color) if (color >> 24) & 0xFF == 0 => None,
            Some(color) => Some(color),
            None => content,
         };
         let props = wanted.map_or_else(
            || {
               props
                  .iter()
                  .filter(|(key, _)| *key == Prop::COLOR || *key == Prop::named("spans"))
                  .cloned()
                  .collect()
            },
            |color| super::tints::recolored(props, color, true),
         );
         out.push(Op::Update { id: *id, props });
      }
   }

   /// Whether text node `id` is a message's author name.
   pub fn is_author_text(&self, id: i32) -> bool {
      self
         .mirror
         .accessibility_id(id)
         .and_then(message_part)
         .is_some_and(|(part, _)| part == MessagePart::Author)
   }

   /// The author color `id` takes, when it is an author name with one:
   /// `Some(None)` keeps Phoenix's color.
   pub fn author_tint_of(&self, id: i32) -> Option<Option<i64>> {
      let (message, _) = self.texts.get(&id)?;
      let color = *self.author_tints.get(message)?;
      if !self.is_author_text(id) {
         return None;
      }
      Some(((color >> 24) & 0xFF != 0).then_some(color))
   }

   /// The rows `message` is drawn in.
   fn message_rows(&self, message: &str) -> Vec<i32> {
      self
         .mirror
         .nodes_with_id(&format!("message.content:{message}"))
         .into_iter()
         .filter_map(|content| self.row_of(content))
         .collect()
   }

   fn row_of(&self, mut id: i32) -> Option<i32> {
      for _ in 0..ROW_DEPTH {
         id = self.mirror.parent(id)?;
         if self.mirror.accessibility_id(id) == Some(aids::MESSAGE_ROW) {
            return Some(id);
         }
      }
      None
   }

   fn paint_row(&mut self, row: i32, message: &str, color: Option<i64>, out: &mut Vec<Op>) {
      match color {
         Some(color) => {
            let own = self.lit_rows.get(&row).map_or_else(
               || self.mirror.props(row).map(|props| look(props)).unwrap_or_default(),
               |(_, own)| own.clone(),
            );
            self.lit_rows.insert(row, (message.to_owned(), own));
            out.push(Op::Update {
               id:    row,
               props: lit(color),
            });
         },
         None => {
            if let Some((_, own)) = self.lit_rows.remove(&row) {
               out.push(Op::Update {
                  id:    row,
                  props: unlit(&own),
               });
            }
         },
      }
   }

   /// After a batch: learns Discord's mention look, highlights the rows just
   /// drawn for highlighted messages, and clears rows reused for others.
   pub fn track_highlights(&mut self, created: &[i32]) {
      for id in created {
         if self.mirror.accessibility_id(*id) == Some(aids::MESSAGE_ROW)
            && let Some(props) = self.mirror.props(*id)
         {
            learn(props);
         }
      }
      if self.highlights.is_empty() && self.lit_rows.is_empty() {
         return;
      }
      let mut late = Vec::new();
      for id in created {
         let Some((MessagePart::Content, message)) =
            self.mirror.accessibility_id(*id).and_then(message_part)
         else {
            continue;
         };
         let message = message.to_owned();
         let Some(row) = self.row_of(*id) else {
            continue;
         };
         let color = self.highlights.get(&message).copied();
         let lit_for = self.lit_rows.get(&row).map(|(owner, _)| owner.clone());
         match (color, lit_for) {
            (Some(color), _) => self.paint_row(row, &message, Some(color), &mut late),
            (None, Some(_)) => self.paint_row(row, &message, None, &mut late),
            (None, None) => {},
         }
      }
      self.late.append(&mut late);
   }
}

/// The props of `props` that draw a row's box and line.
fn look(props: &Props) -> Props {
   props
      .iter()
      .filter(|(key, _)| ROW_LOOK.contains(key))
      .cloned()
      .collect()
}

/// Keeps the look of the first row Phoenix draws with a box, which is a
/// mention's.
fn learn(props: &Props) {
   let look = look(props);
   let boxed = look
      .iter()
      .any(|(key, value)| *key == prop!("background") && !matches!(value, Value::I64(0)));
   if !boxed {
      return;
   }
   let mut template = TEMPLATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
   if template.is_none() {
      log::info!("highlights: Discord draws a mention row with {look:?}");
      *template = Some(look);
   }
}

/// The row props that draw a box and a line in `color`.
fn lit(color: i64) -> Props {
   let fill = (color & 0x00FF_FFFF) | (BOX_ALPHA << 24);
   let template = TEMPLATE
      .lock()
      .unwrap_or_else(std::sync::PoisonError::into_inner)
      .clone();
   let Some(template) = template else {
      // Before Discord has drawn a mention, only the box: a line's props
      // are unknown until then.
      return vec![(prop!("background"), Value::I64(fill))];
   };
   template
      .into_iter()
      .map(|(key, value)| {
         let value = match value {
            Value::I64(_) if key == prop!("background") => Value::I64(fill),
            Value::I64(_) => Value::I64(color),
            other => other,
         };
         (key, value)
      })
      .collect()
}

/// The row props that give back what Phoenix drew, `own`.
fn unlit(own: &Props) -> Props {
   let template = TEMPLATE
      .lock()
      .unwrap_or_else(std::sync::PoisonError::into_inner)
      .clone()
      .unwrap_or_else(|| vec![(prop!("background"), Value::I64(0))]);
   template
      .into_iter()
      .map(|(key, value)| {
         let back = own.iter().find(|(own_key, _)| *own_key == key).map_or_else(
            || {
               match value {
                  Value::I64(_) => Value::I64(0),
                  Value::F64(_) => Value::F64(0.0),
                  other => other,
               }
            },
            |(_, own)| own.clone(),
         );
         (key, back)
      })
      .collect()
}
