// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/finalizer-trait-unittest.cc

use std::ptr;
use crate::include::cppgc::internal::finalizer_trait::FinalizerTrait;
use crate::lib::memory::{
    UniquePtrFinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest,
    UniquePtrFinalizerTraitFinalizerForCustomFinalizationMethodTest,
    UniquePtrFinalizerTraitFinalizerForTypeWithDestructorTest,
    UniquePtrFinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest,
    UniquePtrFinalizerTraitTypeWithPrimitiveHasNoFinalizerTest,
    UniquePtrFinalizerTraitTypeWithoutDestructorHasNoFinalizerTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::test_::unittests::copies::include::cppgc::internal::finalizer_trait::FINALIZER_TRAIT_CALLBACK;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_fn;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeCounter {
    pub _empty: u8,
}

impl InvokeCounter {
    #[inline]
    pub unsafe fn reset() { *INVOKE_COUNTER_CALLCOUNT.p().m() = 0; }

    #[inline]
    pub unsafe fn invoke() { *INVOKE_COUNTER_CALLCOUNT.p().m() = (*INVOKE_COUNTER_CALLCOUNT.p()).wrapping_add(1); }
}

pub static INVOKE_COUNTER_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

// Regular C++ use cases.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithDestructor {
    pub _empty: u8,
}

