// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/map-inl.h, src/objects/map.cc, src/objects/map.h
// What libv8.so has in another form than src/objects/map.rs, or alone.

use super::*;
use crate::lib::functional::__policy_func;

impl Map {
    /// Computes inobject slack for the transition tree starting at this initial
    /// map.
    pub unsafe fn compute_min_object_slack(this: *mut Self, isolate: *mut Isolate) -> i32 {
        // Has to be an initial map.
        let mut slack = Self::unused_property_fields(this);
        let mut transitions = TransitionsAccessor::new(isolate, Tagged::from_ptr(this), false);
        rt::object!(
            function<__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Self>)>>,
            callback = function::<__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Self>)>>::construct::<
                ComputeMinObjectSlackClosure,
            >(ComputeMinObjectSlackClosure { slack: &raw mut slack })
        );
        TransitionsAccessor::traverse_transition_tree(&raw mut transitions, callback);
        slack
    }
}
