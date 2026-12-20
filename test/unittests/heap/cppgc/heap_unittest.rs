// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-unittest.cc

use crate::include::cppgc::allocation::AdditionalBytes;
use crate::include::cppgc::heap::Heap_HeapOptions;
use crate::include::cppgc::heap_consistency::{DisallowGarbageCollectionScope, NoGarbageCollectionScope};
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::heap_state::HeapState;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::prefinalizer::PrefinalizerRegistration;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::shared_ptr_Platform;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::macros::{RoundUp_usize, Use};
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_Heap_f7447;
use crate::src::heap::cppgc_internal::globals::{kAllocationGranularity, kLargeObjectSizeThreshold};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_2ca3, MakeGarbageCollected_4399, MakeGarbageCollected_5c94, MakeGarbageCollected_6a15,
    MakeGarbageCollected_7c8e, MakeGarbageCollected_974b, MakeGarbageCollected_9816,
    MakeGarbageCollected_ExpectAtomicPause_Heap_ref, MakeGarbageCollected_Foo,
    MakeGarbageCollected_Foo_AdditionalBytes, MakeGarbageCollected_GCedWithFinalizer,
    MakeGarbageCollected_LargeObjectGCDuringCtor_Heap_ptr, MakeGarbageCollected_ad80, MakeGarbageCollected_f602,
    cppgc_MakeGarbageCollected_GCed_128_AllocationHandle_ref_336_4ba50,
    cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_85add,
    cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_e3f6e,
    cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_b4551,
    cppgc_MakeGarbageCollected_GCed_64_AllocationHandle_ref_336_e9079,
};
use crate::test_::unittests::copies::include::cppgc::cross_thread_persistent::{
    BasicCrossThreadPersistent_3b10, BasicCrossThreadPersistent_cf97,
};
use crate::test_::unittests::copies::include::cppgc::member::BasicMember_2195;
use crate::test_::unittests::copies::include::cppgc::persistent::{
    BasicPersistent_35e6, BasicPersistent_3db1, BasicPersistent_446d, BasicPersistent_Foo_StrongPersistentPolicy,
    BasicPersistent_a45b, BasicPersistent_f589,
};
use crate::test_::unittests::copies::lib::__algorithm::transform::transform_const_usize_ptr_usize_ptr_Lambda;
use crate::test_::unittests::copies::lib::__iterator::access::{begin_usize_5, cbegin_usize_array, cend_usize_array};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_062f_712_5062f, __Cr_make_unique_7964_712_e7964, __Cr_make_unique_efab_712_defab,
    __Cr_unique_ptr_03e1_003e1, __Cr_unique_ptr_470f_e470f, __Cr_unique_ptr_789d_c789d, __Cr_unique_ptr_ad4d_bad4d,
    __Cr_unique_ptr_d5a9_dd5a9, make_unique_20f9, make_unique_2343, make_unique_2c8c, make_unique_3ec9,
    make_unique_42e1, make_unique_4583, make_unique_4e32, make_unique_6364, make_unique_760f, make_unique_925d,
    make_unique_c011, make_unique_ce7f, make_unique_d8b1, make_unique_e94f, make_unique_ec19, make_unique_ed6f,
    make_unique_f047, unique_ptr_03e3, unique_ptr_1d68, unique_ptr_73b4, unique_ptr_7983, unique_ptr_79a2,
    unique_ptr_7f82, unique_ptr_9975, unique_ptr_9a3a, unique_ptr_DeathTest, unique_ptr_a104, unique_ptr_bb12,
    unique_ptr_bb3c, unique_ptr_bc54, unique_ptr_bf5c, unique_ptr_d7da, unique_ptr_dbda,
};
use crate::test_::unittests::copies::lib::__numeric::accumulate::accumulate_const_usize_ptr_u32_Lambda;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_05018, __Cr_source_location___impl_value_5fea0,
    __Cr_source_location___impl_value_7ce97, __Cr_source_location___impl_value_95a90,
    __Cr_source_location___impl_value_b4167, __Cr_source_location___impl_value_bb0dc,
    __Cr_source_location___impl_value_cd6ca, __Cr_source_location___impl_value_e8f68,
    __Cr_source_location___impl_value_f9ec8,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperLE_usize_usize, CmpHelperLT_usize_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_GCHeapDeathTest, GetTypeId_GCHeapTest, SuiteApiResolver_GCHeapDeathTest, SuiteApiResolver_GCHeapTest,
};
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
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
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    AlwaysTrue, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest),
    pub delete: unsafe fn(*mut GCHeapTest),
    pub SetUp: unsafe fn(*mut GCHeapTest),
    pub TearDown: unsafe fn(*mut GCHeapTest),
    pub TestBody: unsafe fn(*mut GCHeapTest),
    pub Setup: unsafe fn(*mut GCHeapTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_VTABLE: rt::Const<(rt::VTable<GCHeapTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapTest_vtable {
        destroy: GCHeapTest::dtor,
        delete: |p0| unsafe {
            GCHeapTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const GCHeapTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn PreciseGC(this: *mut Self) {
        Heap::CollectGarbage(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap)),
            GCConfig::PreciseAtomicConfig(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapDeathTest {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapDeathTest_vtable {
    pub destroy: unsafe fn(*mut GCHeapDeathTest),
    pub delete: unsafe fn(*mut GCHeapDeathTest),
    pub SetUp: unsafe fn(*mut GCHeapDeathTest),
    pub TearDown: unsafe fn(*mut GCHeapDeathTest),
    pub TestBody: unsafe fn(*mut GCHeapDeathTest),
    pub Setup: unsafe fn(*mut GCHeapDeathTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapDeathTest_VTABLE: rt::Const<(rt::VTable<GCHeapDeathTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapDeathTest_vtable {
        destroy: GCHeapDeathTest::dtor,
        delete: |p0| unsafe {
            GCHeapDeathTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapDeathTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) = &raw const GCHeapDeathTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Foo {
    pub _empty: u8,
}

impl Foo {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        *Foo_destructor_callcount.p() = 0;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *Foo_destructor_callcount.p() = (*Foo_destructor_callcount.p()).wrapping_add(1);
    }
}

pub static Foo_destructor_callcount: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed_128 {
    pub buf: [i8; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed_131072 {
    pub buf: [i8; 131072],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed_1 {
    pub buf: [i8; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed_32 {
    pub buf: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed_64 {
    pub buf: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_PreciseGCReclaimsObjectOnStack_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_PreciseGCReclaimsObjectOnStack_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_PreciseGCReclaimsObjectOnStack_Test),
    pub delete: unsafe fn(*mut GCHeapTest_PreciseGCReclaimsObjectOnStack_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_PreciseGCReclaimsObjectOnStack_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_PreciseGCReclaimsObjectOnStack_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_PreciseGCReclaimsObjectOnStack_Test),
    pub Setup:
        unsafe fn(*mut GCHeapTest_PreciseGCReclaimsObjectOnStack_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_PreciseGCReclaimsObjectOnStack_Test_VTABLE: rt::Const<(
    rt::VTable<GCHeapTest_PreciseGCReclaimsObjectOnStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapTest_PreciseGCReclaimsObjectOnStack_Test_vtable {
        destroy: GCHeapTest_PreciseGCReclaimsObjectOnStack_Test::dtor,
        delete: |p0| unsafe {
            GCHeapTest_PreciseGCReclaimsObjectOnStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCHeapTest_PreciseGCReclaimsObjectOnStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapTest_PreciseGCReclaimsObjectOnStack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapTest_PreciseGCReclaimsObjectOnStack_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut do_not_access: *mut Foo = std::ptr::null_mut::<Foo>();
        rt::store_volatile(
            &raw mut do_not_access,
            MakeGarbageCollected_Foo(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
        );
        {
            let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_Foo_ptr_ref(&raw mut do_not_access)];
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &0,
                Foo_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        GCHeapTest::PreciseGC(this as *mut GCHeapTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &1,
                Foo_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        GCHeapTest::PreciseGC(this as *mut GCHeapTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &1,
                Foo_destructor_callcount.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static GCHeapTest_PreciseGCReclaimsObjectOnStack_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_PreciseGCReclaimsObjectOnStack_Test_test_info_() {
    *GCHeapTest_PreciseGCReclaimsObjectOnStack_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bb3c);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PreciseGCReclaimsObjectOnStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    61,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                61,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                61,
            ),
            unique_ptr_bb3c::release({
                *t_4.p() = make_unique_ec19();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_PreciseGCReclaimsObjectOnStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

pub unsafe fn ConservativeGCReturningObject(
    heap: *mut crate::include::cppgc::heap::Heap,
    object: *const rt::c_void,
) -> *const rt::c_void {
    Heap::CollectGarbage(Heap::internal_From_Heap_ptr_ec67b(heap), GCConfig::ConservativeAtomicConfig());
    object
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_ConservativeGCRetainsObjectOnStack_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_ConservativeGCRetainsObjectOnStack_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_ConservativeGCRetainsObjectOnStack_Test),
    pub delete: unsafe fn(*mut GCHeapTest_ConservativeGCRetainsObjectOnStack_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_ConservativeGCRetainsObjectOnStack_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_ConservativeGCRetainsObjectOnStack_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_ConservativeGCRetainsObjectOnStack_Test),
    pub Setup:
        unsafe fn(*mut GCHeapTest_ConservativeGCRetainsObjectOnStack_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_ConservativeGCRetainsObjectOnStack_Test_VTABLE: rt::Const<(
    rt::VTable<GCHeapTest_ConservativeGCRetainsObjectOnStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapTest_ConservativeGCRetainsObjectOnStack_Test_vtable {
        destroy: GCHeapTest_ConservativeGCRetainsObjectOnStack_Test::dtor,
        delete: |p0| unsafe {
            GCHeapTest_ConservativeGCRetainsObjectOnStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCHeapTest_ConservativeGCRetainsObjectOnStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapTest_ConservativeGCRetainsObjectOnStack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapTest_ConservativeGCRetainsObjectOnStack_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut object: *mut Foo = std::ptr::null_mut::<Foo>();
        rt::store_volatile(
            &raw mut object,
            MakeGarbageCollected_Foo(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &0,
                Foo_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Foo_ptr_const_void_ptr(
                &raw mut gtest_ar,
                c"object".as_ptr(),
                c"ConservativeGCReturningObject(GetHeap(), object)".as_ptr(),
                &raw const object,
                &ConservativeGCReturningObject(
                    TestWithHeap::GetHeap(&raw const (*this).base.base),
                    rt::load_volatile::<*mut Foo>(&raw mut object) as *const rt::c_void,
                ),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &0,
                Foo_destructor_callcount.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        GCHeapTest::PreciseGC(this as *mut GCHeapTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &1,
                Foo_destructor_callcount.p(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        GCHeapTest::PreciseGC(this as *mut GCHeapTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &1,
                Foo_destructor_callcount.p(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static GCHeapTest_ConservativeGCRetainsObjectOnStack_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_ConservativeGCRetainsObjectOnStack_Test_test_info_() {
    *GCHeapTest_ConservativeGCRetainsObjectOnStack_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_73b4);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConservativeGCRetainsObjectOnStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    83,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                83,
            ),
            unique_ptr_73b4::release({
                *t_4.p() = make_unique_3ec9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_ConservativeGCRetainsObjectOnStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithFinalizer {
    pub _empty: u8,
}

impl GCedWithFinalizer {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        *GCedWithFinalizer_destructor_counter.p() = 0;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *GCedWithFinalizer_destructor_counter.p() = (*GCedWithFinalizer_destructor_counter.p()).wrapping_add(1);
    }
}

// static
pub static GCedWithFinalizer_destructor_counter: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectGCDuringCtor {
    pub data: [i8; 65537],
    pub child_: BasicMember_2195,
}

impl LargeObjectGCDuringCtor {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut crate::include::cppgc::heap::Heap) {
        BasicMember_2195::ctor(
            &raw mut (*this).child_,
            MakeGarbageCollected_GCedWithFinalizer(crate::include::cppgc::heap::Heap::GetAllocationHandle(heap)),
        );
        Heap::CollectGarbage(Heap::internal_From_Heap_ptr_ec67b(heap), GCConfig::ConservativeAtomicConfig());
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_GCedWithFinalizer(visitor, &raw const (*this).child_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test),
    pub delete: unsafe fn(*mut GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test),
    pub Setup: unsafe fn(
        *mut GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test_VTABLE: rt::Const<(
    rt::VTable<GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test_vtable {
        destroy: GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test::dtor,
        delete: |p0| unsafe {
            GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        *GCedWithFinalizer_destructor_counter.p() = 0;
        MakeGarbageCollected_LargeObjectGCDuringCtor_Heap_ptr(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &mut TestWithHeap::GetHeap(&raw const (*this).base.base),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithFinalizer::destructor_counter".as_ptr(),
                &0,
                GCedWithFinalizer_destructor_counter.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test_test_info_() {
    *GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a104);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConservativeGCFromLargeObjectCtorFindsObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                127,
            ),
            unique_ptr_a104::release({
                *t_4.p() = make_unique_925d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_ConservativeGCFromLargeObjectCtorFindsObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_ObjectPayloadSize_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_ObjectPayloadSize_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_ObjectPayloadSize_Test),
    pub delete: unsafe fn(*mut GCHeapTest_ObjectPayloadSize_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_ObjectPayloadSize_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_ObjectPayloadSize_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_ObjectPayloadSize_Test),
    pub Setup: unsafe fn(*mut GCHeapTest_ObjectPayloadSize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_ObjectPayloadSize_Test_VTABLE: rt::Const<
    (rt::VTable<GCHeapTest_ObjectPayloadSize_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapTest_ObjectPayloadSize_Test_vtable {
        destroy: GCHeapTest_ObjectPayloadSize_Test::dtor,
        delete: |p0| unsafe {
            GCHeapTest_ObjectPayloadSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCHeapTest_ObjectPayloadSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapTest_ObjectPayloadSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapTest_ObjectPayloadSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Heap::From(GetHeap())->ObjectPayloadSize()".as_ptr(),
                &0,
                &HeapBase::ObjectPayloadSize(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *const HeapBase),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut no_gc = rt::room!(NoGarbageCollectionScope);
            NoGarbageCollectionScope::ctor(
                &raw mut no_gc,
                &raw mut (*Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)))
                    .base_HeapBase
                    .base_HeapHandle,
            );
            let _no_gc = rt::guard(&raw mut no_gc);
            for _ in 0..GCHeapTest_ObjectPayloadSize_Test_TestBody_kNumberOfObjectsPerArena {
                cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_e3f6e(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                ));
                cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_b4551(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                ));
                cppgc_MakeGarbageCollected_GCed_64_AllocationHandle_ref_336_e9079(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                ));
                cppgc_MakeGarbageCollected_GCed_128_AllocationHandle_ref_336_4ba50(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                ));
                cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_85add(
                    TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                );
            }
            rt::large!(aligned_object_sizes, [usize; 5]);
            transform_const_usize_ptr_usize_ptr_Lambda(
                cbegin_usize_array(GCHeapTest_ObjectPayloadSize_Test_TestBody_kObjectSizes.p()),
                cend_usize_array(GCHeapTest_ObjectPayloadSize_Test_TestBody_kObjectSizes.p()),
                begin_usize_5(aligned_object_sizes),
                GCHeapTest_ObjectPayloadSize_Test_TestBody_Lambda_154 { _empty: 0 },
            );
            let expected_size = accumulate_const_usize_ptr_u32_Lambda(
                cbegin_usize_array(aligned_object_sizes),
                cend_usize_array(aligned_object_sizes),
                0,
                GCHeapTest_ObjectPayloadSize_Test_TestBody_Lambda_159 { _empty: 0 },
            ) as usize;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_usize_usize(
                    &raw mut gtest_ar,
                    c"expected_size".as_ptr(),
                    c"Heap::From(GetHeap())->ObjectPayloadSize()".as_ptr(),
                    &raw const expected_size,
                    &HeapBase::ObjectPayloadSize(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                        &raw const (*this).base.base,
                    )) as *const HeapBase),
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
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            164,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        GCHeapTest::PreciseGC(this as *mut GCHeapTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Heap::From(GetHeap())->ObjectPayloadSize()".as_ptr(),
                &0,
                &HeapBase::ObjectPayloadSize(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *const HeapBase),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static GCHeapTest_ObjectPayloadSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_ObjectPayloadSize_Test_test_info_() {
    *GCHeapTest_ObjectPayloadSize_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bb12);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectPayloadSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    134,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                134,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                134,
            ),
            unique_ptr_bb12::release({
                *t_4.p() = make_unique_d8b1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_ObjectPayloadSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

pub const GCHeapTest_ObjectPayloadSize_Test_TestBody_kNumberOfObjectsPerArena: usize = 16;

pub static GCHeapTest_ObjectPayloadSize_Test_TestBody_kObjectSizes: rt::Const<[usize; 5]> =
    rt::Const::new([1, 32, 64, 128, 2 * kLargeObjectSizeThreshold]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_ObjectPayloadSize_Test_TestBody_Lambda_154 {
    pub _empty: u8,
}

impl GCHeapTest_ObjectPayloadSize_Test_TestBody_Lambda_154 {
    #[inline]
    pub unsafe fn call(this: *const Self, size: usize) -> usize { RoundUp_usize(size, kAllocationGranularity as isize) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_ObjectPayloadSize_Test_TestBody_Lambda_159 {
    pub _empty: u8,
}

impl GCHeapTest_ObjectPayloadSize_Test_TestBody_Lambda_159 {
    #[inline]
    pub unsafe fn call(this: *const Self, acc: usize, size: usize) -> usize {
        acc.wrapping_add(GCHeapTest_ObjectPayloadSize_Test_TestBody_kNumberOfObjectsPerArena.wrapping_mul(size))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_AllocateWithAdditionalBytes_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_AllocateWithAdditionalBytes_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_AllocateWithAdditionalBytes_Test),
    pub delete: unsafe fn(*mut GCHeapTest_AllocateWithAdditionalBytes_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_AllocateWithAdditionalBytes_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_AllocateWithAdditionalBytes_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_AllocateWithAdditionalBytes_Test),
    pub Setup: unsafe fn(*mut GCHeapTest_AllocateWithAdditionalBytes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_AllocateWithAdditionalBytes_Test_VTABLE: rt::Const<(
    rt::VTable<GCHeapTest_AllocateWithAdditionalBytes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapTest_AllocateWithAdditionalBytes_Test_vtable {
        destroy: GCHeapTest_AllocateWithAdditionalBytes_Test::dtor,
        delete: |p0| unsafe {
            GCHeapTest_AllocateWithAdditionalBytes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCHeapTest_AllocateWithAdditionalBytes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapTest_AllocateWithAdditionalBytes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapTest_AllocateWithAdditionalBytes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = MakeGarbageCollected_Foo(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"kBaseSize".as_ptr(),
                c"HeapObjectHeader::FromObject(object).AllocatedSize()".as_ptr(),
                GCHeapTest_AllocateWithAdditionalBytes_Test_TestBody_kBaseSize_.p(),
                &HeapObjectHeader::AllocatedSize_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    object as *mut rt::c_void,
                )),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let object = MakeGarbageCollected_Foo_AdditionalBytes(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            AdditionalBytes::new(GCHeapTest_AllocateWithAdditionalBytes_Test_TestBody_kAdditionalBytes as u32),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"kBaseSize + kAdditionalBytes".as_ptr(),
                c"HeapObjectHeader::FromObject(object).AllocatedSize()".as_ptr(),
                &(GCHeapTest_AllocateWithAdditionalBytes_Test_TestBody_kBaseSize
                    + GCHeapTest_AllocateWithAdditionalBytes_Test_TestBody_kAdditionalBytes),
                &HeapObjectHeader::AllocatedSize_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    object as *mut rt::c_void,
                )),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let object = MakeGarbageCollected_Foo_AdditionalBytes(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            AdditionalBytes::new(
                (GCHeapTest_AllocateWithAdditionalBytes_Test_TestBody_kAdditionalBytes
                    * GCHeapTest_AllocateWithAdditionalBytes_Test_TestBody_kAdditionalBytes) as u32,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"kBaseSize + kAdditionalBytes * kAdditionalBytes".as_ptr(),
                c"HeapObjectHeader::FromObject(object).AllocatedSize()".as_ptr(),
                &(GCHeapTest_AllocateWithAdditionalBytes_Test_TestBody_kBaseSize
                    + GCHeapTest_AllocateWithAdditionalBytes_Test_TestBody_kAdditionalBytes
                        * GCHeapTest_AllocateWithAdditionalBytes_Test_TestBody_kAdditionalBytes),
                &HeapObjectHeader::AllocatedSize_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    object as *mut rt::c_void,
                )),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static GCHeapTest_AllocateWithAdditionalBytes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_AllocateWithAdditionalBytes_Test_test_info_() {
    *GCHeapTest_AllocateWithAdditionalBytes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d7da);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateWithAdditionalBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    171,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                171,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                171,
            ),
            unique_ptr_d7da::release({
                *t_4.p() = make_unique_c011();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_AllocateWithAdditionalBytes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

pub const GCHeapTest_AllocateWithAdditionalBytes_Test_TestBody_kBaseSize: usize =
    size_of::<HeapObjectHeader>() + size_of::<Foo>();

pub static GCHeapTest_AllocateWithAdditionalBytes_Test_TestBody_kBaseSize_: rt::Const<usize> =
    rt::Const::new(GCHeapTest_AllocateWithAdditionalBytes_Test_TestBody_kBaseSize);

pub const GCHeapTest_AllocateWithAdditionalBytes_Test_TestBody_kAdditionalBytes: usize = 10 * kAllocationGranularity;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test),
    pub delete: unsafe fn(*mut GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test),
    pub Setup:
        unsafe fn(*mut GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test_VTABLE: rt::Const<(
    rt::VTable<GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test_vtable {
        destroy: GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test::dtor,
        delete: |p0| unsafe {
            GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = MakeGarbageCollected_Foo(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        let object_with_bytes = MakeGarbageCollected_Foo_AdditionalBytes(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            AdditionalBytes::new(GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test_TestBody_kAdditionalBytes as u32),
        );
        let object_with_more_bytes = MakeGarbageCollected_Foo_AdditionalBytes(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            AdditionalBytes::new(
                (GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test_TestBody_kAdditionalBytes
                    * GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test_TestBody_kAdditionalBytes)
                    as u32,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_usize_usize(
                &raw mut gtest_ar,
                c"HeapObjectHeader::FromObject(object).AllocatedSize()".as_ptr(),
                c"HeapObjectHeader::FromObject(object_with_bytes).AllocatedSize()".as_ptr(),
                &HeapObjectHeader::AllocatedSize_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    object as *mut rt::c_void,
                )),
                &HeapObjectHeader::AllocatedSize_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    object_with_bytes as *mut rt::c_void,
                )),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_usize_usize(
                &raw mut gtest_ar,
                c"HeapObjectHeader::FromObject(object_with_bytes).AllocatedSize()".as_ptr(),
                c"HeapObjectHeader::FromObject(object_with_more_bytes).AllocatedSize()".as_ptr(),
                &HeapObjectHeader::AllocatedSize_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    object_with_bytes as *mut rt::c_void,
                )),
                &HeapObjectHeader::AllocatedSize_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    object_with_more_bytes as *mut rt::c_void,
                )),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test_test_info_() {
    *GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7983);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocatedSizeDependOnAdditionalBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    193,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                193,
            ),
            unique_ptr_7983::release({
                *t_4.p() = make_unique_20f9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

pub const GCHeapTest_AllocatedSizeDependOnAdditionalBytes_Test_TestBody_kAdditionalBytes: usize =
    10 * kAllocationGranularity;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_Epoch_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_Epoch_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_Epoch_Test),
    pub delete: unsafe fn(*mut GCHeapTest_Epoch_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_Epoch_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_Epoch_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_Epoch_Test),
    pub Setup: unsafe fn(*mut GCHeapTest_Epoch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_Epoch_Test_VTABLE: rt::Const<(rt::VTable<GCHeapTest_Epoch_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCHeapTest_Epoch_Test_vtable {
            destroy: GCHeapTest_Epoch_Test::dtor,
            delete: |p0| unsafe {
                GCHeapTest_Epoch_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: GCHeapTest_Epoch_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GCHeapTest_Epoch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) = &raw const GCHeapTest_Epoch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let epoch_before =
            Heap::epoch(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)));
        GCHeapTest::PreciseGC(this as *mut GCHeapTest);
        let epoch_after_gc =
            Heap::epoch(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"epoch_after_gc".as_ptr(),
                c"epoch_before + 1".as_ptr(),
                &raw const epoch_after_gc,
                &epoch_before.wrapping_add(1),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GCHeapTest_Epoch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_Epoch_Test_test_info_() {
    *GCHeapTest_Epoch_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9a3a);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Epoch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    208,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                208,
            ),
            unique_ptr_9a3a::release({
                *t_4.p() = make_unique_760f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_Epoch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_NoGarbageCollectionScope_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_NoGarbageCollectionScope_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_NoGarbageCollectionScope_Test),
    pub delete: unsafe fn(*mut GCHeapTest_NoGarbageCollectionScope_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_NoGarbageCollectionScope_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_NoGarbageCollectionScope_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_NoGarbageCollectionScope_Test),
    pub Setup: unsafe fn(*mut GCHeapTest_NoGarbageCollectionScope_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_NoGarbageCollectionScope_Test_VTABLE: rt::Const<(
    rt::VTable<GCHeapTest_NoGarbageCollectionScope_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapTest_NoGarbageCollectionScope_Test_vtable {
        destroy: GCHeapTest_NoGarbageCollectionScope_Test::dtor,
        delete: |p0| unsafe {
            GCHeapTest_NoGarbageCollectionScope_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCHeapTest_NoGarbageCollectionScope_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapTest_NoGarbageCollectionScope_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapTest_NoGarbageCollectionScope_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let epoch_before =
            Heap::epoch(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)));
        {
            let mut scope = rt::room!(NoGarbageCollectionScope);
            NoGarbageCollectionScope::ctor(
                &raw mut scope,
                crate::include::cppgc::heap::Heap::GetHeapHandle(TestWithHeap::GetHeap(&raw const (*this).base.base)),
            );
            let _scope = rt::guard(&raw mut scope);
            GCHeapTest::PreciseGC(this as *mut GCHeapTest);
        }
        let epoch_after_gc =
            Heap::epoch(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"epoch_after_gc".as_ptr(),
                c"epoch_before".as_ptr(),
                &raw const epoch_after_gc,
                &raw const epoch_before,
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GCHeapTest_NoGarbageCollectionScope_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_NoGarbageCollectionScope_Test_test_info_() {
    *GCHeapTest_NoGarbageCollectionScope_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bc54);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoGarbageCollectionScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    215,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                215,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                215,
            ),
            unique_ptr_bc54::release({
                *t_4.p() = __Cr_make_unique_062f_712_5062f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_NoGarbageCollectionScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_IsGarbageCollectionAllowed_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_IsGarbageCollectionAllowed_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_IsGarbageCollectionAllowed_Test),
    pub delete: unsafe fn(*mut GCHeapTest_IsGarbageCollectionAllowed_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_IsGarbageCollectionAllowed_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_IsGarbageCollectionAllowed_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_IsGarbageCollectionAllowed_Test),
    pub Setup: unsafe fn(*mut GCHeapTest_IsGarbageCollectionAllowed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_IsGarbageCollectionAllowed_Test_VTABLE: rt::Const<(
    rt::VTable<GCHeapTest_IsGarbageCollectionAllowed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapTest_IsGarbageCollectionAllowed_Test_vtable {
        destroy: GCHeapTest_IsGarbageCollectionAllowed_Test::dtor,
        delete: |p0| unsafe {
            GCHeapTest_IsGarbageCollectionAllowed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCHeapTest_IsGarbageCollectionAllowed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapTest_IsGarbageCollectionAllowed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapTest_IsGarbageCollectionAllowed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    DisallowGarbageCollectionScope::IsGarbageCollectionAllowed(
                        crate::include::cppgc::heap::Heap::GetHeapHandle(TestWithHeap::GetHeap(
                            &raw const (*this).base.base,
                        )),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        228,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"subtle::DisallowGarbageCollectionScope::IsGarbageCollectionAllowed( GetHeap()->GetHeapHandle())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut disallow_gc = rt::room!(DisallowGarbageCollectionScope);
            DisallowGarbageCollectionScope::ctor(
                &raw mut disallow_gc,
                &raw mut (*Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)))
                    .base_HeapBase
                    .base_HeapHandle,
            );
            let _disallow_gc = rt::guard(&raw mut disallow_gc);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        DisallowGarbageCollectionScope::IsGarbageCollectionAllowed(
                            crate::include::cppgc::heap::Heap::GetHeapHandle(TestWithHeap::GetHeap(
                                &raw const (*this).base.base,
                            )),
                        ),
                    ),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, string);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                                __size_: 48,
                            },
                            233,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(t_8.p(), &raw const gtest_are_.assertion_result, c"subtle::DisallowGarbageCollectionScope::IsGarbageCollectionAllowed( GetHeap()->GetHeapHandle())".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
        }
    }
}

pub static GCHeapTest_IsGarbageCollectionAllowed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_IsGarbageCollectionAllowed_Test_test_info_() {
    *GCHeapTest_IsGarbageCollectionAllowed_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_470f_e470f);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsGarbageCollectionAllowed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                225,
            ),
            __Cr_unique_ptr_470f_e470f::release({
                *t_4.p() = make_unique_4583();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_IsGarbageCollectionAllowed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_IsMarking_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_IsMarking_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_IsMarking_Test),
    pub delete: unsafe fn(*mut GCHeapTest_IsMarking_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_IsMarking_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_IsMarking_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_IsMarking_Test),
    pub Setup: unsafe fn(*mut GCHeapTest_IsMarking_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_IsMarking_Test_VTABLE: rt::Const<(rt::VTable<GCHeapTest_IsMarking_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCHeapTest_IsMarking_Test_vtable {
            destroy: GCHeapTest_IsMarking_Test::dtor,
            delete: |p0| unsafe {
                GCHeapTest_IsMarking_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: GCHeapTest_IsMarking_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GCHeapTest_IsMarking_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) = &raw const GCHeapTest_IsMarking_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let config = GCConfig::PreciseIncrementalMarkingConcurrentSweepingConfig();
        let heap = Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsMarking(
                    &raw const (*heap).base_HeapBase.base_HeapHandle,
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        241,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsMarking(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Heap::StartIncrementalGarbageCollection(heap, config);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsMarking(
                    &raw const (*heap).base_HeapBase.base_HeapHandle,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        243,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsMarking(*heap)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        Heap::FinalizeIncrementalGarbageCollectionIfRunning(heap, config);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsMarking(
                    &raw const (*heap).base_HeapBase.base_HeapHandle,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        245,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsMarking(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        Sweeper::FinishIfRunning(HeapBase::sweeper(Heap::AsBase(heap)));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsMarking(
                    &raw const (*heap).base_HeapBase.base_HeapHandle,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        247,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsMarking(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static GCHeapTest_IsMarking_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_IsMarking_Test_test_info_() {
    *GCHeapTest_IsMarking_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ad4d_bad4d);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsMarking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    237,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                237,
            ),
            __Cr_unique_ptr_ad4d_bad4d::release({
                *t_4.p() = make_unique_ce7f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_IsMarking_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_IsSweeping_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_IsSweeping_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_IsSweeping_Test),
    pub delete: unsafe fn(*mut GCHeapTest_IsSweeping_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_IsSweeping_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_IsSweeping_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_IsSweeping_Test),
    pub Setup: unsafe fn(*mut GCHeapTest_IsSweeping_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_IsSweeping_Test_VTABLE: rt::Const<(rt::VTable<GCHeapTest_IsSweeping_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCHeapTest_IsSweeping_Test_vtable {
            destroy: GCHeapTest_IsSweeping_Test::dtor,
            delete: |p0| unsafe {
                GCHeapTest_IsSweeping_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: GCHeapTest_IsSweeping_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GCHeapTest_IsSweeping_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) = &raw const GCHeapTest_IsSweeping_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let config = GCConfig::PreciseIncrementalMarkingConcurrentSweepingConfig();
        let heap = Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsSweeping(
                    &raw const (*heap).base_HeapBase.base_HeapHandle,
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        254,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweeping(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Heap::StartIncrementalGarbageCollection(heap, config);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsSweeping(
                    &raw const (*heap).base_HeapBase.base_HeapHandle,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        256,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweeping(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        Heap::FinalizeIncrementalGarbageCollectionIfRunning(heap, config);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsSweeping(
                    &raw const (*heap).base_HeapBase.base_HeapHandle,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        258,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweeping(*heap)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        Sweeper::FinishIfRunning(HeapBase::sweeper(Heap::AsBase(heap)));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsSweeping(
                    &raw const (*heap).base_HeapBase.base_HeapHandle,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        260,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweeping(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static GCHeapTest_IsSweeping_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_IsSweeping_Test_test_info_() {
    *GCHeapTest_IsSweeping_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d68);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsSweeping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    250,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                250,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                250,
            ),
            unique_ptr_1d68::release({
                *t_4.p() = make_unique_2343();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_IsSweeping_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedExpectSweepingOnOwningThread {
    pub heap_handle_: *const HeapHandle,
}

impl GCedExpectSweepingOnOwningThread {
    #[inline]
    pub unsafe fn new(heap_handle: *const HeapHandle) -> Self { Self { heap_handle_: heap_handle } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsSweepingOnOwningThread(
                    (*this).heap_handle_,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        271,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweepingOnOwningThread(heap_handle_)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_IsSweepingOnOwningThread_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_IsSweepingOnOwningThread_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_IsSweepingOnOwningThread_Test),
    pub delete: unsafe fn(*mut GCHeapTest_IsSweepingOnOwningThread_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_IsSweepingOnOwningThread_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_IsSweepingOnOwningThread_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_IsSweepingOnOwningThread_Test),
    pub Setup: unsafe fn(*mut GCHeapTest_IsSweepingOnOwningThread_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_IsSweepingOnOwningThread_Test_VTABLE: rt::Const<(
    rt::VTable<GCHeapTest_IsSweepingOnOwningThread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapTest_IsSweepingOnOwningThread_Test_vtable {
        destroy: GCHeapTest_IsSweepingOnOwningThread_Test::dtor,
        delete: |p0| unsafe {
            GCHeapTest_IsSweepingOnOwningThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCHeapTest_IsSweepingOnOwningThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapTest_IsSweepingOnOwningThread_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapTest_IsSweepingOnOwningThread_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let config = GCConfig::PreciseIncrementalMarkingConcurrentSweepingConfig();
        let heap = Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base));
        MakeGarbageCollected_f602(
            crate::include::cppgc::heap::Heap::GetAllocationHandle(&raw mut (*heap).base_Heap),
            heap,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsSweepingOnOwningThread(
                    &raw const (*heap).base_HeapBase.base_HeapHandle,
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        288,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweepingOnOwningThread(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Heap::StartIncrementalGarbageCollection(heap, config);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsSweepingOnOwningThread(
                    &raw const (*heap).base_HeapBase.base_HeapHandle,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        290,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweepingOnOwningThread(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        Heap::FinalizeIncrementalGarbageCollectionIfRunning(heap, config);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsSweepingOnOwningThread(
                    &raw const (*heap).base_HeapBase.base_HeapHandle,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        292,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweepingOnOwningThread(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        Sweeper::FinishIfRunning(HeapBase::sweeper(Heap::AsBase(heap)));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsSweepingOnOwningThread(
                    &raw const (*heap).base_HeapBase.base_HeapHandle,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        294,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweepingOnOwningThread(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static GCHeapTest_IsSweepingOnOwningThread_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_IsSweepingOnOwningThread_Test_test_info_() {
    *GCHeapTest_IsSweepingOnOwningThread_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d5a9_dd5a9);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsSweepingOnOwningThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    282,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                282,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                282,
            ),
            __Cr_unique_ptr_d5a9_dd5a9::release({
                *t_4.p() = __Cr_make_unique_7964_712_e7964();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_IsSweepingOnOwningThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectAtomicPause {
    pub handle_: *mut HeapHandle,
}

impl ExpectAtomicPause {
    #[inline]
    pub unsafe fn InvokePreFinalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::IsHeapObjectAlive_ExpectAtomicPause(liveness_broker, self_) {
            return false;
        }
        Self::PreFinalizer(self_);
        true
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, handle: *mut HeapHandle) {
        PrefinalizerRegistration::ctor(
            this as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::InvokePreFinalizer),
        );
        (*this).handle_ = handle;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsInAtomicPause((*this).handle_)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        305,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsInAtomicPause(handle_)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn PreFinalizer(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsInAtomicPause((*this).handle_)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        308,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsInAtomicPause(handle_)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_IsInAtomicPause_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_IsInAtomicPause_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_IsInAtomicPause_Test),
    pub delete: unsafe fn(*mut GCHeapTest_IsInAtomicPause_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_IsInAtomicPause_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_IsInAtomicPause_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_IsInAtomicPause_Test),
    pub Setup: unsafe fn(*mut GCHeapTest_IsInAtomicPause_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_IsInAtomicPause_Test_VTABLE: rt::Const<(rt::VTable<GCHeapTest_IsInAtomicPause_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCHeapTest_IsInAtomicPause_Test_vtable {
            destroy: GCHeapTest_IsInAtomicPause_Test::dtor,
            delete: |p0| unsafe {
                GCHeapTest_IsInAtomicPause_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: GCHeapTest_IsInAtomicPause_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GCHeapTest_IsInAtomicPause_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapTest_IsInAtomicPause_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let config = GCConfig::PreciseIncrementalConfig();
        let heap = Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base));
        MakeGarbageCollected_ExpectAtomicPause_Heap_ref(
            HeapBase::object_allocator(heap as *mut HeapBase) as *mut AllocationHandle,
            heap,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsInAtomicPause(
                    &raw const (*heap).base_HeapBase.base_HeapHandle,
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        322,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsInAtomicPause(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Heap::StartIncrementalGarbageCollection(heap, config);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsInAtomicPause(
                    &raw const (*heap).base_HeapBase.base_HeapHandle,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        324,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsInAtomicPause(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        Heap::FinalizeIncrementalGarbageCollectionIfRunning(heap, config);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsInAtomicPause(
                    &raw const (*heap).base_HeapBase.base_HeapHandle,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        326,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsInAtomicPause(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        Sweeper::FinishIfRunning(HeapBase::sweeper(Heap::AsBase(heap)));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapState::IsInAtomicPause(
                    &raw const (*heap).base_HeapBase.base_HeapHandle,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        328,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsInAtomicPause(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static GCHeapTest_IsInAtomicPause_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_IsInAtomicPause_Test_test_info_() {
    *GCHeapTest_IsInAtomicPause_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_79a2);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsInAtomicPause".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    318,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                318,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                318,
            ),
            unique_ptr_79a2::release({
                *t_4.p() = make_unique_2c8c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_IsInAtomicPause_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_TerminateEmptyHeap_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_TerminateEmptyHeap_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_TerminateEmptyHeap_Test),
    pub delete: unsafe fn(*mut GCHeapTest_TerminateEmptyHeap_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_TerminateEmptyHeap_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_TerminateEmptyHeap_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_TerminateEmptyHeap_Test),
    pub Setup: unsafe fn(*mut GCHeapTest_TerminateEmptyHeap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_TerminateEmptyHeap_Test_VTABLE: rt::Const<(
    rt::VTable<GCHeapTest_TerminateEmptyHeap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapTest_TerminateEmptyHeap_Test_vtable {
        destroy: GCHeapTest_TerminateEmptyHeap_Test::dtor,
        delete: |p0| unsafe {
            GCHeapTest_TerminateEmptyHeap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCHeapTest_TerminateEmptyHeap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapTest_TerminateEmptyHeap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapTest_TerminateEmptyHeap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        HeapBase::Terminate(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase
        );
    }
}

pub static GCHeapTest_TerminateEmptyHeap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_TerminateEmptyHeap_Test_test_info_() {
    *GCHeapTest_TerminateEmptyHeap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_789d_c789d);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateEmptyHeap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    331,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                331,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                331,
            ),
            __Cr_unique_ptr_789d_c789d::release({
                *t_4.p() = make_unique_4e32();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_TerminateEmptyHeap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_TerminateClearsPersistent_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_TerminateClearsPersistent_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_TerminateClearsPersistent_Test),
    pub delete: unsafe fn(*mut GCHeapTest_TerminateClearsPersistent_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_TerminateClearsPersistent_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_TerminateClearsPersistent_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_TerminateClearsPersistent_Test),
    pub Setup: unsafe fn(*mut GCHeapTest_TerminateClearsPersistent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_TerminateClearsPersistent_Test_VTABLE: rt::Const<(
    rt::VTable<GCHeapTest_TerminateClearsPersistent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapTest_TerminateClearsPersistent_Test_vtable {
        destroy: GCHeapTest_TerminateClearsPersistent_Test::dtor,
        delete: |p0| unsafe {
            GCHeapTest_TerminateClearsPersistent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCHeapTest_TerminateClearsPersistent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapTest_TerminateClearsPersistent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapTest_TerminateClearsPersistent_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut foo = rt::room!(BasicPersistent_Foo_StrongPersistentPolicy);
        BasicPersistent_Foo_StrongPersistentPolicy::ctor(
            &raw mut foo,
            MakeGarbageCollected_Foo(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7ce97.p() }),
        );
        let _foo = rt::guard(&raw mut foo);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_Foo_ptr_0(BasicPersistent_Foo_StrongPersistentPolicy::Get(
                    &raw const foo,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        335,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"foo.Get()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        HeapBase::Terminate(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_Foo_ptr_0(BasicPersistent_Foo_StrongPersistentPolicy::Get(
                    &raw const foo,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        337,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"foo.Get()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static GCHeapTest_TerminateClearsPersistent_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_TerminateClearsPersistent_Test_test_info_() {
    *GCHeapTest_TerminateClearsPersistent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bf5c);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateClearsPersistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                333,
            ),
            unique_ptr_bf5c::release({
                *t_4.p() = make_unique_42e1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_TerminateClearsPersistent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_TerminateInvokesDestructor_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_TerminateInvokesDestructor_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_TerminateInvokesDestructor_Test),
    pub delete: unsafe fn(*mut GCHeapTest_TerminateInvokesDestructor_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_TerminateInvokesDestructor_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_TerminateInvokesDestructor_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_TerminateInvokesDestructor_Test),
    pub Setup: unsafe fn(*mut GCHeapTest_TerminateInvokesDestructor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_TerminateInvokesDestructor_Test_VTABLE: rt::Const<(
    rt::VTable<GCHeapTest_TerminateInvokesDestructor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapTest_TerminateInvokesDestructor_Test_vtable {
        destroy: GCHeapTest_TerminateInvokesDestructor_Test::dtor,
        delete: |p0| unsafe {
            GCHeapTest_TerminateInvokesDestructor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCHeapTest_TerminateInvokesDestructor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapTest_TerminateInvokesDestructor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapTest_TerminateInvokesDestructor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut foo = rt::room!(BasicPersistent_Foo_StrongPersistentPolicy);
        BasicPersistent_Foo_StrongPersistentPolicy::ctor(
            &raw mut foo,
            MakeGarbageCollected_Foo(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b4167.p() }),
        );
        let _foo = rt::guard(&raw mut foo);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &0,
                Foo_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        342,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        HeapBase::Terminate(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &1,
                Foo_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static GCHeapTest_TerminateInvokesDestructor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_TerminateInvokesDestructor_Test_test_info_() {
    *GCHeapTest_TerminateInvokesDestructor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_03e3);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateInvokesDestructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    340,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                340,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                340,
            ),
            unique_ptr_03e3::release({
                *t_4.p() = make_unique_ed6f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_TerminateInvokesDestructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cloner_Persistent {
    pub handle_: *mut AllocationHandle,
    pub count_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cloner_WeakPersistent {
    pub handle_: *mut AllocationHandle,
    pub count_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cloner_CrossThreadPersistent {
    pub handle_: *mut AllocationHandle,
    pub count_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cloner_WeakCrossThreadPersistent {
    pub handle_: *mut AllocationHandle,
    pub count_: usize,
}

impl Cloner_Persistent {
    #[inline]
    pub unsafe fn new(handle: *mut AllocationHandle, count: usize) -> Self { Self { handle_: handle, count_: count } }
}

impl Cloner_WeakPersistent {
    #[inline]
    pub unsafe fn new(handle: *mut AllocationHandle, count: usize) -> Self { Self { handle_: handle, count_: count } }
}

impl Cloner_CrossThreadPersistent {
    #[inline]
    pub unsafe fn new(handle: *mut AllocationHandle, count: usize) -> Self { Self { handle_: handle, count_: count } }
}

impl Cloner_WeakCrossThreadPersistent {
    #[inline]
    pub unsafe fn new(handle: *mut AllocationHandle, count: usize) -> Self { Self { handle_: handle, count_: count } }
}

impl Cloner_Persistent {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_b982(Cloner_Persistent_new_instance_.p()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        358,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"new_instance_".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *Cloner_Persistent_destructor_count.p() = (*Cloner_Persistent_destructor_count.p()).wrapping_add(1);
        if (*this).count_ != 0 {
            BasicPersistent_a45b::op_assign(
                Cloner_Persistent_new_instance_.p(),
                MakeGarbageCollected_5c94((*this).handle_, (*this).handle_, &mut (*this).count_.wrapping_sub(1)),
            );
        }
    }
}

impl Cloner_WeakPersistent {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_130b(Cloner_WeakPersistent_new_instance_.p()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        358,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"new_instance_".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *Cloner_WeakPersistent_destructor_count.p() = (*Cloner_WeakPersistent_destructor_count.p()).wrapping_add(1);
        if (*this).count_ != 0 {
            BasicPersistent_35e6::op_assign(
                Cloner_WeakPersistent_new_instance_.p(),
                MakeGarbageCollected_6a15((*this).handle_, (*this).handle_, &mut (*this).count_.wrapping_sub(1)),
            );
        }
    }
}

impl Cloner_CrossThreadPersistent {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_a3dc(Cloner_CrossThreadPersistent_new_instance_.p()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        358,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"new_instance_".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *Cloner_CrossThreadPersistent_destructor_count.p() =
            (*Cloner_CrossThreadPersistent_destructor_count.p()).wrapping_add(1);
        if (*this).count_ != 0 {
            BasicCrossThreadPersistent_cf97::op_assign(
                Cloner_CrossThreadPersistent_new_instance_.p(),
                MakeGarbageCollected_4399((*this).handle_, (*this).handle_, &mut (*this).count_.wrapping_sub(1)),
            );
        }
    }
}

impl Cloner_WeakCrossThreadPersistent {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_9735(Cloner_WeakCrossThreadPersistent_new_instance_.p()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        358,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"new_instance_".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *Cloner_WeakCrossThreadPersistent_destructor_count.p() =
            (*Cloner_WeakCrossThreadPersistent_destructor_count.p()).wrapping_add(1);
        if (*this).count_ != 0 {
            BasicCrossThreadPersistent_3b10::op_assign(
                Cloner_WeakCrossThreadPersistent_new_instance_.p(),
                MakeGarbageCollected_2ca3((*this).handle_, (*this).handle_, &mut (*this).count_.wrapping_sub(1)),
            );
        }
    }
}

pub static Cloner_Persistent_new_instance_: rt::Global<BasicPersistent_a45b> = rt::Global::zeroed();

pub unsafe fn start_Cloner_Persistent_new_instance_() {
    *Cloner_Persistent_new_instance_.p() = BasicPersistent_a45b::new(SourceLocation::Current(source_location {
        __ptr_: __Cr_source_location___impl_value_05018.p(),
    }));
    rt::at_exit(Cloner_Persistent_new_instance_.p());
}

pub static Cloner_WeakPersistent_new_instance_: rt::Global<BasicPersistent_35e6> = rt::Global::zeroed();

pub unsafe fn start_Cloner_WeakPersistent_new_instance_() {
    *Cloner_WeakPersistent_new_instance_.p() = BasicPersistent_35e6::new(SourceLocation::Current(source_location {
        __ptr_: __Cr_source_location___impl_value_05018.p(),
    }));
    rt::at_exit(Cloner_WeakPersistent_new_instance_.p());
}

pub static Cloner_CrossThreadPersistent_new_instance_: rt::Global<BasicCrossThreadPersistent_cf97> =
    rt::Global::zeroed();

pub unsafe fn start_Cloner_CrossThreadPersistent_new_instance_() {
    *Cloner_CrossThreadPersistent_new_instance_.p() =
        BasicCrossThreadPersistent_cf97::new(SourceLocation::Current(source_location {
            __ptr_: __Cr_source_location___impl_value_05018.p(),
        }));
    rt::at_exit(Cloner_CrossThreadPersistent_new_instance_.p());
}

pub static Cloner_WeakCrossThreadPersistent_new_instance_: rt::Global<BasicCrossThreadPersistent_3b10> =
    rt::Global::zeroed();

pub unsafe fn start_Cloner_WeakCrossThreadPersistent_new_instance_() {
    *Cloner_WeakCrossThreadPersistent_new_instance_.p() =
        BasicCrossThreadPersistent_3b10::new(SourceLocation::Current(source_location {
            __ptr_: __Cr_source_location___impl_value_05018.p(),
        }));
    rt::at_exit(Cloner_WeakCrossThreadPersistent_new_instance_.p());
}

pub static Cloner_Persistent_destructor_count: rt::Global<usize> = rt::Global::zeroed();

pub static Cloner_WeakPersistent_destructor_count: rt::Global<usize> = rt::Global::zeroed();

pub static Cloner_CrossThreadPersistent_destructor_count: rt::Global<usize> = rt::Global::zeroed();

pub static Cloner_WeakCrossThreadPersistent_destructor_count: rt::Global<usize> = rt::Global::zeroed();

pub unsafe fn TerminateReclaimsNewState_Persistent(mut platform: shared_ptr_Platform) {
    let _platform = rt::guard(&raw mut platform);
    let mut heap: __Cr_unique_ptr_Heap_f7447 = {
        rt::temp!(t_1, Heap_HeapOptions);
        crate::include::cppgc::heap::Heap::Create(
            shared_ptr_Platform::__Cr_new_shared_ptr_Platform_ref_3779b(platform),
            {
                Heap_HeapOptions::Default_(t_1.p());
                t_1.live()
            },
        )
    };
    let _heap = rt::guard(&raw mut heap);
    let mut cloner = rt::room!(BasicPersistent_a45b);
    BasicPersistent_a45b::ctor(
        &raw mut cloner,
        MakeGarbageCollected_7c8e(
            crate::include::cppgc::heap::Heap::GetAllocationHandle(heap.op_arrow()),
            crate::include::cppgc::heap::Heap::GetAllocationHandle(heap.op_arrow()),
            &mut 1,
        ),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cd6ca.p() }),
    );
    let _cloner = rt::guard(&raw mut cloner);
    *Cloner_Persistent_destructor_count.p() = 0;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_Cloner_Persistent_ptr_0(BasicPersistent_a45b::Get(
                &raw const cloner,
            )),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_2, Message);
                rt::temp!(t_5, string);
                rt::temp!(t_4, AssertHelper);
                Message::ctor(t_2.p());
                let a_3 = t_2.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_4.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view { __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(), __size_: 48 },
                    391,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_5.p(),
                            &raw const gtest_are_.assertion_result,
                            c"cloner.Get()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_5.live()
                    }),
                );
                AssertHelper::op_assign(t_4.live(), a_3);
            }
        }
    }
    HeapBase::Terminate(Heap::internal_From_Heap_ptr_ec67b(heap.get()) as *mut HeapBase);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_Cloner_Persistent_ptr_0(BasicPersistent_a45b::Get(
                &raw const cloner,
            )),
            expected_result: false,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_6, Message);
                rt::temp!(t_9, string);
                rt::temp!(t_8, AssertHelper);
                Message::ctor(t_6.p());
                let a_7 = t_6.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_8.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view { __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(), __size_: 48 },
                    393,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_9.p(),
                            &raw const gtest_are_.assertion_result,
                            c"cloner.Get()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_9.live()
                    }),
                );
                AssertHelper::op_assign(t_8.live(), a_7);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"2u".as_ptr(),
            c"ClonerImpl::destructor_count".as_ptr(),
            &2,
            Cloner_Persistent_destructor_count.p(),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_10, Message);
                rt::temp!(t_12, AssertHelper);
                Message::ctor(t_10.p());
                let a_11 = t_10.live() as *const Message;
                AssertHelper::ctor(
                    t_12.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    394,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
}

pub unsafe fn TerminateReclaimsNewState_WeakPersistent(mut platform: shared_ptr_Platform) {
    let _platform = rt::guard(&raw mut platform);
    let mut heap: __Cr_unique_ptr_Heap_f7447 = {
        rt::temp!(t_1, Heap_HeapOptions);
        crate::include::cppgc::heap::Heap::Create(
            shared_ptr_Platform::__Cr_new_shared_ptr_Platform_ref_3779b(platform),
            {
                Heap_HeapOptions::Default_(t_1.p());
                t_1.live()
            },
        )
    };
    let _heap = rt::guard(&raw mut heap);
    let mut cloner = rt::room!(BasicPersistent_3db1);
    BasicPersistent_3db1::ctor(
        &raw mut cloner,
        MakeGarbageCollected_9816(
            crate::include::cppgc::heap::Heap::GetAllocationHandle(heap.op_arrow()),
            crate::include::cppgc::heap::Heap::GetAllocationHandle(heap.op_arrow()),
            &mut 1,
        ),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bb0dc.p() }),
    );
    let _cloner = rt::guard(&raw mut cloner);
    *Cloner_WeakPersistent_destructor_count.p() = 0;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_Cloner_WeakPersistent_ptr_0(BasicPersistent_3db1::Get(
                &raw const cloner,
            )),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_2, Message);
                rt::temp!(t_5, string);
                rt::temp!(t_4, AssertHelper);
                Message::ctor(t_2.p());
                let a_3 = t_2.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_4.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view { __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(), __size_: 48 },
                    391,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_5.p(),
                            &raw const gtest_are_.assertion_result,
                            c"cloner.Get()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_5.live()
                    }),
                );
                AssertHelper::op_assign(t_4.live(), a_3);
            }
        }
    }
    HeapBase::Terminate(Heap::internal_From_Heap_ptr_ec67b(heap.get()) as *mut HeapBase);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_Cloner_WeakPersistent_ptr_0(BasicPersistent_3db1::Get(
                &raw const cloner,
            )),
            expected_result: false,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_6, Message);
                rt::temp!(t_9, string);
                rt::temp!(t_8, AssertHelper);
                Message::ctor(t_6.p());
                let a_7 = t_6.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_8.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view { __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(), __size_: 48 },
                    393,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_9.p(),
                            &raw const gtest_are_.assertion_result,
                            c"cloner.Get()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_9.live()
                    }),
                );
                AssertHelper::op_assign(t_8.live(), a_7);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"2u".as_ptr(),
            c"ClonerImpl::destructor_count".as_ptr(),
            &2,
            Cloner_WeakPersistent_destructor_count.p(),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_10, Message);
                rt::temp!(t_12, AssertHelper);
                Message::ctor(t_10.p());
                let a_11 = t_10.live() as *const Message;
                AssertHelper::ctor(
                    t_12.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    394,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
}

pub unsafe fn TerminateReclaimsNewState_CrossThreadPersistent(mut platform: shared_ptr_Platform) {
    let _platform = rt::guard(&raw mut platform);
    let mut heap: __Cr_unique_ptr_Heap_f7447 = {
        rt::temp!(t_1, Heap_HeapOptions);
        crate::include::cppgc::heap::Heap::Create(
            shared_ptr_Platform::__Cr_new_shared_ptr_Platform_ref_3779b(platform),
            {
                Heap_HeapOptions::Default_(t_1.p());
                t_1.live()
            },
        )
    };
    let _heap = rt::guard(&raw mut heap);
    let mut cloner = rt::room!(BasicPersistent_446d);
    BasicPersistent_446d::ctor(
        &raw mut cloner,
        MakeGarbageCollected_ad80(
            crate::include::cppgc::heap::Heap::GetAllocationHandle(heap.op_arrow()),
            crate::include::cppgc::heap::Heap::GetAllocationHandle(heap.op_arrow()),
            &mut 1,
        ),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_95a90.p() }),
    );
    let _cloner = rt::guard(&raw mut cloner);
    *Cloner_CrossThreadPersistent_destructor_count.p() = 0;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_89cc(BasicPersistent_446d::Get(&raw const cloner)),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_2, Message);
                rt::temp!(t_5, string);
                rt::temp!(t_4, AssertHelper);
                Message::ctor(t_2.p());
                let a_3 = t_2.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_4.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view { __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(), __size_: 48 },
                    391,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_5.p(),
                            &raw const gtest_are_.assertion_result,
                            c"cloner.Get()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_5.live()
                    }),
                );
                AssertHelper::op_assign(t_4.live(), a_3);
            }
        }
    }
    HeapBase::Terminate(Heap::internal_From_Heap_ptr_ec67b(heap.get()) as *mut HeapBase);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_89cc(BasicPersistent_446d::Get(&raw const cloner)),
            expected_result: false,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_6, Message);
                rt::temp!(t_9, string);
                rt::temp!(t_8, AssertHelper);
                Message::ctor(t_6.p());
                let a_7 = t_6.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_8.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view { __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(), __size_: 48 },
                    393,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_9.p(),
                            &raw const gtest_are_.assertion_result,
                            c"cloner.Get()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_9.live()
                    }),
                );
                AssertHelper::op_assign(t_8.live(), a_7);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"2u".as_ptr(),
            c"ClonerImpl::destructor_count".as_ptr(),
            &2,
            Cloner_CrossThreadPersistent_destructor_count.p(),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_10, Message);
                rt::temp!(t_12, AssertHelper);
                Message::ctor(t_10.p());
                let a_11 = t_10.live() as *const Message;
                AssertHelper::ctor(
                    t_12.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    394,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
}

pub unsafe fn TerminateReclaimsNewState_WeakCrossThreadPersistent(mut platform: shared_ptr_Platform) {
    let _platform = rt::guard(&raw mut platform);
    let mut heap: __Cr_unique_ptr_Heap_f7447 = {
        rt::temp!(t_1, Heap_HeapOptions);
        crate::include::cppgc::heap::Heap::Create(
            shared_ptr_Platform::__Cr_new_shared_ptr_Platform_ref_3779b(platform),
            {
                Heap_HeapOptions::Default_(t_1.p());
                t_1.live()
            },
        )
    };
    let _heap = rt::guard(&raw mut heap);
    let mut cloner = rt::room!(BasicPersistent_f589);
    BasicPersistent_f589::ctor(
        &raw mut cloner,
        MakeGarbageCollected_974b(
            crate::include::cppgc::heap::Heap::GetAllocationHandle(heap.op_arrow()),
            crate::include::cppgc::heap::Heap::GetAllocationHandle(heap.op_arrow()),
            &mut 1,
        ),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5fea0.p() }),
    );
    let _cloner = rt::guard(&raw mut cloner);
    *Cloner_WeakCrossThreadPersistent_destructor_count.p() = 0;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_68fc(BasicPersistent_f589::Get(&raw const cloner)),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_2, Message);
                rt::temp!(t_5, string);
                rt::temp!(t_4, AssertHelper);
                Message::ctor(t_2.p());
                let a_3 = t_2.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_4.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view { __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(), __size_: 48 },
                    391,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_5.p(),
                            &raw const gtest_are_.assertion_result,
                            c"cloner.Get()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_5.live()
                    }),
                );
                AssertHelper::op_assign(t_4.live(), a_3);
            }
        }
    }
    HeapBase::Terminate(Heap::internal_From_Heap_ptr_ec67b(heap.get()) as *mut HeapBase);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_68fc(BasicPersistent_f589::Get(&raw const cloner)),
            expected_result: false,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_6, Message);
                rt::temp!(t_9, string);
                rt::temp!(t_8, AssertHelper);
                Message::ctor(t_6.p());
                let a_7 = t_6.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_8.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view { __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(), __size_: 48 },
                    393,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_9.p(),
                            &raw const gtest_are_.assertion_result,
                            c"cloner.Get()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_9.live()
                    }),
                );
                AssertHelper::op_assign(t_8.live(), a_7);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"2u".as_ptr(),
            c"ClonerImpl::destructor_count".as_ptr(),
            &2,
            Cloner_WeakCrossThreadPersistent_destructor_count.p(),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_10, Message);
                rt::temp!(t_12, AssertHelper);
                Message::ctor(t_10.p());
                let a_11 = t_10.live() as *const Message;
                AssertHelper::ctor(
                    t_12.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    394,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_TerminateReclaimsNewState_Test {
    pub base: GCHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest_TerminateReclaimsNewState_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapTest_TerminateReclaimsNewState_Test),
    pub delete: unsafe fn(*mut GCHeapTest_TerminateReclaimsNewState_Test),
    pub SetUp: unsafe fn(*mut GCHeapTest_TerminateReclaimsNewState_Test),
    pub TearDown: unsafe fn(*mut GCHeapTest_TerminateReclaimsNewState_Test),
    pub TestBody: unsafe fn(*mut GCHeapTest_TerminateReclaimsNewState_Test),
    pub Setup: unsafe fn(*mut GCHeapTest_TerminateReclaimsNewState_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapTest_TerminateReclaimsNewState_Test_VTABLE: rt::Const<(
    rt::VTable<GCHeapTest_TerminateReclaimsNewState_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapTest_TerminateReclaimsNewState_Test_vtable {
        destroy: GCHeapTest_TerminateReclaimsNewState_Test::dtor,
        delete: |p0| unsafe {
            GCHeapTest_TerminateReclaimsNewState_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCHeapTest_TerminateReclaimsNewState_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapTest_TerminateReclaimsNewState_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapTest::ctor(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapTest_TerminateReclaimsNewState_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TerminateReclaimsNewState_Persistent(shared_ptr_Platform::new_TestPlatform_0_418(
            &mut rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0,
        ));
        TerminateReclaimsNewState_WeakPersistent(shared_ptr_Platform::new_TestPlatform_0_418(
            &mut rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0,
        ));
        TerminateReclaimsNewState_CrossThreadPersistent(shared_ptr_Platform::new_TestPlatform_0_418(
            &mut rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0,
        ));
        TerminateReclaimsNewState_WeakCrossThreadPersistent(shared_ptr_Platform::new_TestPlatform_0_418(
            &mut rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0,
        ));
    }
}

pub static GCHeapTest_TerminateReclaimsNewState_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCHeapTest_TerminateReclaimsNewState_Test_test_info_() {
    *GCHeapTest_TerminateReclaimsNewState_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dbda);
        string::ctor_0(t_1.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateReclaimsNewState".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    397,
                );
                t_2.live()
            },
            GetTypeId_GCHeapTest(),
            SuiteApiResolver_GCHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                397,
            ),
            SuiteApiResolver_GCHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                397,
            ),
            unique_ptr_dbda::release({
                *t_4.p() = make_unique_f047();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTest_TerminateReclaimsNewState_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapTest::dtor(this as *mut GCHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapDeathTest_TerminateProhibitsAllocation_Test {
    pub base: GCHeapDeathTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapDeathTest_TerminateProhibitsAllocation_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapDeathTest_TerminateProhibitsAllocation_Test),
    pub delete: unsafe fn(*mut GCHeapDeathTest_TerminateProhibitsAllocation_Test),
    pub SetUp: unsafe fn(*mut GCHeapDeathTest_TerminateProhibitsAllocation_Test),
    pub TearDown: unsafe fn(*mut GCHeapDeathTest_TerminateProhibitsAllocation_Test),
    pub TestBody: unsafe fn(*mut GCHeapDeathTest_TerminateProhibitsAllocation_Test),
    pub Setup:
        unsafe fn(*mut GCHeapDeathTest_TerminateProhibitsAllocation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapDeathTest_TerminateProhibitsAllocation_Test_VTABLE: rt::Const<(
    rt::VTable<GCHeapDeathTest_TerminateProhibitsAllocation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapDeathTest_TerminateProhibitsAllocation_Test_vtable {
        destroy: GCHeapDeathTest_TerminateProhibitsAllocation_Test::dtor,
        delete: |p0| unsafe {
            GCHeapDeathTest_TerminateProhibitsAllocation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCHeapDeathTest_TerminateProhibitsAllocation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapDeathTest_TerminateProhibitsAllocation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapDeathTest::ctor(this as *mut GCHeapDeathTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapDeathTest_TerminateProhibitsAllocation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        HeapBase::Terminate(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base.base))
                as *mut HeapBase,
        );
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"MakeGarbageCollected<Foo>(GetAllocationHandle())".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        409,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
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
                                MakeGarbageCollected_Foo(TestWithHeap::GetAllocationHandle(
                                    &raw const (*this).base.base.base,
                                ));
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        409,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
    }
}

pub static GCHeapDeathTest_TerminateProhibitsAllocation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCHeapDeathTest_TerminateProhibitsAllocation_Test_test_info_() {
    *GCHeapDeathTest_TerminateProhibitsAllocation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7f82);
        string::ctor_0(t_1.p(), c"GCHeapDeathTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateProhibitsAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    406,
                );
                t_2.live()
            },
            GetTypeId_GCHeapDeathTest(),
            SuiteApiResolver_GCHeapDeathTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                406,
            ),
            SuiteApiResolver_GCHeapDeathTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                406,
            ),
            unique_ptr_7f82::release({
                *t_4.p() = __Cr_make_unique_efab_712_defab();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapDeathTest_TerminateProhibitsAllocation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapDeathTest::dtor(this as *mut GCHeapDeathTest); }
}

pub unsafe fn LargeChainOfNewStates_Persistent(heap: *mut crate::include::cppgc::heap::Heap) {
    let mut jump: i32 = 0;
    let mut cloner = rt::room!(BasicPersistent_a45b);
    BasicPersistent_a45b::ctor(
        &raw mut cloner,
        MakeGarbageCollected_7c8e(
            crate::include::cppgc::heap::Heap::GetAllocationHandle(heap),
            crate::include::cppgc::heap::Heap::GetAllocationHandle(heap),
            &mut 1000,
        ),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e8f68.p() }),
    );
    let _cloner = rt::guard(&raw mut cloner);
    *Cloner_Persistent_destructor_count.p() = 0;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_Cloner_Persistent_ptr_0(BasicPersistent_a45b::Get(
                &raw const cloner,
            )),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, string);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view { __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(), __size_: 48 },
                    418,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"cloner.Get()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    loop {
        if jump == 0 && AlwaysTrue() {
            let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
            if {
                rt::temp!(t_5, Matcher_string_ref);
                !DeathTest::Create(
                    c"Heap::From(&heap)->Terminate()".as_ptr(),
                    {
                        MakeDeathTestMatcher(t_5.p(), rt::EMPTY.as_ptr());
                        t_5.live()
                    },
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    421,
                    &raw mut gtest_dt,
                )
            } {
                jump = 1;
                continue;
            }
            if !gtest_dt.is_null() {
                let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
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
                            HeapBase::Terminate(Heap::internal_From_Heap_ptr_ec67b(heap) as *mut HeapBase);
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
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    421,
                    DeathTest::LastMessage(),
                );
                AssertHelper::op_assign(t_8.live(), a_7);
            }
        }
        break;
    }
}

pub unsafe fn LargeChainOfNewStates_CrossThreadPersistent(heap: *mut crate::include::cppgc::heap::Heap) {
    let mut jump: i32 = 0;
    let mut cloner = rt::room!(BasicPersistent_446d);
    BasicPersistent_446d::ctor(
        &raw mut cloner,
        MakeGarbageCollected_ad80(
            crate::include::cppgc::heap::Heap::GetAllocationHandle(heap),
            crate::include::cppgc::heap::Heap::GetAllocationHandle(heap),
            &mut 1000,
        ),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f9ec8.p() }),
    );
    let _cloner = rt::guard(&raw mut cloner);
    *Cloner_CrossThreadPersistent_destructor_count.p() = 0;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_89cc(BasicPersistent_446d::Get(&raw const cloner)),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, string);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view { __data_: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(), __size_: 48 },
                    418,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"cloner.Get()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    loop {
        if jump == 0 && AlwaysTrue() {
            let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
            if {
                rt::temp!(t_5, Matcher_string_ref);
                !DeathTest::Create(
                    c"Heap::From(&heap)->Terminate()".as_ptr(),
                    {
                        MakeDeathTestMatcher(t_5.p(), rt::EMPTY.as_ptr());
                        t_5.live()
                    },
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    421,
                    &raw mut gtest_dt,
                )
            } {
                jump = 1;
                continue;
            }
            if !gtest_dt.is_null() {
                let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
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
                            HeapBase::Terminate(Heap::internal_From_Heap_ptr_ec67b(heap) as *mut HeapBase);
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
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    421,
                    DeathTest::LastMessage(),
                );
                AssertHelper::op_assign(t_8.live(), a_7);
            }
        }
        break;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test {
    pub base: GCHeapDeathTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test),
    pub delete: unsafe fn(*mut GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test),
    pub SetUp: unsafe fn(*mut GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test),
    pub TearDown: unsafe fn(*mut GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test),
    pub TestBody: unsafe fn(*mut GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test),
    pub Setup:
        unsafe fn(*mut GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test_VTABLE: rt::Const<(
    rt::VTable<GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test_vtable {
        destroy: GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test::dtor,
        delete: |p0| unsafe {
            GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapDeathTest::ctor(this as *mut GCHeapDeathTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LargeChainOfNewStates_Persistent(TestWithHeap::GetHeap(&raw const (*this).base.base.base));
    }
}

pub static GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test_test_info_() {
    *GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_03e1_003e1);
        string::ctor_0(t_1.p(), c"GCHeapDeathTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LargeChainOfNewStatesPersistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    424,
                );
                t_2.live()
            },
            GetTypeId_GCHeapDeathTest(),
            SuiteApiResolver_GCHeapDeathTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                424,
            ),
            SuiteApiResolver_GCHeapDeathTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                424,
            ),
            __Cr_unique_ptr_03e1_003e1::release({
                *t_4.p() = make_unique_6364();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapDeathTest_LargeChainOfNewStatesPersistent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapDeathTest::dtor(this as *mut GCHeapDeathTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test {
    pub base: GCHeapDeathTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test_vtable {
    pub destroy: unsafe fn(*mut GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test),
    pub delete: unsafe fn(*mut GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test),
    pub SetUp: unsafe fn(*mut GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test),
    pub TearDown: unsafe fn(*mut GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test),
    pub TestBody: unsafe fn(*mut GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test),
    pub Setup: unsafe fn(
        *mut GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test_VTABLE: rt::Const<(
    rt::VTable<GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test_vtable {
        destroy: GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test::dtor,
        delete: |p0| unsafe {
            GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCHeapDeathTest::ctor(this as *mut GCHeapDeathTest);
        *(this as *mut *const rt::Table) =
            &raw const GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LargeChainOfNewStates_CrossThreadPersistent(TestWithHeap::GetHeap(&raw const (*this).base.base.base));
    }
}

pub static GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test_test_info_() {
    *GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9975);
        string::ctor_0(t_1.p(), c"GCHeapDeathTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LargeChainOfNewStatesCrossThreadPersistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    428,
                );
                t_2.live()
            },
            GetTypeId_GCHeapDeathTest(),
            SuiteApiResolver_GCHeapDeathTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                428,
            ),
            SuiteApiResolver_GCHeapDeathTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                428,
            ),
            unique_ptr_9975::release({
                *t_4.p() = make_unique_e94f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapDeathTest_LargeChainOfNewStatesCrossThreadPersistent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCHeapDeathTest::dtor(this as *mut GCHeapDeathTest); }
}
