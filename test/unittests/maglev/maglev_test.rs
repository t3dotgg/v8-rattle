// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-test.cc, test/unittests/maglev/maglev-test.h

use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::OptionalPersistentHandlesScope;
use crate::src::compiler::js_heap_broker::{CurrentHeapBrokerScope, JSHeapBroker, JSHeapBrokerScopeForTesting};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::persistent_handles::{PersistentHandles, PersistentHandlesScope};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::NativeContext;
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest {
    pub base: TestWithNativeContextAndZone,
    pub broker: JSHeapBroker,
    pub broker_scope: JSHeapBrokerScopeForTesting,
    pub persistent_scope: OptionalPersistentHandlesScope,
    pub current_broker: CurrentHeapBrokerScope,
}

impl MaglevTest {
    #[inline]
    pub unsafe fn broker(this: *mut Self) -> *mut JSHeapBroker { &raw mut (*this).broker }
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
    type_info: std::ptr::null(),
    slots: MaglevTestVtable {
        destroy: MaglevTest::destroy,
        delete: |p0| unsafe {
            MaglevTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl MaglevTest {
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = rt::table!(MAGLEV_TEST_VTABLE);
        JSHeapBroker::construct_with_tracing_enabled(
            &raw mut (*this).broker,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            V8_FLAGS.trace_heap_broker.to_bool(),
            CodeKind::MAGLEV,
        );
        (*this).broker_scope = JSHeapBrokerScopeForTesting::with_isolate(
            &raw mut (*this).broker,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        (*this).persistent_scope = OptionalPersistentHandlesScope::new();
        _ = CurrentHeapBrokerScope::new(&raw mut (*this).broker);
        if !PersistentHandlesScope::is_active(TestWithNativeContext::isolate(this as *const TestWithNativeContext)) {
            OptionalPersistentHandlesScope::emplace_3::<Isolate>(
                &raw mut (*this).persistent_scope,
                &mut TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            );
        }
        JSHeapBroker::set_target_native_context_ref(
            Self::broker(this),
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(TestWithNativeContext::isolate(
                this as *const TestWithNativeContext,
            ))),
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(MAGLEV_TEST_VTABLE);
        if OptionalPersistentHandlesScope::to_bool(&raw const (*this).persistent_scope) {
            &mut rt::scoped(PersistentHandlesScope::detach(OptionalPersistentHandlesScope::arrow_mut_2(
                &raw mut (*this).persistent_scope,
            )))
            .0 as *mut unique_ptr<PersistentHandles, default_delete<PersistentHandles>>;
        }
        OptionalPersistentHandlesScope::destroy(&raw mut (*this).persistent_scope);
        JSHeapBrokerScopeForTesting::destroy(&raw mut (*this).broker_scope);
        JSHeapBroker::destroy(&raw mut (*this).broker);
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }
}
