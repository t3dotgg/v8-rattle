// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-test.cc, test/unittests/maglev/maglev-test.h

use std::ptr;
use crate::lib::optional::OptionalPersistentHandlesScope;
use crate::src::compiler::js_heap_broker::{CurrentHeapBrokerScope, JSHeapBroker, JSHeapBrokerScopeForTesting};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::objects::code_kind::CodeKind;
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest {
    pub base: TestWithNativeContextAndZone,
    pub broker: JSHeapBroker,
    pub broker_scope: JSHeapBrokerScopeForTesting,
    pub persistent_scope: OptionalPersistentHandlesScope,
    pub current_broker: CurrentHeapBrokerScope,
}

rt::derives!(MaglevTest, base: TestWithNativeContextAndZone);

impl MaglevTest {
    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestVtable {
    pub destroy: unsafe fn(*mut MaglevTest),
    pub delete: unsafe fn(*mut MaglevTest),
    pub set_up: unsafe fn(*mut MaglevTest),
    pub tear_down: unsafe fn(*mut MaglevTest),
    pub test_body: unsafe fn(*mut MaglevTest),
    pub setup: unsafe fn(*mut MaglevTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_TEST_VTABLE: rt::Const<(rt::VTable<MaglevTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

impl MaglevTest {
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MAGLEV_TEST_VTABLE));
        self.broker.construct_with_tracing_enabled(
            TestWithNativeContext::isolate(self),
            self.zone(),
            V8_FLAGS.trace_heap_broker.to_value(),
            CodeKind::MAGLEV,
        );
        self.m().broker_scope = JSHeapBrokerScopeForTesting::with_isolate(
            self.broker.p(),
            TestWithNativeContext::isolate(self),
            self.zone(),
        );
        self.m().persistent_scope = OptionalPersistentHandlesScope::new();
        _ = CurrentHeapBrokerScope::new(self.broker.p());
        if !PersistentHandlesScope::is_active(TestWithNativeContext::isolate(self)) {
            self.persistent_scope
                .emplace_with_arg_2::<Ptr<Isolate>, Ptr<Isolate>>(Ptr::to(&mut TestWithNativeContext::isolate(self)));
        }
        self.broker().set_target_native_context_ref(DirectHandle::from_handle(
            TestWithNativeContext::isolate(self).native_context(),
        ));
    }

    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MAGLEV_TEST_VTABLE));
        if self.persistent_scope.to_bool() {
            Ptr::to(&mut rt::scoped(self.persistent_scope.arrow_mut_2().detach()).0);
        }
        self.persistent_scope.destroy();
        self.broker_scope.destroy();
        self.broker.destroy();
        TestWithNativeContextAndZone::destroy(self);
    }
}