impl TypeWithDestructor {
    #[inline]
    pub unsafe fn destroy(&self) { InvokeCounter::invoke(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithVirtualDestructorBase {
    pub vptr: Ptr<rt::Table>,
}

impl TypeWithVirtualDestructorBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(TYPE_WITH_VIRTUAL_DESTRUCTOR_BASE_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) {
        ((*self.p().cast::<Ptr<TypeWithVirtualDestructorBaseVtable>>()).destroy)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithVirtualDestructorBaseVtable {
    pub destroy: unsafe fn(*mut TypeWithVirtualDestructorBase),
    pub delete: unsafe fn(*mut TypeWithVirtualDestructorBase),
}

pub static TYPE_WITH_VIRTUAL_DESTRUCTOR_BASE_VTABLE: rt::Const<(rt::VTable<TypeWithVirtualDestructorBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypeWithVirtualDestructorBaseVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithVirtualDestructorChild {
    pub base: TypeWithVirtualDestructorBase,
}

rt::derives!(TypeWithVirtualDestructorChild, base: TypeWithVirtualDestructorBase);

impl TypeWithVirtualDestructorChild {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TypeWithVirtualDestructorBase::new() };
        this.vptr = Ptr::new(rt::table!(TYPE_WITH_VIRTUAL_DESTRUCTOR_CHILD_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        InvokeCounter::invoke();
        TypeWithVirtualDestructorBase::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithVirtualDestructorChildVtable {
    pub destroy: unsafe fn(*mut TypeWithVirtualDestructorChild),
    pub delete: unsafe fn(*mut TypeWithVirtualDestructorChild),
}

pub static TYPE_WITH_VIRTUAL_DESTRUCTOR_CHILD_VTABLE: rt::Const<(rt::VTable<TypeWithVirtualDestructorChildVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypeWithVirtualDestructorChildVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

// Manual dispatch to avoid vtables.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithCustomFinalizationMethod {
    pub _empty: u8,
}

impl TypeWithCustomFinalizationMethod {
    #[inline]
    pub unsafe fn finalize_garbage_collected_object(&self) { InvokeCounter::invoke(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithCustomFinalizationMethodAtBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithCustomFinalizationMethodAtBaseChild {
    pub _empty: u8,
}

impl TypeWithCustomFinalizationMethodAtBaseChild {
    #[inline]
    pub unsafe fn destroy(&self) { InvokeCounter::invoke(); }
}

impl TypeWithCustomFinalizationMethodAtBase {
    pub unsafe fn finalize_garbage_collected_object(&self) {
        // The test knows that base is only inherited by a single child. In practice
        // users can maintain a map of valid types in already existing storage.
        self.p().cast::<TypeWithCustomFinalizationMethodAtBaseChild>().destroy();
    }
}

pub trait Callback: Sized {
    unsafe fn value() -> &'static rt::Const<Option<unsafe fn(*mut rt::c_void)>>;
}

pub unsafe fn expect_finalizer_is_invoked<Type: Copy>(object: Ptr<Type>)
where
    FinalizerTrait<Type>: Callback,
{
    InvokeCounter::reset();
    {
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_fn(c"nullptr".p(), c"FinalizerTrait<Type>::kCallback".p(), Ptr::to(&mut Ptr::null()), <FinalizerTrait<Type> as Callback>::value().p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(),
                    80,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    rt::known(*<FinalizerTrait<Type> as Callback>::value().p())(object.raw() as *mut rt::c_void);
    expect_eq!(
        Ptr::to(&mut 1),
        INVOKE_COUNTER_CALLCOUNT.p(),
        u32,
        usize,
        c"1u",
        c"InvokeCounter::kCallcount",
        c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc",
        82
    );
    rt::operator_delete(object.cast::<rt::c_void>());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest {
    pub base: Test,
}

rt::derives!(FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest, base: Test);

impl FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest {
    pub unsafe fn test_body(&self) {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid_fn(c"nullptr".p(), c"FinalizerTrait<TypeWithoutDestructor>::kCallback".p(), Ptr::null(), *FINALIZER_TRAIT_CALLBACK.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(),
                    91,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FinalizerTrait".p(), rt::zeroed!(allocator<i8>))).0), c"TypeWithoutDestructorHasNoFinalizer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 88)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), 88), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), 88), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFinalizerTraitTypeWithoutDestructorHasNoFinalizerTest>(TestFactoryImpl::<FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest>::new_finalizer_trait_type_without_destructor_has_no_finalizer_test())).0).release().cast())
    };
}

impl FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FINALIZER_TRAIT_TYPE_WITHOUT_DESTRUCTOR_HAS_NO_FINALIZER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitTypeWithoutDestructorHasNoFinalizerTestVtable {
    pub destroy: unsafe fn(*mut FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest),
    pub delete: unsafe fn(*mut FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest),
    pub set_up: unsafe fn(*mut FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest),
    pub tear_down: unsafe fn(*mut FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest),
    pub test_body: unsafe fn(*mut FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest),
    pub setup:
        unsafe fn(*mut FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FINALIZER_TRAIT_TYPE_WITHOUT_DESTRUCTOR_HAS_NO_FINALIZER_TEST_VTABLE: rt::Const<(
    rt::VTable<FinalizerTraitTypeWithoutDestructorHasNoFinalizerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FinalizerTraitTypeWithoutDestructorHasNoFinalizerTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest {
    pub base: Test,
}

rt::derives!(FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest, base: Test);

impl FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest {
    pub unsafe fn test_body(&self) {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid_fn(c"nullptr".p(), c"FinalizerTrait<TypeWithPrimitive>::kCallback".p(), Ptr::null(), *FINALIZER_TRAIT_CALLBACK.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(),
                    97,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static FINALIZER_TRAIT_TYPE_WITH_PRIMITIVE_HAS_NO_FINALIZER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_finalizer_trait_type_with_primitive_has_no_finalizer_test_test_info() {
    *FINALIZER_TRAIT_TYPE_WITH_PRIMITIVE_HAS_NO_FINALIZER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FinalizerTrait".p(), rt::zeroed!(allocator<i8>))).0), c"TypeWithPrimitiveHasNoFinalizer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 94)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), 94), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), 94), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFinalizerTraitTypeWithPrimitiveHasNoFinalizerTest>(TestFactoryImpl::<FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest>::new_finalizer_trait_type_with_primitive_has_no_finalizer_test())).0).release().cast())
    };
}

impl FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FINALIZER_TRAIT_TYPE_WITH_PRIMITIVE_HAS_NO_FINALIZER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitTypeWithPrimitiveHasNoFinalizerTestVtable {
    pub destroy: unsafe fn(*mut FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest),
    pub delete: unsafe fn(*mut FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest),
    pub set_up: unsafe fn(*mut FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest),
    pub tear_down: unsafe fn(*mut FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest),
    pub test_body: unsafe fn(*mut FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest),
    pub setup: unsafe fn(*mut FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FINALIZER_TRAIT_TYPE_WITH_PRIMITIVE_HAS_NO_FINALIZER_TEST_VTABLE: rt::Const<(
    rt::VTable<FinalizerTraitTypeWithPrimitiveHasNoFinalizerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FinalizerTraitTypeWithPrimitiveHasNoFinalizerTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitFinalizerForTypeWithDestructorTest {
    pub base: Test,
}

rt::derives!(FinalizerTraitFinalizerForTypeWithDestructorTest, base: Test);

impl FinalizerTraitFinalizerForTypeWithDestructorTest {
    pub unsafe fn test_body(&self) {
        expect_finalizer_is_invoked::<TypeWithDestructor>(rt::operator_new(size_of::<TypeWithDestructor>()).cast());
    }
}

pub static FINALIZER_TRAIT_FINALIZER_FOR_TYPE_WITH_DESTRUCTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_finalizer_trait_finalizer_for_type_with_destructor_test_test_info() {
    *FINALIZER_TRAIT_FINALIZER_FOR_TYPE_WITH_DESTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FinalizerTrait".p(), rt::zeroed!(allocator<i8>))).0), c"FinalizerForTypeWithDestructor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 100)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), 100), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), 100), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFinalizerTraitFinalizerForTypeWithDestructorTest>(TestFactoryImpl::<FinalizerTraitFinalizerForTypeWithDestructorTest>::new_finalizer_trait_finalizer_for_type_with_destructor_test())).0).release().cast())
    };
}

