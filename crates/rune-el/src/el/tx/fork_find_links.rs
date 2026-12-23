//! `Tx::find_links`: the links of the presented frame, from a handler or `poll`.

use std::cell::Cell;
use std::rc::Rc;

use crate::el::PickRead;
use crate::{ShownLink, Tx};

#[doc(hidden)] pub type LinksReadFn = Box<dyn FnOnce(crate::states::States<'_>, Vec<ShownLink>, &mut Tx)>;

impl Tx {
    /// The links whose id starts with `prefix` that the last presented frame showed, as
    /// [`Runtime::links`](crate::Runtime::links) lists them. Runs `f` after this handler, as
    /// [`Tx::read_elements`] does.
    pub fn find_links<S: 'static>(&mut self, prefix: impl Into<String>, f: impl FnOnce(&mut S, Vec<ShownLink>, &mut Tx) + 'static) {
        let f: LinksReadFn = Box::new(move |s, links, tx| {
            if let Some(s) = s.cast::<S>() { f(s, links, tx); }
        });
        self.cold_mut().pick_reads.push(PickRead::Links { prefix: prefix.into(), f: Rc::new(Cell::new(Some(f))) });
    }
}
