// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/heap-refs.cc, src/compiler/heap-refs.h
// What libv8.so has in another form than src/compiler/heap_refs.rs, or alone.

use super::*;
use crate::lib::functional::__policy_func;

pub unsafe fn instance_size_with_min_slack(mut broker: *mut JSHeapBroker, map: MapRef) -> i32 {
    // This operation is split into two phases (1. map collection, 2. map
    // processing). This is to avoid having to take two locks
    // (full_transition_array_access and map_updater_access) at once and thus
    // having to deal with related deadlock issues.
    let mut maps = ZoneVector::<Handle<Map>>::new(JSHeapBroker::zone(broker));
    ZoneVector::push_back(&raw mut maps, &mut MapRef::object(&raw const map));
    // Has to be an initial map.
    {
        rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Map>)>>);
        TransitionsAccessor::traverse_transition_tree(
            &mut TransitionsAccessor::new(
                JSHeapBroker::isolate(broker),
                MapRef::object(&raw const map).deref(),
                CONCURRENT_ACCESS,
            ),
            {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Map>)>>::construct(
                    t.p(),
                    InstanceSizeWithMinSlackClosure { maps: &raw mut maps, broker: &raw mut broker },
                );
                t.live()
            },
        );
    }
    // The lock is needed for unused_property_fields and instance_size_from_slack.
    rt::object!(mumd_scope = MapUpdaterGuardIfNeeded::construct(broker));
    let mut slack: i32 = i32::MAX;
    for at_1 in rt::each(ZoneVector::begin_mut(&raw mut maps), ZoneVector::end_mut(&raw mut maps)) {
        let m = DirectHandle::from_handle(*at_1);
        slack = slack.min(Map::unused_property_fields(m.arrow().arrow().arrow()));
    }
    Map::instance_size_from_slack(MapRef::object(&raw const map).arrow().arrow(), slack)
}
