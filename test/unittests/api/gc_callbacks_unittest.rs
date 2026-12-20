// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/gc-callbacks-unittest.cc

use crate::include::v8_callbacks::{
    GCCallbackFlags, GCType, kGCCallbackFlagCollectAllAvailableGarbage, kGCCallbackFlagLastResort, kGCTypeAll,
    kNoGCCallbackFlags,
};
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{Object, ReadOnly};
use crate::include::v8_primitive::{Integer, Name, String_};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__functional::function::__Cr_function_c4f7d;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_6787_56787, make_unique_T_712, unique_ptr_3366, unique_ptr_4e27, unique_ptr_933f,
    unique_ptr_DeathTest,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_Handle_FixedArray;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_5d25d, base_CmpEQImpl_T_T_424_88ed3,
};
use crate::src::common::globals::garbage_collection_reason;
use crate::src::flags::flags::{FlagValue, FlagValues, v8_flags};
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::objects::KEEP_INOBJECT_PROPERTIES;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperGT_usize_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_GCCallbacksTest, GetTypeId_TestWithHeapInternalsAndContext,
};
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals};
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    AlwaysTrue, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTest {
    pub base: WithContextMixin<TestWithHeapInternals>,
    pub gc_callbacks_isolate_: *mut Isolate,
    pub prologue_call_count_: i32,
    pub epilogue_call_count_: i32,
    pub prologue_call_count_second_: i32,
    pub epilogue_call_count_second_: i32,
    pub prologue_call_count_alloc_: i32,
    pub epilogue_call_count_alloc_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTest_vtable {
    pub destroy: unsafe fn(*mut GCCallbacksTest),
    pub delete: unsafe fn(*mut GCCallbacksTest),
    pub SetUp: unsafe fn(*mut GCCallbacksTest),
    pub TearDown: unsafe fn(*mut GCCallbacksTest),
    pub TestBody: unsafe fn(*mut GCCallbacksTest),
    pub Setup: unsafe fn(*mut GCCallbacksTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCCallbacksTest_VTABLE: rt::Const<(rt::VTable<GCCallbacksTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCCallbacksTest_vtable {
        destroy: GCCallbacksTest::dtor,
        delete: |p0| unsafe {
            GCCallbacksTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: GCCallbacksTest::SetUp,
        TearDown: GCCallbacksTest::TearDown,
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCCallbacksTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) = &raw const GCCallbacksTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).gc_callbacks_isolate_ = std::ptr::null_mut::<Isolate>();
        (*this).prologue_call_count_ = 0;
        (*this).epilogue_call_count_ = 0;
        (*this).prologue_call_count_second_ = 0;
        (*this).epilogue_call_count_second_ = 0;
        (*this).prologue_call_count_alloc_ = 0;
        (*this).epilogue_call_count_alloc_ = 0;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }

    #[inline]
    pub unsafe fn PrologueCallbackAlloc(isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(flags, kNoGCCallbackFlags);
        rt::check!(_cmp, V8_Fatal, c"flags == v8::kNoGCCallbackFlags");
        let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
            (**GCCallbacksTest_current_test_.p()).gc_callbacks_isolate_,
            isolate,
        );
        rt::check!(_cmp, V8_Fatal, c"current_test_->gc_callbacks_isolate_ == isolate");
        let p_1 = &raw mut (**GCCallbacksTest_current_test_.p()).prologue_call_count_alloc_;
        *p_1 = (*p_1).wrapping_add(1);
        if !FlagValues::single_generation.to_bool() {
            // Simulate full heap to see if we will reenter this callback
            TestWithHeapInternals::SimulateFullSpace_NewSpace_ptr(
                *GCCallbacksTest_current_test_.p() as *mut TestWithHeapInternals,
                Heap::new_space(TestWithHeapInternals::heap(
                    *GCCallbacksTest_current_test_.p() as *const TestWithHeapInternals
                )),
                std::ptr::null_mut::<vector_Handle_FixedArray>(),
            );
        }
        let obj = Object::New(isolate);
        rt::check!(!obj.base.base.IsEmpty(), V8_Fatal, c"!obj.IsEmpty()");
        TestWithHeapInternals::InvokeAtomicMajorGC(*GCCallbacksTest_current_test_.p() as *mut TestWithHeapInternals);
    }

    #[inline]
    pub unsafe fn EpilogueCallbackAlloc(isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(flags, kNoGCCallbackFlags);
        rt::check!(_cmp, V8_Fatal, c"flags == v8::kNoGCCallbackFlags");
        let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
            (**GCCallbacksTest_current_test_.p()).gc_callbacks_isolate_,
            isolate,
        );
        rt::check!(_cmp, V8_Fatal, c"current_test_->gc_callbacks_isolate_ == isolate");
        let p_1 = &raw mut (**GCCallbacksTest_current_test_.p()).epilogue_call_count_alloc_;
        *p_1 = (*p_1).wrapping_add(1);
        if !FlagValues::single_generation.to_bool() {
            // Simulate full heap to see if we will reenter this callback
            TestWithHeapInternals::SimulateFullSpace_NewSpace_ptr(
                *GCCallbacksTest_current_test_.p() as *mut TestWithHeapInternals,
                Heap::new_space(TestWithHeapInternals::heap(
                    *GCCallbacksTest_current_test_.p() as *const TestWithHeapInternals
                )),
                std::ptr::null_mut::<vector_Handle_FixedArray>(),
            );
        }
        let obj = Object::New(isolate);
        rt::check!(!obj.base.base.IsEmpty(), V8_Fatal, c"!obj.IsEmpty()");
        TestWithHeapInternals::InvokeAtomicMajorGC(*GCCallbacksTest_current_test_.p() as *mut TestWithHeapInternals);
    }

    #[inline]
    pub unsafe fn PrologueCallback(isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(flags, kNoGCCallbackFlags);
        rt::check!(_cmp, V8_Fatal, c"flags == v8::kNoGCCallbackFlags");
        let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
            (**GCCallbacksTest_current_test_.p()).gc_callbacks_isolate_,
            isolate,
        );
        rt::check!(_cmp, V8_Fatal, c"current_test_->gc_callbacks_isolate_ == isolate");
        let p_1 = &raw mut (**GCCallbacksTest_current_test_.p()).prologue_call_count_;
        *p_1 = (*p_1).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn EpilogueCallback(isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(flags, kNoGCCallbackFlags);
        rt::check!(_cmp, V8_Fatal, c"flags == v8::kNoGCCallbackFlags");
        let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
            (**GCCallbacksTest_current_test_.p()).gc_callbacks_isolate_,
            isolate,
        );
        rt::check!(_cmp, V8_Fatal, c"current_test_->gc_callbacks_isolate_ == isolate");
        let p_1 = &raw mut (**GCCallbacksTest_current_test_.p()).epilogue_call_count_;
        *p_1 = (*p_1).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn PrologueCallbackSecond(isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(flags, kNoGCCallbackFlags);
        rt::check!(_cmp, V8_Fatal, c"flags == v8::kNoGCCallbackFlags");
        let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
            (**GCCallbacksTest_current_test_.p()).gc_callbacks_isolate_,
            isolate,
        );
        rt::check!(_cmp, V8_Fatal, c"current_test_->gc_callbacks_isolate_ == isolate");
        let p_1 = &raw mut (**GCCallbacksTest_current_test_.p()).prologue_call_count_second_;
        *p_1 = (*p_1).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn EpilogueCallbackSecond(isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(flags, kNoGCCallbackFlags);
        rt::check!(_cmp, V8_Fatal, c"flags == v8::kNoGCCallbackFlags");
        let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
            (**GCCallbacksTest_current_test_.p()).gc_callbacks_isolate_,
            isolate,
        );
        rt::check!(_cmp, V8_Fatal, c"current_test_->gc_callbacks_isolate_ == isolate");
        let p_1 = &raw mut (**GCCallbacksTest_current_test_.p()).epilogue_call_count_second_;
        *p_1 = (*p_1).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) {
        Test::SetUp(this as *mut Test);
        *GCCallbacksTest_current_test_.p() = this;
    }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) {
        *GCCallbacksTest_current_test_.p() = std::ptr::null_mut::<Self>();
        Test::TearDown(this as *mut Test);
    }
}

