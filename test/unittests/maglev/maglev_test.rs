// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-test.cc, test/unittests/maglev/maglev-test.h

use crate::lib::__memory::unique_ptr::unique_ptr_PersistentHandles;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_PersistentHandlesScope_0};
use crate::src::compiler::js_heap_broker::{CurrentHeapBrokerScope, JSHeapBroker, JSHeapBrokerScopeForTesting};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::NativeContext;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, TestWithNativeContextAndZone, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, Test_Setup_should_be_spelled_SetUp};

impl MaglevTest {
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_ctor_68185(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = &raw const MaglevTest_VTABLE.0.0.slots as *const rt::Table;
        JSHeapBroker::ctor_bool(
            &raw mut (*this).broker_,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            (*v8_flags.p()).trace_heap_broker.to_bool(),
            code_kind::MAGLEV,
        );
        (*this).broker_scope_ = JSHeapBrokerScopeForTesting::new_Isolate_ptr(
            &raw mut (*this).broker_,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        (*this).persistent_scope_ = __Cr_optional_695cf::<
            PersistentHandlesScope,
            __optional_move_base_PersistentHandlesScope_0,
        >::__Cr_new_5e35f();
        _ = CurrentHeapBrokerScope::new(&raw mut (*this).broker_);
        if !PersistentHandlesScope::IsActive(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
            WithDefaultPlatformMixin<Test>,
            0,
        >(
            this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        )) {
            __Cr_optional_695cf::<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>::__Cr_emplace_Isolate_ptr_ref_467_c744d(&raw mut (*this).persistent_scope_, &mut WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>));
        }
        JSHeapBroker::SetTargetNativeContextRef(
            Self::broker(this),
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
            )),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MaglevTest_VTABLE.0.0.slots as *const rt::Table;
        if __Cr_optional_695cf::<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>::__Cr_to_bool_const_a5a8d(&raw const (*this).persistent_scope_) {
            &mut rt::scoped(PersistentHandlesScope::Detach(__Cr_optional_695cf::<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>::__Cr_op_arrow_85e75(&raw mut (*this).persistent_scope_))).0 as *mut unique_ptr_PersistentHandles;
        }
        __Cr_optional_695cf::<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>::__Cr_dtor_36724(
            &raw mut (*this).persistent_scope_,
        );
        JSHeapBrokerScopeForTesting::dtor(&raw mut (*this).broker_scope_);
        JSHeapBroker::dtor(&raw mut (*this).broker_);
        TestWithNativeContextAndZone::internal_dtor_28ead(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest {
    pub base: TestWithNativeContextAndZone,
    pub broker_: JSHeapBroker,
    pub broker_scope_: JSHeapBrokerScopeForTesting,
    pub persistent_scope_: __Cr_optional_695cf<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>,
    pub current_broker_: CurrentHeapBrokerScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_vtable {
    pub destroy: unsafe fn(*mut MaglevTest),
    pub delete: unsafe fn(*mut MaglevTest),
    pub SetUp: unsafe fn(*mut MaglevTest),
    pub TearDown: unsafe fn(*mut MaglevTest),
    pub TestBody: unsafe fn(*mut MaglevTest),
    pub Setup: unsafe fn(*mut MaglevTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevTest_VTABLE: rt::Const<(rt::VTable<MaglevTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevTest_vtable {
        destroy: MaglevTest::dtor,
        delete: |p0| unsafe {
            MaglevTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevTest {
    #[inline]
    pub unsafe fn broker(this: *mut Self) -> *mut JSHeapBroker { &raw mut (*this).broker_ }
}
