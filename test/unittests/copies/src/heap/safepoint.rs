// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/safepoint.h

use crate::src::execution::isolate::SetCurrentIsolateScope;
use crate::src::heap::safepoint::GlobalSafepoint;
use crate::test_::unittests::heap::global_safepoint_unittest::GlobalSafepointTest_Interrupt_Test_TestBody_Lambda;

impl GlobalSafepoint {
    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_46966(
        this: *mut Self,
        callback: GlobalSafepointTest_Interrupt_Test_TestBody_Lambda,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                GlobalSafepointTest_Interrupt_Test_TestBody_Lambda::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateSharedSpaceAndClientIsolates_Lambda_Lambda_206_60187(
        this: *mut Self,
        callback: GlobalSafepointTest_Interrupt_Test_TestBody_Lambda,
    ) {
        let shared_isolate = Self::shared_space_isolate(this);
        GlobalSafepointTest_Interrupt_Test_TestBody_Lambda::call(&raw const callback, shared_isolate);
        Self::internal_IterateClientIsolates_Lambda_Lambda_195_46966(this, callback);
    }
}
