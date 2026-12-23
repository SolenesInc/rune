//! A settle lands the hover with the rest of the motion.

use crate::runtime::motion::props::{P_GROUP_LIT, P_GROUP_SCALE, P_HOVER, P_HOVER_SCALE};
use crate::runtime::motion::scene_access;
use crate::runtime::RuntimeCore;

impl RuntimeCore {
    #[doc(hidden)] pub fn land_settled_hover(&mut self) {
        if !self.settled || !self.scene.store().running() {
            return;
        }
        for (_, n) in self.tree.walk_nodes() {
            for prop in [P_HOVER, P_GROUP_LIT, P_HOVER_SCALE, P_GROUP_SCALE] {
                if self.scene.store().is_animating(n.id, prop)
                    && let Some(target) = self.scene.store().target(n.id, prop)
                {
                    scene_access::set_mounted(&mut self.scene, n.id, prop, target);
                }
            }
        }
    }
}
