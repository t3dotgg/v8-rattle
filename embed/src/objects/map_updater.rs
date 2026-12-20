// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/map-updater.cc, src/objects/map-updater.h
// What libv8.so has in another form than src/objects/map_updater.rs, or alone.

use super::*;
use crate::lib::functional::__policy_func;

impl MapUpdater {
    /// Completes inobject slack tracking for the transition tree starting at the
    /// initial map.
    pub unsafe fn complete_inobject_slack_tracking(isolate: *mut Isolate, initial_map: Tagged<Map>) {
        // Has to be an initial map.
        check!(is_undefined(Map::get_back_pointer(initial_map.arrow())), c"IsUndefined(initial_map->GetBackPointer())");
        let slack = Map::compute_min_object_slack(initial_map.arrow(), isolate);
        let mut transitions = TransitionsAccessor::new(isolate, initial_map, false);
        rt::scoped!(
            function<__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Map>)>>,
            callback = function::<__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Map>)>>::new()
        );
        if slack != 0 {
            // Resize the initial map and all maps in its transition tree.
            function::assign_move_(&raw mut callback, &mut MapUpdaterCompleteInobjectSlackTrackingClosure { slack });
        } else {
            // Stop slack tracking for this map.
            function::assign_move_(
                &raw mut callback,
                &mut MapUpdaterCompleteInobjectSlackTrackingClosure_2 { _empty: 0 },
            );
        }
        {
            // The map_updater_access lock is taken here to guarantee atomicity of all
            // related map changes (instead of guaranteeing only atomicity of each
            // single map change). This is needed e.g. by InstancesNeedsRewriting,
            // which expects certain relations between maps to hold.
            //
            // Note: Avoid locking the full_transition_array_access lock inside this
            // call to traverse_transition_tree to prevent dependencies between the two
            // locks.
            let _guard = rt::scoped(MutexGuard::new(Isolate::map_updater_access(isolate)));
            TransitionsAccessor::traverse_transition_tree(&raw mut transitions, &raw const callback);
        }
    }
}
