// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/finalizer-trait-unittest.cc

use crate::include::cppgc::internal::finalizer_trait::{FinalizerTrait, KCallback};
use crate::lib::memory::{
    UniquePtrFinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest,
    UniquePtrFinalizerTraitFinalizerForCustomFinalizationMethodTest,
    UniquePtrFinalizerTraitFinalizerForTypeWithDestructorTest,
    UniquePtrFinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest,
    UniquePtrFinalizerTraitTypeWithPrimitiveHasNoFinalizerTest,
    UniquePtrFinalizerTraitTypeWithoutDestructorHasNoFinalizerTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::samples::cppgc::hello_world::Destroy;
use crate::test_::unittests::copies::include::cppgc::internal::finalizer_trait::FINALIZER_TRAIT_CALLBACK;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_fn;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeCounter {
    pub _empty: u8,
}

impl InvokeCounter {
    #[inline]
    pub unsafe fn reset() { *INVOKE_COUNTER_CALLCOUNT.p() = 0; }

    #[inline]
    pub unsafe fn invoke() { *INVOKE_COUNTER_CALLCOUNT.p() = (*INVOKE_COUNTER_CALLCOUNT.p()).wrapping_add(1); }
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
    pub unsafe fn destroy(this: *mut Self) { InvokeCounter::invoke(); }
}

impl Destroy for TypeWithDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TypeWithDestructor::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithVirtualDestructorBase {
    pub vptr: *const rt::Table,
}

impl TypeWithVirtualDestructorBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const TYPE_WITH_VIRTUAL_DESTRUCTOR_BASE_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
        type_info: std::ptr::null(),
        slots: TypeWithVirtualDestructorBaseVtable {
            destroy: TypeWithVirtualDestructorBase::destroy,
            delete: |p0| unsafe {
                TypeWithVirtualDestructorBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithVirtualDestructorChild {
    pub base: TypeWithVirtualDestructorBase,
}

impl TypeWithVirtualDestructorChild {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TypeWithVirtualDestructorBase::new() };
        this.base.vptr = &raw const TYPE_WITH_VIRTUAL_DESTRUCTOR_CHILD_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InvokeCounter::invoke();
        TypeWithVirtualDestructorBase::destroy(this as *mut TypeWithVirtualDestructorBase);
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
        type_info: std::ptr::null(),
        slots: TypeWithVirtualDestructorChildVtable {
            destroy: TypeWithVirtualDestructorChild::destroy,
            delete: |p0| unsafe {
                TypeWithVirtualDestructorChild::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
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
    pub unsafe fn finalize_garbage_collected_object(this: *mut Self) { InvokeCounter::invoke(); }
}

pub trait FinalizeGarbageCollectedObject: Sized {
    unsafe fn finalize_garbage_collected_object(this: *mut Self);
}

impl FinalizeGarbageCollectedObject for TypeWithCustomFinalizationMethod {
    #[inline(always)]
    unsafe fn finalize_garbage_collected_object(this: *mut Self) {
        TypeWithCustomFinalizationMethod::finalize_garbage_collected_object(this)
    }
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
    pub unsafe fn destroy(this: *mut Self) { InvokeCounter::invoke(); }
}

impl TypeWithCustomFinalizationMethodAtBase {
    pub unsafe fn finalize_garbage_collected_object(this: *mut Self) {
        // The test knows that base is only inherited by a single child. In practice
        // users can maintain a map of valid types in already existing storage.
        TypeWithCustomFinalizationMethodAtBaseChild::destroy(this as *mut TypeWithCustomFinalizationMethodAtBaseChild);
    }
}

impl FinalizeGarbageCollectedObject for TypeWithCustomFinalizationMethodAtBase {
    #[inline(always)]
    unsafe fn finalize_garbage_collected_object(this: *mut Self) {
        TypeWithCustomFinalizationMethodAtBase::finalize_garbage_collected_object(this)
    }
}

pub unsafe fn expect_finalizer_is_invoked<Type: Copy>(object: *mut Type)
where
    FinalizerTrait<Type>: KCallback,
{
    InvokeCounter::reset();
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne_fn(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"FinalizerTrait<Type>::kCallback".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            <FinalizerTrait<Type> as KCallback>::value().p(),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                    80,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    rt::known(*<FinalizerTrait<Type> as KCallback>::value().p())(object as *mut rt::c_void);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<u32, usize>(
            &raw mut gtest_ar,
            c"1u".as_ptr(),
            c"InvokeCounter::kCallcount".as_ptr(),
            &1,
            INVOKE_COUNTER_CALLCOUNT.p(),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                    82,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    rt::operator_delete(object as *mut rt::c_void);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest {
    pub base: Test,
}

impl FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_fn(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"FinalizerTrait<TypeWithoutDestructor>::kCallback".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                *FINALIZER_TRAIT_CALLBACK.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFinalizerTraitTypeWithoutDestructorHasNoFinalizerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FinalizerTrait".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeWithoutDestructorHasNoFinalizer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                88,
            ),
            UniquePtrFinalizerTraitTypeWithoutDestructorHasNoFinalizerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest>>(TestFactoryImplVtable::<FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest>::new_finalizer_trait_type_without_destructor_has_no_finalizer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FINALIZER_TRAIT_TYPE_WITHOUT_DESTRUCTOR_HAS_NO_FINALIZER_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: FinalizerTraitTypeWithoutDestructorHasNoFinalizerTestVtable {
        destroy: FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest::destroy,
        delete: |p0| unsafe {
            FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FinalizerTraitTypeWithoutDestructorHasNoFinalizerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest {
    pub base: Test,
}

impl FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_fn(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"FinalizerTrait<TypeWithPrimitive>::kCallback".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                *FINALIZER_TRAIT_CALLBACK.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FINALIZER_TRAIT_TYPE_WITH_PRIMITIVE_HAS_NO_FINALIZER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_finalizer_trait_type_with_primitive_has_no_finalizer_test_test_info() {
    *FINALIZER_TRAIT_TYPE_WITH_PRIMITIVE_HAS_NO_FINALIZER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFinalizerTraitTypeWithPrimitiveHasNoFinalizerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FinalizerTrait".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeWithPrimitiveHasNoFinalizer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                94,
            ),
            UniquePtrFinalizerTraitTypeWithPrimitiveHasNoFinalizerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest>>(TestFactoryImplVtable::<FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest>::new_finalizer_trait_type_with_primitive_has_no_finalizer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const FINALIZER_TRAIT_TYPE_WITH_PRIMITIVE_HAS_NO_FINALIZER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: FinalizerTraitTypeWithPrimitiveHasNoFinalizerTestVtable {
        destroy: FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest::destroy,
        delete: |p0| unsafe {
            FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FinalizerTraitTypeWithPrimitiveHasNoFinalizerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitFinalizerForTypeWithDestructorTest {
    pub base: Test,
}

impl FinalizerTraitFinalizerForTypeWithDestructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_finalizer_is_invoked::<TypeWithDestructor>(
            rt::operator_new(size_of::<TypeWithDestructor>()) as *mut TypeWithDestructor
        );
    }
}

pub static FINALIZER_TRAIT_FINALIZER_FOR_TYPE_WITH_DESTRUCTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_finalizer_trait_finalizer_for_type_with_destructor_test_test_info() {
    *FINALIZER_TRAIT_FINALIZER_FOR_TYPE_WITH_DESTRUCTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFinalizerTraitFinalizerForTypeWithDestructorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FinalizerTrait".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FinalizerForTypeWithDestructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                100,
            ),
            UniquePtrFinalizerTraitFinalizerForTypeWithDestructorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FinalizerTraitFinalizerForTypeWithDestructorTest>>(TestFactoryImplVtable::<FinalizerTraitFinalizerForTypeWithDestructorTest>::new_finalizer_trait_finalizer_for_type_with_destructor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FinalizerTraitFinalizerForTypeWithDestructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const FINALIZER_TRAIT_FINALIZER_FOR_TYPE_WITH_DESTRUCTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: FinalizerTraitFinalizerForTypeWithDestructorTestVtable {
        destroy: FinalizerTraitFinalizerForTypeWithDestructorTest::destroy,
        delete: |p0| unsafe {
            FinalizerTraitFinalizerForTypeWithDestructorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FinalizerTraitFinalizerForTypeWithDestructorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest {
    pub base: Test,
}

impl FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let base = rt::new_at(
            rt::operator_new(size_of::<TypeWithVirtualDestructorChild>()) as *mut TypeWithVirtualDestructorChild,
            TypeWithVirtualDestructorChild::new(),
        ) as *mut TypeWithVirtualDestructorBase;
        expect_finalizer_is_invoked::<TypeWithVirtualDestructorBase>(base);
    }
}

pub static FINALIZER_TRAIT_FINALIZER_FOR_TYPE_WITH_VIRTUAL_BASE_DTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_finalizer_trait_finalizer_for_type_with_virtual_base_dtor_test_test_info() {
    *FINALIZER_TRAIT_FINALIZER_FOR_TYPE_WITH_VIRTUAL_BASE_DTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FinalizerTrait".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FinalizerForTypeWithVirtualBaseDtor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                104,
            ),
            UniquePtrFinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest>>(TestFactoryImplVtable::<FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest>::new_finalizer_trait_finalizer_for_type_with_virtual_base_dtor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FINALIZER_TRAIT_FINALIZER_FOR_TYPE_WITH_VIRTUAL_BASE_DTOR_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTestVtable {
        destroy: FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest::destroy,
        delete: |p0| unsafe {
            FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FinalizerTraitFinalizerForTypeWithVirtualBaseDtorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitFinalizerForCustomFinalizationMethodTest {
    pub base: Test,
}

impl FinalizerTraitFinalizerForCustomFinalizationMethodTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_finalizer_is_invoked::<TypeWithCustomFinalizationMethod>(rt::operator_new(size_of::<
            TypeWithCustomFinalizationMethod,
        >())
            as *mut TypeWithCustomFinalizationMethod);
    }
}

pub static FINALIZER_TRAIT_FINALIZER_FOR_CUSTOM_FINALIZATION_METHOD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_finalizer_trait_finalizer_for_custom_finalization_method_test_test_info() {
    *FINALIZER_TRAIT_FINALIZER_FOR_CUSTOM_FINALIZATION_METHOD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFinalizerTraitFinalizerForCustomFinalizationMethodTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FinalizerTrait".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FinalizerForCustomFinalizationMethod".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                109,
            ),
            UniquePtrFinalizerTraitFinalizerForCustomFinalizationMethodTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FinalizerTraitFinalizerForCustomFinalizationMethodTest>>(TestFactoryImplVtable::<FinalizerTraitFinalizerForCustomFinalizationMethodTest>::new_finalizer_trait_finalizer_for_custom_finalization_method_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FinalizerTraitFinalizerForCustomFinalizationMethodTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FINALIZER_TRAIT_FINALIZER_FOR_CUSTOM_FINALIZATION_METHOD_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: FinalizerTraitFinalizerForCustomFinalizationMethodTestVtable {
        destroy: FinalizerTraitFinalizerForCustomFinalizationMethodTest::destroy,
        delete: |p0| unsafe {
            FinalizerTraitFinalizerForCustomFinalizationMethodTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FinalizerTraitFinalizerForCustomFinalizationMethodTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest {
    pub base: Test,
}

impl FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let base = rt::operator_new(size_of::<TypeWithCustomFinalizationMethodAtBaseChild>())
            as *mut TypeWithCustomFinalizationMethodAtBase;
        expect_finalizer_is_invoked::<TypeWithCustomFinalizationMethodAtBase>(base);
    }
}

pub static FINALIZER_TRAIT_FINALIZER_FOR_CUSTOM_FINALIZATION_METHOD_IN_BASE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_finalizer_trait_finalizer_for_custom_finalization_method_in_base_test_test_info() {
    *FINALIZER_TRAIT_FINALIZER_FOR_CUSTOM_FINALIZATION_METHOD_IN_BASE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FinalizerTrait".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FinalizerForCustomFinalizationMethodInBase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                113,
            ),
            UniquePtrFinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest>,
                >(TestFactoryImplVtable::<
                    FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest,
                >::new_finalizer_trait_finalizer_for_custom_finalization_method_in_base_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const FINALIZER_TRAIT_FINALIZER_FOR_CUSTOM_FINALIZATION_METHOD_IN_BASE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTestVtable {
        destroy: FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest::destroy,
        delete: |p0| unsafe {
            FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FinalizerTraitFinalizerForCustomFinalizationMethodInBaseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