pub static GCCallbacksTest_current_test_: rt::Global<*mut GCCallbacksTest> =
    rt::Global::new(std::ptr::null_mut::<GCCallbacksTest>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTest_GCCallbacks_Test {
    pub base: GCCallbacksTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTest_GCCallbacks_Test_vtable {
    pub destroy: unsafe fn(*mut GCCallbacksTest_GCCallbacks_Test),
    pub delete: unsafe fn(*mut GCCallbacksTest_GCCallbacks_Test),
    pub SetUp: unsafe fn(*mut GCCallbacksTest_GCCallbacks_Test),
    pub TearDown: unsafe fn(*mut GCCallbacksTest_GCCallbacks_Test),
    pub TestBody: unsafe fn(*mut GCCallbacksTest_GCCallbacks_Test),
    pub Setup: unsafe fn(*mut GCCallbacksTest_GCCallbacks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCCallbacksTest_GCCallbacks_Test_VTABLE: rt::Const<(rt::VTable<GCCallbacksTest_GCCallbacks_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCCallbacksTest_GCCallbacks_Test_vtable {
            destroy: GCCallbacksTest_GCCallbacks_Test::dtor,
            delete: |p0| unsafe {
                GCCallbacksTest_GCCallbacks_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { GCCallbacksTest::SetUp(p0 as *mut GCCallbacksTest) },
            TearDown: |p0| unsafe { GCCallbacksTest::TearDown(p0 as *mut GCCallbacksTest) },
            TestBody: GCCallbacksTest_GCCallbacks_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GCCallbacksTest_GCCallbacks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCCallbacksTest::ctor(this as *mut GCCallbacksTest);
        *(this as *mut *const rt::Table) =
            &raw const GCCallbacksTest_GCCallbacks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // For SimulateFullSpace in PrologueCallbackAlloc and EpilogueCallbackAlloc.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        ) as *mut Isolate;
        (*this).base.gc_callbacks_isolate_ = isolate;
        Isolate::AddGCPrologueCallback(isolate, Some(GCCallbacksTest::PrologueCallback), kGCTypeAll);
        Isolate::AddGCEpilogueCallback(isolate, Some(GCCallbacksTest::EpilogueCallback), kGCTypeAll);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, (*this).base.prologue_call_count_);
        rt::check!(_cmp, V8_Fatal, c"0 == prologue_call_count_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, (*this).base.epilogue_call_count_);
        rt::check!(_cmp, V8_Fatal, c"0 == epilogue_call_count_");
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*this).base.prologue_call_count_);
        rt::check!(_cmp, V8_Fatal, c"1 == prologue_call_count_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*this).base.epilogue_call_count_);
        rt::check!(_cmp, V8_Fatal, c"1 == epilogue_call_count_");
        Isolate::AddGCPrologueCallback(isolate, Some(GCCallbacksTest::PrologueCallbackSecond), kGCTypeAll);
        Isolate::AddGCEpilogueCallback(isolate, Some(GCCallbacksTest::EpilogueCallbackSecond), kGCTypeAll);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*this).base.prologue_call_count_);
        rt::check!(_cmp, V8_Fatal, c"2 == prologue_call_count_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*this).base.epilogue_call_count_);
        rt::check!(_cmp, V8_Fatal, c"2 == epilogue_call_count_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*this).base.prologue_call_count_second_);
        rt::check!(_cmp, V8_Fatal, c"1 == prologue_call_count_second_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*this).base.epilogue_call_count_second_);
        rt::check!(_cmp, V8_Fatal, c"1 == epilogue_call_count_second_");
        Isolate::RemoveGCPrologueCallback(isolate, Some(GCCallbacksTest::PrologueCallback));
        Isolate::RemoveGCEpilogueCallback(isolate, Some(GCCallbacksTest::EpilogueCallback));
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*this).base.prologue_call_count_);
        rt::check!(_cmp, V8_Fatal, c"2 == prologue_call_count_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*this).base.epilogue_call_count_);
        rt::check!(_cmp, V8_Fatal, c"2 == epilogue_call_count_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*this).base.prologue_call_count_second_);
        rt::check!(_cmp, V8_Fatal, c"2 == prologue_call_count_second_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*this).base.epilogue_call_count_second_);
        rt::check!(_cmp, V8_Fatal, c"2 == epilogue_call_count_second_");
        Isolate::RemoveGCPrologueCallback(isolate, Some(GCCallbacksTest::PrologueCallbackSecond));
        Isolate::RemoveGCEpilogueCallback(isolate, Some(GCCallbacksTest::EpilogueCallbackSecond));
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*this).base.prologue_call_count_);
        rt::check!(_cmp, V8_Fatal, c"2 == prologue_call_count_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*this).base.epilogue_call_count_);
        rt::check!(_cmp, V8_Fatal, c"2 == epilogue_call_count_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*this).base.prologue_call_count_second_);
        rt::check!(_cmp, V8_Fatal, c"2 == prologue_call_count_second_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*this).base.epilogue_call_count_second_);
        rt::check!(_cmp, V8_Fatal, c"2 == epilogue_call_count_second_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, (*this).base.prologue_call_count_alloc_);
        rt::check!(_cmp, V8_Fatal, c"0 == prologue_call_count_alloc_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, (*this).base.epilogue_call_count_alloc_);
        rt::check!(_cmp, V8_Fatal, c"0 == epilogue_call_count_alloc_");
        Isolate::AddGCPrologueCallback(isolate, Some(GCCallbacksTest::PrologueCallbackAlloc), kGCTypeAll);
        Isolate::AddGCEpilogueCallback(isolate, Some(GCCallbacksTest::EpilogueCallbackAlloc), kGCTypeAll);
        TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*this).base.prologue_call_count_alloc_);
        rt::check!(_cmp, V8_Fatal, c"1 == prologue_call_count_alloc_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*this).base.epilogue_call_count_alloc_);
        rt::check!(_cmp, V8_Fatal, c"1 == epilogue_call_count_alloc_");
        Isolate::RemoveGCPrologueCallback(isolate, Some(GCCallbacksTest::PrologueCallbackAlloc));
        Isolate::RemoveGCEpilogueCallback(isolate, Some(GCCallbacksTest::EpilogueCallbackAlloc));
    }
}

pub static GCCallbacksTest_GCCallbacks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCCallbacksTest_GCCallbacks_Test_test_info_() {
    *GCCallbacksTest_GCCallbacks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6787_56787);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCCallbacksTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GCCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            GetTypeId_GCCallbacksTest(),
            SuiteApiResolver::<GCCallbacksTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<GCCallbacksTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                121,
            ),
            __Cr_unique_ptr_6787_56787::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCCallbacksTest_GCCallbacks_Test>>(TestFactoryImpl::<
                    GCCallbacksTest_GCCallbacks_Test,
                >::internal_new_207cc(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCCallbacksTest_GCCallbacks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCCallbacksTest::dtor(this as *mut GCCallbacksTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTest_DisallowJSObjectModification_Test {
    pub base: GCCallbacksTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTest_DisallowJSObjectModification_Test_vtable {
    pub destroy: unsafe fn(*mut GCCallbacksTest_DisallowJSObjectModification_Test),
    pub delete: unsafe fn(*mut GCCallbacksTest_DisallowJSObjectModification_Test),
    pub SetUp: unsafe fn(*mut GCCallbacksTest_DisallowJSObjectModification_Test),
    pub TearDown: unsafe fn(*mut GCCallbacksTest_DisallowJSObjectModification_Test),
    pub TestBody: unsafe fn(*mut GCCallbacksTest_DisallowJSObjectModification_Test),
    pub Setup:
        unsafe fn(*mut GCCallbacksTest_DisallowJSObjectModification_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCCallbacksTest_DisallowJSObjectModification_Test_VTABLE: rt::Const<(
    rt::VTable<GCCallbacksTest_DisallowJSObjectModification_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCCallbacksTest_DisallowJSObjectModification_Test_vtable {
        destroy: GCCallbacksTest_DisallowJSObjectModification_Test::dtor,
        delete: |p0| unsafe {
            GCCallbacksTest_DisallowJSObjectModification_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { GCCallbacksTest::SetUp(p0 as *mut GCCallbacksTest) },
        TearDown: |p0| unsafe { GCCallbacksTest::TearDown(p0 as *mut GCCallbacksTest) },
        TestBody: GCCallbacksTest_DisallowJSObjectModification_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCCallbacksTest_DisallowJSObjectModification_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCCallbacksTest::ctor(this as *mut GCCallbacksTest);
        *(this as *mut *const rt::Table) =
            &raw const GCCallbacksTest_DisallowJSObjectModification_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // `v8_unittests` runs death tests in "threadsafe" mode, which re-spawns the
        // process and re-runs the test from `main()` for every
        // `EXPECT_DEATH_IF_SUPPORTED` check. Ensure `i::v8_flags.hard_abort = true`
        // so each expected `CHECK` failure terminates immediately without `abort()` /
        // core-dump overhead.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).hard_abort, true);
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut context = Isolate::GetCurrentContext(isolate);
        let mut existing_key = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            c"existing".as_ptr(),
        );
        let mut new_key = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            c"new_prop".as_ptr(),
        );
        let mut value = Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 42));
        let mut fast_obj = Object::New(isolate);
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::CreateDataProperty_Local_Name(
                Local::<Object>::op_arrow(&raw const fast_obj),
                context,
                Local::<Name>::new_T_373::<String_>(existing_key),
                value
            )),
            V8_Fatal,
            c"fast_obj->CreateDataProperty(context, existing_key, value).FromJust()"
        );
        rt::check!(
            JSReceiver::HasFastProperties(
                Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const fast_obj), false)
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow()
            ),
            V8_Fatal,
            c"Utils::OpenDirectHandle(*fast_obj)->HasFastProperties()"
        );
        let mut dict_obj = Object::New(isolate);
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::CreateDataProperty_Local_Name(
                Local::<Object>::op_arrow(&raw const dict_obj),
                context,
                Local::<Name>::new_T_373::<String_>(existing_key),
                value
            )),
            V8_Fatal,
            c"dict_obj->CreateDataProperty(context, existing_key, value).FromJust()"
        );
        JSObject::NormalizeProperties(
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const dict_obj), false),
                SourceLocation::CurrentIfDebug(),
            ),
            KEEP_INOBJECT_PROPERTIES,
            0,
            c"test".as_ptr(),
        );
        rt::check!(
            !JSReceiver::HasFastProperties(
                Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const dict_obj), false)
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow()
            ),
            V8_Fatal,
            c"!Utils::OpenDirectHandle(*dict_obj)->HasFastProperties()"
        );
        let mut prologue_count: usize = 0;
        let mut epilogue_count: usize = 0;
        rt::local!(on_prologue, __Cr_function_c4f7d<*mut Isolate, GCType>);
        <__Cr_function_c4f7d<*mut Isolate, GCType>>::__Cr_ctor_Lambda_void_Lambda_647_7b3ce(
            on_prologue,
            GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_204 {
                fast_obj: &raw mut fast_obj,
                context: &raw mut context,
                new_key: &raw mut new_key,
                value: &raw mut value,
                existing_key: &raw mut existing_key,
                dict_obj: &raw mut dict_obj,
                prologue_count: &raw mut prologue_count,
            },
        );
        let _on_prologue = rt::guard(on_prologue);
        rt::local!(on_epilogue, __Cr_function_c4f7d<*mut Isolate, GCType>);
        <__Cr_function_c4f7d<*mut Isolate, GCType>>::__Cr_ctor_Lambda_void_Lambda_647_a8ded(
            on_epilogue,
            GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_230 {
                fast_obj: &raw mut fast_obj,
                context: &raw mut context,
                new_key: &raw mut new_key,
                value: &raw mut value,
                epilogue_count: &raw mut epilogue_count,
            },
        );
        let _on_epilogue = rt::guard(on_epilogue);
        let callback_thunk = GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_239 { _empty: 0 };
        Isolate::AddGCPrologueCallback_void_ptr(
            isolate,
            GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_239::to_fn(&raw const callback_thunk),
            on_prologue as *mut rt::c_void,
            kGCTypeAll,
        );
        Isolate::AddGCEpilogueCallback_void_ptr(
            isolate,
            GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_239::to_fn(&raw const callback_thunk),
            on_epilogue as *mut rt::c_void,
            kGCTypeAll,
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        Isolate::RemoveGCPrologueCallback_void_ptr(
            isolate,
            GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_239::to_fn(&raw const callback_thunk),
            on_prologue as *mut rt::c_void,
        );
        Isolate::RemoveGCEpilogueCallback_void_ptr(
            isolate,
            GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_239::to_fn(&raw const callback_thunk),
            on_epilogue as *mut rt::c_void,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"prologue_count".as_ptr(),
                &1,
                &raw const prologue_count,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        251,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"epilogue_count".as_ptr(),
                &1,
                &raw const epilogue_count,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static GCCallbacksTest_DisallowJSObjectModification_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCCallbacksTest_DisallowJSObjectModification_Test_test_info_() {
    *GCCallbacksTest_DisallowJSObjectModification_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_933f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCCallbacksTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DisallowJSObjectModification".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    166,
                );
                t_2.live()
            },
            GetTypeId_GCCallbacksTest(),
            SuiteApiResolver::<GCCallbacksTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                166,
            ),
            SuiteApiResolver::<GCCallbacksTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                166,
            ),
            unique_ptr_933f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCCallbacksTest_DisallowJSObjectModification_Test>>(
                    TestFactoryImpl::<GCCallbacksTest_DisallowJSObjectModification_Test>::internal_new_292ed(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCCallbacksTest_DisallowJSObjectModification_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCCallbacksTest::dtor(this as *mut GCCallbacksTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_204 {
    pub fast_obj: *mut Local<Object>,
    pub context: *mut Local<Context>,
    pub new_key: *mut Local<String_>,
    pub value: *mut Local<Value>,
    pub existing_key: *mut Local<String_>,
    pub dict_obj: *mut Local<Object>,
    pub prologue_count: *mut usize,
}

impl GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_204 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut Isolate, p2: GCType, p3: GCCallbackFlags) {
        let mut jump: i32 = 0;
        // Adding a new property to a fast-mode JSObject.
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"fast_obj->CreateDataProperty(context, new_key, value).Check()".as_ptr(),
                        {
                            MakeDeathTestMatcher(
                                t_1.p(),
                                c"Check failed: AllowJSObjectModification::IsAllowed".as_ptr(),
                            );
                            t_1.live()
                        },
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        208,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                Object::CreateDataProperty_Local_Name(
                                    Local::<Object>::op_arrow((*this).fast_obj),
                                    *(*this).context,
                                    Local::<Name>::new_T_373::<String_>(*(*this).new_key),
                                    *(*this).value,
                                )
                                .Check();
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        208,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
        // Adding an indexed element to a fast-mode JSObject.
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_5, Matcher_string_ref);
                    !DeathTest::Create(
                        c"fast_obj->CreateDataProperty(context, 0, value).Check()".as_ptr(),
                        {
                            MakeDeathTestMatcher(
                                t_5.p(),
                                c"Check failed: AllowJSObjectModification::IsAllowed".as_ptr(),
                            );
                            t_5.live()
                        },
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        212,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_2 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_2 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                Object::CreateDataProperty(
                                    Local::<Object>::op_arrow((*this).fast_obj),
                                    *(*this).context,
                                    0,
                                    *(*this).value,
                                )
                                .Check();
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        212,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
            break;
        }
        // Reconfiguring an existing property on a fast-mode JSObject.
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_9, Matcher_string_ref);
                    !DeathTest::Create(
                        c"fast_obj->DefineOwnProperty(context, existing_key, value, v8::ReadOnly) .Check()".as_ptr(),
                        {
                            MakeDeathTestMatcher(
                                t_9.p(),
                                c"Check failed: AllowJSObjectModification::IsAllowed".as_ptr(),
                            );
                            t_9.live()
                        },
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        217,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 3;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_3 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 3;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_3 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                Object::DefineOwnProperty(
                                    Local::<Object>::op_arrow((*this).fast_obj),
                                    *(*this).context,
                                    Local::<Name>::new_T_373::<String_>(*(*this).existing_key),
                                    *(*this).value,
                                    ReadOnly,
                                )
                                .Check();
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        217,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
            break;
        }
        // Deleting a property from a fast-mode JSObject.
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_13, Matcher_string_ref);
                    !DeathTest::Create(
                        c"fast_obj->Delete(context, existing_key).Check()".as_ptr(),
                        {
                            MakeDeathTestMatcher(
                                t_13.p(),
                                c"Check failed: AllowJSObjectModification::IsAllowed".as_ptr(),
                            );
                            t_13.live()
                        },
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        220,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 4;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_4 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 4;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_4 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                Object::Delete_Local_Value(
                                    Local::<Object>::op_arrow((*this).fast_obj),
                                    *(*this).context,
                                    Local::<Value>::new_T_373::<String_>(*(*this).existing_key),
                                )
                                .Check();
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        220,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
            break;
        }
        // Adding a property to a dictionary-mode JSObject.
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_17, Matcher_string_ref);
                    !DeathTest::Create(
                        c"dict_obj->CreateDataProperty(context, new_key, value).Check()".as_ptr(),
                        {
                            MakeDeathTestMatcher(
                                t_17.p(),
                                c"Check failed: AllowJSObjectModification::IsAllowed".as_ptr(),
                            );
                            t_17.live()
                        },
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        224,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 5;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_5 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 5;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_5 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                Object::CreateDataProperty_Local_Name(
                                    Local::<Object>::op_arrow((*this).dict_obj),
                                    *(*this).context,
                                    Local::<Name>::new_T_373::<String_>(*(*this).new_key),
                                    *(*this).value,
                                )
                                .Check();
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        224,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
            break;
        }
        // Deleting a property from a dictionary-mode JSObject.
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_21, Matcher_string_ref);
                    !DeathTest::Create(
                        c"dict_obj->Delete(context, existing_key).Check()".as_ptr(),
                        {
                            MakeDeathTestMatcher(
                                t_21.p(),
                                c"Check failed: AllowJSObjectModification::IsAllowed".as_ptr(),
                            );
                            t_21.live()
                        },
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        227,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 6;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_6 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 6;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_6 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                Object::Delete_Local_Value(
                                    Local::<Object>::op_arrow((*this).dict_obj),
                                    *(*this).context,
                                    Local::<Value>::new_T_373::<String_>(*(*this).existing_key),
                                )
                                .Check();
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        227,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
            break;
        }
        *(*this).prologue_count = (*(*this).prologue_count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_230 {
    pub fast_obj: *mut Local<Object>,
    pub context: *mut Local<Context>,
    pub new_key: *mut Local<String_>,
    pub value: *mut Local<Value>,
    pub epilogue_count: *mut usize,
}

impl GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_230 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut Isolate, p2: GCType, p3: GCCallbackFlags) {
        let mut jump: i32 = 0;
        // Run a single representative check in epilogue to avoid spawning 6 more
        // "threadsafe" death-test subprocesses.
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"fast_obj->CreateDataProperty(context, new_key, value).Check()".as_ptr(),
                        {
                            MakeDeathTestMatcher(
                                t_1.p(),
                                c"Check failed: AllowJSObjectModification::IsAllowed".as_ptr(),
                            );
                            t_1.live()
                        },
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        235,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                Object::CreateDataProperty_Local_Name(
                                    Local::<Object>::op_arrow((*this).fast_obj),
                                    *(*this).context,
                                    Local::<Name>::new_T_373::<String_>(*(*this).new_key),
                                    *(*this).value,
                                )
                                .Check();
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        235,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
        *(*this).epilogue_count = (*(*this).epilogue_count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_239 {
    pub _empty: u8,
}

impl GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_239 {
    #[inline]
    pub unsafe fn __invoke(isolate: *mut Isolate, type_: GCType, flags: GCCallbackFlags, data: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), isolate, type_, flags, data);
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        isolate: *mut Isolate,
        type_: GCType,
        flags: GCCallbackFlags,
        data: *mut rt::c_void,
    ) {
        let fn_ = data as *mut __Cr_function_c4f7d<*mut Isolate, GCType>;
        <__Cr_function_c4f7d<*mut Isolate, GCType>>::__Cr_call_T_T_T_const_53249(fn_, isolate, type_, flags);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallbackScope {
    pub isolate_: *mut Isolate,
    pub prologue_: __Cr_function_c4f7d<*mut Isolate, GCType>,
    pub epilogue_: __Cr_function_c4f7d<*mut Isolate, GCType>,
}

impl rt::Destroy for CallbackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallbackScope) { CallbackScope::dtor(this) }
}