impl FinalizerTraitFinalizerForTypeWithDestructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FINALIZER_TRAIT_FINALIZER_FOR_TYPE_WITH_DESTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitFinalizerForTypeWithDestructorTestVtable {
    pub destroy: unsafe fn(*mut FinalizerTraitFinalizerForTypeWithDestructorTest),
    pub delete: unsafe fn(*mut FinalizerTraitFinalizerForTypeWithDestructorTest),
    pub set_up: unsafe fn(*mut FinalizerTraitFinalizerForTypeWithDestructorTest),
    pub tear_down: unsafe fn(*mut FinalizerTraitFinalizerForTypeWithDestructorTest),
    pub test_body: unsafe fn(*mut FinalizerTraitFinalizerForTypeWithDestructorTest),
    pub setup: unsafe fn(*mut FinalizerTraitFinalizerForTypeWithDestructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FINALIZER_TRAIT_FINALIZER_FOR_TYPE_WITH_DESTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<FinalizerTraitFinalizerForTypeWithDestructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FinalizerTraitFinalizerForTypeWithDestructorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest {
    pub base: Test,
}

rt::derives!(FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest, base: Test);

impl FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest {
    pub unsafe fn test_body(&self) {
        let base = rt::new_at(
            rt::operator_new(size_of::<TypeWithVirtualDestructorChild>()).cast::<TypeWithVirtualDestructorChild>(),
            TypeWithVirtualDestructorChild::new(),
        )
        .cast::<TypeWithVirtualDestructorBase>();
        expect_finalizer_is_invoked(base);
    }
}

pub static FINALIZER_TRAIT_FINALIZER_FOR_TYPE_WITH_VIRTUAL_BASE_DTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_finalizer_trait_finalizer_for_type_with_virtual_base_dtor_test_test_info() {
    *FINALIZER_TRAIT_FINALIZER_FOR_TYPE_WITH_VIRTUAL_BASE_DTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FinalizerTrait".p(), rt::zeroed!(allocator<i8>))).0), c"FinalizerForTypeWithVirtualBaseDtor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 104)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), 104), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), 104), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest>(TestFactoryImpl::<FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest>::new_finalizer_trait_finalizer_for_type_with_virtual_base_dtor_test())).0).release().cast())
    };
}