impl CallbackScope {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        prologue: *mut __Cr_function_c4f7d<*mut Isolate, GCType>,
        epilogue: *mut __Cr_function_c4f7d<*mut Isolate, GCType>,
    ) {
        (*this).isolate_ = isolate;
        (*this).prologue_ = <__Cr_function_c4f7d<*mut Isolate, GCType>>::__Cr_new_function_fn_ref_6581a(prologue);
        (*this).epilogue_ = <__Cr_function_c4f7d<*mut Isolate, GCType>>::__Cr_new_function_fn_ref_6581a(epilogue);
        Isolate::AddGCPrologueCallback_void_ptr(
            (*this).isolate_,
            Some(Self::PrologueCallback),
            this as *mut rt::c_void,
            kGCTypeAll,
        );
        Isolate::AddGCEpilogueCallback_void_ptr(
            (*this).isolate_,
            Some(Self::EpilogueCallback),
            this as *mut rt::c_void,
            kGCTypeAll,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Isolate::RemoveGCPrologueCallback_void_ptr(
            (*this).isolate_,
            Some(Self::PrologueCallback),
            this as *mut rt::c_void,
        );
        Isolate::RemoveGCEpilogueCallback_void_ptr(
            (*this).isolate_,
            Some(Self::EpilogueCallback),
            this as *mut rt::c_void,
        );
        <__Cr_function_c4f7d<*mut Isolate, GCType>>::__Cr_dtor_d60d2(&raw mut (*this).epilogue_);
        <__Cr_function_c4f7d<*mut Isolate, GCType>>::__Cr_dtor_d60d2(&raw mut (*this).prologue_);
    }

    #[inline]
    pub unsafe fn PrologueCallback(
        isolate: *mut Isolate,
        gc_type: GCType,
        flags: GCCallbackFlags,
        data: *mut rt::c_void,
    ) {
        <__Cr_function_c4f7d<*mut Isolate, GCType>>::__Cr_call_T_T_T_const_53249(
            &raw const (*(data as *mut Self)).prologue_,
            isolate,
            gc_type,
            flags,
        );
    }

    #[inline]
    pub unsafe fn EpilogueCallback(
        isolate: *mut Isolate,
        gc_type: GCType,
        flags: GCCallbackFlags,
        data: *mut rt::c_void,
    ) {
        <__Cr_function_c4f7d<*mut Isolate, GCType>>::__Cr_call_T_T_T_const_53249(
            &raw const (*(data as *mut Self)).epilogue_,
            isolate,
            gc_type,
            flags,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTest_CollectAllAvailableGarbage_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_vtable {
    pub destroy: unsafe fn(*mut GCCallbackFlagsTest_CollectAllAvailableGarbage_Test),
    pub delete: unsafe fn(*mut GCCallbackFlagsTest_CollectAllAvailableGarbage_Test),
    pub SetUp: unsafe fn(*mut GCCallbackFlagsTest_CollectAllAvailableGarbage_Test),
    pub TearDown: unsafe fn(*mut GCCallbackFlagsTest_CollectAllAvailableGarbage_Test),
    pub TestBody: unsafe fn(*mut GCCallbackFlagsTest_CollectAllAvailableGarbage_Test),
    pub Setup:
        unsafe fn(*mut GCCallbackFlagsTest_CollectAllAvailableGarbage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_VTABLE: rt::Const<(
    rt::VTable<GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_vtable {
        destroy: GCCallbackFlagsTest_CollectAllAvailableGarbage_Test::dtor,
        delete: |p0| unsafe {
            GCCallbackFlagsTest_CollectAllAvailableGarbage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCCallbackFlagsTest_CollectAllAvailableGarbage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCCallbackFlagsTest_CollectAllAvailableGarbage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _gc_scope = rt::guard(gc_scope);
        let mut prologue_count: usize = 0;
        let mut epilogue_count: usize = 0;
        rt::local!(callback_scope, CallbackScope);
        {
            rt::temp!(t_1, __Cr_function_c4f7d<*mut Isolate, GCType>);
            rt::temp!(t_2, __Cr_function_c4f7d<*mut Isolate, GCType>);
            CallbackScope::ctor(
                callback_scope,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                {
                    <__Cr_function_c4f7d<*mut Isolate, GCType>>::__Cr_ctor_Lambda_void_Lambda_647_f00ee(
                        t_1.p(),
                        GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_TestBody_Lambda_302 {
                            prologue_count: &raw mut prologue_count,
                        },
                    );
                    t_1.live()
                },
                {
                    <__Cr_function_c4f7d<*mut Isolate, GCType>>::__Cr_ctor_Lambda_void_Lambda_647_2dcd6(
                        t_2.p(),
                        GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_TestBody_Lambda_308 {
                            epilogue_count: &raw mut epilogue_count,
                        },
                    );
                    t_2.live()
                },
            );
        }
        let _callback_scope = rt::guard(callback_scope);
        Heap::CollectAllAvailableGarbage(
            crate::src::execution::isolate::Isolate::heap(WithIsolateScopeMixin::<
                WithIsolateMixin_WithCppHeap_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            )),
            garbage_collection_reason::kHeapProfiler,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_usize_u32(
                &raw mut gtest_ar,
                c"prologue_count".as_ptr(),
                c"0u".as_ptr(),
                &raw const prologue_count,
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        317,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"prologue_count".as_ptr(),
                c"epilogue_count".as_ptr(),
                &raw const prologue_count,
                &raw const epilogue_count,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_test_info_() {
    *GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3366);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCCallbackFlagsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CollectAllAvailableGarbage".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 294);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(), 294), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(), 294), unique_ptr_3366::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCCallbackFlagsTest_CollectAllAvailableGarbage_Test>>(TestFactoryImpl::<GCCallbackFlagsTest_CollectAllAvailableGarbage_Test>::internal_new_b74c5());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl GCCallbackFlagsTest_CollectAllAvailableGarbage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_TestBody_Lambda_302 {
    pub prologue_count: *mut usize,
}

impl GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_TestBody_Lambda_302 {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_i32_0(
                    (flags & kGCCallbackFlagCollectAllAvailableGarbage) as i32,
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        304,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flags & GCCallbackFlags::kGCCallbackFlagCollectAllAvailableGarbage".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_i32_0((flags & kGCCallbackFlagLastResort) as i32),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        305,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flags & GCCallbackFlags::kGCCallbackFlagLastResort".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        *(*this).prologue_count = (*(*this).prologue_count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_TestBody_Lambda_308 {
    pub epilogue_count: *mut usize,
}

impl GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_TestBody_Lambda_308 {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_i32_0(
                    (flags & kGCCallbackFlagCollectAllAvailableGarbage) as i32,
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        310,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flags & GCCallbackFlags::kGCCallbackFlagCollectAllAvailableGarbage".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_i32_0((flags & kGCCallbackFlagLastResort) as i32),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        311,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flags & GCCallbackFlags::kGCCallbackFlagLastResort".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        *(*this).epilogue_count = (*(*this).epilogue_count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_vtable {
    pub destroy: unsafe fn(*mut GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test),
    pub delete: unsafe fn(*mut GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test),
    pub SetUp: unsafe fn(*mut GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test),
    pub TearDown: unsafe fn(*mut GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test),
    pub TestBody: unsafe fn(*mut GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test),
    pub Setup: unsafe fn(
        *mut GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_VTABLE: rt::Const<(
    rt::VTable<GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_vtable {
        destroy: GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test::dtor,
        delete: |p0| unsafe {
            GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _gc_scope = rt::guard(gc_scope);
        let mut prologue_count: usize = 0;
        let mut epilogue_count: usize = 0;
        rt::local!(callback_scope, CallbackScope);
        {
            rt::temp!(t_1, __Cr_function_c4f7d<*mut Isolate, GCType>);
            rt::temp!(t_2, __Cr_function_c4f7d<*mut Isolate, GCType>);
            CallbackScope::ctor(
                callback_scope,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                {
                    <__Cr_function_c4f7d<*mut Isolate, GCType>>::__Cr_ctor_Lambda_void_Lambda_647_3784a(
                        t_1.p(),
                        GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_TestBody_Lambda_329 {
                            prologue_count: &raw mut prologue_count,
                        },
                    );
                    t_1.live()
                },
                {
                    <__Cr_function_c4f7d<*mut Isolate, GCType>>::__Cr_ctor_Lambda_void_Lambda_647_f7f5a(
                        t_2.p(),
                        GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_TestBody_Lambda_335 {
                            epilogue_count: &raw mut epilogue_count,
                        },
                    );
                    t_2.live()
                },
            );
        }
        let _callback_scope = rt::guard(callback_scope);
        Heap::CollectAllAvailableGarbage(
            crate::src::execution::isolate::Isolate::heap(WithIsolateScopeMixin::<
                WithIsolateMixin_WithCppHeap_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            )),
            garbage_collection_reason::kLastResort,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_usize_u32(
                &raw mut gtest_ar,
                c"prologue_count".as_ptr(),
                c"0u".as_ptr(),
                &raw const prologue_count,
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"prologue_count".as_ptr(),
                c"epilogue_count".as_ptr(),
                &raw const prologue_count,
                &raw const epilogue_count,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        345,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_test_info_() {
    *GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4e27);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCCallbackFlagsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CollectAllAvailableGarbageAndLastResort".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 321);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(), 321), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(), 321), unique_ptr_4e27::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test>>(TestFactoryImpl::<GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test>::internal_new_6b0ba());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_TestBody_Lambda_329 {
    pub prologue_count: *mut usize,
}

impl GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_TestBody_Lambda_329 {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_i32_0(
                    (flags & kGCCallbackFlagCollectAllAvailableGarbage) as i32,
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        331,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flags & GCCallbackFlags::kGCCallbackFlagCollectAllAvailableGarbage".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_i32_0((flags & kGCCallbackFlagLastResort) as i32),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        332,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flags & GCCallbackFlags::kGCCallbackFlagLastResort".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        *(*this).prologue_count = (*(*this).prologue_count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_TestBody_Lambda_335 {
    pub epilogue_count: *mut usize,
}

impl GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_TestBody_Lambda_335 {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_i32_0(
                    (flags & kGCCallbackFlagCollectAllAvailableGarbage) as i32,
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        337,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flags & GCCallbackFlags::kGCCallbackFlagCollectAllAvailableGarbage".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_i32_0((flags & kGCCallbackFlagLastResort) as i32),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        338,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flags & GCCallbackFlags::kGCCallbackFlagLastResort".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        *(*this).epilogue_count = (*(*this).epilogue_count).wrapping_add(1);
    }
}