impl FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FINALIZER_TRAIT_FINALIZER_FOR_TYPE_WITH_VIRTUAL_BASE_DTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTestVtable {
    pub destroy: unsafe fn(*mut FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest),
    pub delete: unsafe fn(*mut FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest),
    pub set_up: unsafe fn(*mut FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest),
    pub tear_down: unsafe fn(*mut FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest),
    pub test_body: unsafe fn(*mut FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest),
    pub setup:
        unsafe fn(*mut FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FINALIZER_TRAIT_FINALIZER_FOR_TYPE_WITH_VIRTUAL_BASE_DTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitFinalizerForCustomFinalizationMethodTest {
    pub base: Test,
}

rt::derives!(FinalizerTraitFinalizerForCustomFinalizationMethodTest, base: Test);

impl FinalizerTraitFinalizerForCustomFinalizationMethodTest {
    pub unsafe fn test_body(&self) {
        expect_finalizer_is_invoked::<TypeWithCustomFinalizationMethod>(
            rt::operator_new(size_of::<TypeWithCustomFinalizationMethod>()).cast(),
        );
    }
}

pub static FINALIZER_TRAIT_FINALIZER_FOR_CUSTOM_FINALIZATION_METHOD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_finalizer_trait_finalizer_for_custom_finalization_method_test_test_info() {
    *FINALIZER_TRAIT_FINALIZER_FOR_CUSTOM_FINALIZATION_METHOD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FinalizerTrait".p(), rt::zeroed!(allocator<i8>))).0), c"FinalizerForCustomFinalizationMethod".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 109)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), 109), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), 109), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFinalizerTraitFinalizerForCustomFinalizationMethodTest>(TestFactoryImpl::<FinalizerTraitFinalizerForCustomFinalizationMethodTest>::new_finalizer_trait_finalizer_for_custom_finalization_method_test())).0).release().cast())
    };
}

impl FinalizerTraitFinalizerForCustomFinalizationMethodTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FINALIZER_TRAIT_FINALIZER_FOR_CUSTOM_FINALIZATION_METHOD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitFinalizerForCustomFinalizationMethodTestVtable {
    pub destroy: unsafe fn(*mut FinalizerTraitFinalizerForCustomFinalizationMethodTest),
    pub delete: unsafe fn(*mut FinalizerTraitFinalizerForCustomFinalizationMethodTest),
    pub set_up: unsafe fn(*mut FinalizerTraitFinalizerForCustomFinalizationMethodTest),
    pub tear_down: unsafe fn(*mut FinalizerTraitFinalizerForCustomFinalizationMethodTest),
    pub test_body: unsafe fn(*mut FinalizerTraitFinalizerForCustomFinalizationMethodTest),
    pub setup:
        unsafe fn(*mut FinalizerTraitFinalizerForCustomFinalizationMethodTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FINALIZER_TRAIT_FINALIZER_FOR_CUSTOM_FINALIZATION_METHOD_TEST_VTABLE: rt::Const<(
    rt::VTable<FinalizerTraitFinalizerForCustomFinalizationMethodTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FinalizerTraitFinalizerForCustomFinalizationMethodTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest {
    pub base: Test,
}

rt::derives!(FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest, base: Test);

impl FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest {
    pub unsafe fn test_body(&self) {
        let base = rt::operator_new(size_of::<TypeWithCustomFinalizationMethodAtBaseChild>())
            .cast::<TypeWithCustomFinalizationMethodAtBase>();
        expect_finalizer_is_invoked(base);
    }
}

pub static FINALIZER_TRAIT_FINALIZER_FOR_CUSTOM_FINALIZATION_METHOD_IN_BASE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_finalizer_trait_finalizer_for_custom_finalization_method_in_base_test_test_info() {
    *FINALIZER_TRAIT_FINALIZER_FOR_CUSTOM_FINALIZATION_METHOD_IN_BASE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FinalizerTrait".p(), rt::zeroed!(allocator<i8>))).0), c"FinalizerForCustomFinalizationMethodInBase".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 113)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), 113), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".p(), 113), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest>(TestFactoryImpl::<FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest>::new_finalizer_trait_finalizer_for_custom_finalization_method_in_base_test())).0).release().cast())
    };
}

impl FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(FINALIZER_TRAIT_FINALIZER_FOR_CUSTOM_FINALIZATION_METHOD_IN_BASE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTestVtable {
    pub destroy: unsafe fn(*mut FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest),
    pub delete: unsafe fn(*mut FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest),
    pub set_up: unsafe fn(*mut FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest),
    pub tear_down: unsafe fn(*mut FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest),
    pub test_body: unsafe fn(*mut FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest),
    pub setup: unsafe fn(
        *mut FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FINALIZER_TRAIT_FINALIZER_FOR_CUSTOM_FINALIZATION_METHOD_IN_BASE_TEST_VTABLE: rt::Const<(
    rt::VTable<FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
