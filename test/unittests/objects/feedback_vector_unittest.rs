// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/feedback-vector-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_internal::WrappedIterator_c67b;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::String_;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1a82_31a82, __Cr_unique_ptr_71d2_571d2, __Cr_unique_ptr_970a_e970a, __Cr_unique_ptr_a1da_6a1da,
    __Cr_unique_ptr_ec92_7ec92, make_unique_T_712, unique_ptr_16e7, unique_ptr_1dc4, unique_ptr_2899, unique_ptr_35f5,
    unique_ptr_5c32, unique_ptr_712a, unique_ptr_7ac8, unique_ptr_9397, unique_ptr_DeathTest, unique_ptr_a084,
    unique_ptr_a9f7, unique_ptr_b0fb, unique_ptr_d319, unique_ptr_defe, unique_ptr_fb45,
};
use crate::lib::string::string;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    CmpEQImpl_T_Tagged_HeapObject_ref_424, CmpEQImpl_Tagged_HeapObject_ref_T_424, CmpEQImpl_i32_usize, V8_Fatal,
    base_CmpEQImpl_T_T_424_100d3, base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_62d8f, base_CmpEQImpl_T_T_424_d4273, base_CmpEQImpl_T_T_424_f628d,
    base_CmpEQImpl_i32_T_443_64a3b,
};
use crate::src::base::small_vector::base_kInlineSize_b0ac7;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{call_feedback_content, inline_cache_state, kTaggedSize, speculation_mode};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle, MapHandles, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{
    FeedbackMetadata, FeedbackNexus, FeedbackVector, FeedbackVectorSpec, FeedbackVector_kHeaderSize_,
    feedback_slot_kind,
};
use crate::src::objects::heap_object::{HeapObject, IsFeedbackCell_Tagged_HeapObject};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_MaybeObject, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::Union_Undefined_b0bf;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_FeedbackSlot_ref_f50c;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_FeedbackVectorTest;
use crate::test_::unittests::test_utils::{
    FeedbackVectorHelper, NewFeedbackVector_FeedbackVectorSpec, WithContextMixin, WithDefaultPlatformMixin,
    WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest),
    pub delete: unsafe fn(*mut FeedbackVectorTest),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest),
    pub Setup: unsafe fn(*mut FeedbackVectorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_VTABLE: rt::Const<(rt::VTable<FeedbackVectorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FeedbackVectorTest_vtable {
            destroy: FeedbackVectorTest::dtor,
            delete: |p0| unsafe {
                FeedbackVectorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FeedbackVectorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const FeedbackVectorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn GetFunction(this: *mut Self, name: *const i8) -> DirectHandle<JSFunction> {
        let mut v8_f = Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )))),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    name,
                ),
            ),
        );
        let f = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            crate::src::objects::objects::Object,
            JSFunction,
        >(
            Utils::OpenHandle_Data_ptr(
                Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(&raw mut v8_f)) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        f
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorStructure_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorStructure_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_VectorStructure_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_VectorStructure_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_VectorStructure_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_VectorStructure_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_VectorStructure_Test),
    pub Setup: unsafe fn(*mut FeedbackVectorTest_VectorStructure_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_VectorStructure_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_VectorStructure_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_VectorStructure_Test_vtable {
        destroy: FeedbackVectorTest_VectorStructure_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_VectorStructure_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_VectorStructure_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_VectorStructure_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_VectorStructure_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(isolate), c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        let mut vector: Handle<FeedbackVector>;
        {
            rt::local!(one_slot, FeedbackVectorSpec);
            FeedbackVectorSpec::ctor(one_slot, zone);
            FeedbackVectorSpec::AddForInSlot(one_slot);
            vector = NewFeedbackVector_FeedbackVectorSpec(isolate, one_slot);
            rt::local!(helper, FeedbackVectorHelper);
            FeedbackVectorHelper::ctor(helper, vector);
            let _helper = rt::guard(helper);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(1, FeedbackVectorHelper::slot_count(helper));
            rt::check!(_cmp, V8_Fatal, c"1 == helper.slot_count()");
        }
        {
            rt::local!(one_icslot, FeedbackVectorSpec);
            FeedbackVectorSpec::ctor(one_icslot, zone);
            FeedbackVectorSpec::AddCallICSlot(one_icslot);
            vector = NewFeedbackVector_FeedbackVectorSpec(isolate, one_icslot);
            rt::local!(helper, FeedbackVectorHelper);
            FeedbackVectorHelper::ctor(helper, vector);
            let _helper_2 = rt::guard(helper);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(1, FeedbackVectorHelper::slot_count(helper));
            rt::check!(_cmp, V8_Fatal, c"1 == helper.slot_count()");
        }
        {
            rt::local!(spec_, FeedbackVectorSpec);
            FeedbackVectorSpec::ctor(spec_, zone);
            for _ in 0..3i32 {
                FeedbackVectorSpec::AddForInSlot(spec_);
            }
            for _ in 0..5i32 {
                FeedbackVectorSpec::AddCallICSlot(spec_);
            }
            vector = NewFeedbackVector_FeedbackVectorSpec(isolate, spec_);
            rt::local!(helper, FeedbackVectorHelper);
            FeedbackVectorHelper::ctor(helper, vector);
            let _helper_3 = rt::guard(helper);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(8, FeedbackVectorHelper::slot_count(helper));
            rt::check!(_cmp, V8_Fatal, c"8 == helper.slot_count()");
            let mut index = FeedbackVector::GetIndex(FeedbackVectorHelper::slot(helper, 0));
            let _cmp = CmpEQImpl_FeedbackSlot_ref_f50c(
                FeedbackVectorHelper::slot(helper, 0),
                FeedbackVector::ToSlot(index as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"helper.slot(0) == vector->ToSlot(index)");
            index = FeedbackVector::GetIndex(FeedbackVectorHelper::slot(helper, 3));
            let _cmp = CmpEQImpl_FeedbackSlot_ref_f50c(
                FeedbackVectorHelper::slot(helper, 3),
                FeedbackVector::ToSlot(index as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"helper.slot(3) == vector->ToSlot(index)");
            index = FeedbackVector::GetIndex(FeedbackVectorHelper::slot(helper, 7));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                3i32.wrapping_add(4i32.wrapping_mul(FeedbackMetadata::GetSlotSize(feedback_slot_kind::kCall))),
                index,
            );
            rt::check!(_cmp, V8_Fatal, c"3 + 4 * FeedbackMetadata::GetSlotSize(FeedbackSlotKind::kCall) == index");
            let _cmp = CmpEQImpl_FeedbackSlot_ref_f50c(
                FeedbackVectorHelper::slot(helper, 7),
                FeedbackVector::ToSlot(index as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"helper.slot(7) == vector->ToSlot(index)");
            let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
                3i32.wrapping_add(5i32.wrapping_mul(FeedbackMetadata::GetSlotSize(feedback_slot_kind::kCall))),
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FeedbackVector::length(
                    vector.internal_op_arrow_const_e867b().op_arrow(),
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"3 + 5 * FeedbackMetadata::GetSlotSize(FeedbackSlotKind::kCall) == vector->length().value()"
            );
        }
        {
            rt::local!(spec_, FeedbackVectorSpec);
            FeedbackVectorSpec::ctor(spec_, zone);
            FeedbackVectorSpec::AddForInSlot(spec_);
            FeedbackVectorSpec::AddCreateClosureParameterCount(spec_, 0);
            FeedbackVectorSpec::AddForInSlot(spec_);
            vector = NewFeedbackVector_FeedbackVectorSpec(isolate, spec_);
            rt::local!(helper, FeedbackVectorHelper);
            FeedbackVectorHelper::ctor(helper, vector);
            let _helper_4 = rt::guard(helper);
            let cell = FeedbackVector::closure_feedback_cell(vector.internal_op_arrow_const_e867b().op_arrow(), 0);
            let _cmp = base_CmpEQImpl_T_T_424_62d8f::<Union_Undefined_b0bf, Undefined>(
                FeedbackCell::value(cell.op_arrow()),
                FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>)
                    .internal_op_deref_const_a21ff(),
            );
            rt::check!(_cmp, V8_Fatal, c"cell->value() == *factory->undefined_value()");
        }
    }
}

pub static FeedbackVectorTest_VectorStructure_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_VectorStructure_Test_test_info_() {
    *FeedbackVectorTest_VectorStructure_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_1dc4);
            string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"VectorStructure".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        29,
                    );
                    t_2.live()
                },
                GetTypeId_FeedbackVectorTest(),
                SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                    29,
                ),
                SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                    29,
                ),
                unique_ptr_1dc4::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_VectorStructure_Test>>(
                        TestFactoryImpl::<FeedbackVectorTest_VectorStructure_Test>::internal_new_7e308(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FeedbackVectorTest_VectorStructure_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

/// IC slots need an encoding to recognize what is in there.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorICMetadata_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorICMetadata_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_VectorICMetadata_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_VectorICMetadata_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_VectorICMetadata_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_VectorICMetadata_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_VectorICMetadata_Test),
    pub Setup: unsafe fn(*mut FeedbackVectorTest_VectorICMetadata_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_VectorICMetadata_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_VectorICMetadata_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_VectorICMetadata_Test_vtable {
        destroy: FeedbackVectorTest_VectorICMetadata_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_VectorICMetadata_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_VectorICMetadata_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_VectorICMetadata_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_VectorICMetadata_Test_VTABLE.0.0.slots as *const rt::Table;
        // IC slots need an encoding to recognize what is in there.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(isolate), c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        rt::local!(spec_, FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(spec_, zone);
        // Set metadata.
        for i in 0..40i32 {
            match i % 4 {
                0 => {
                    FeedbackVectorSpec::AddForInSlot(spec_);
                }
                1 => {
                    FeedbackVectorSpec::AddCallICSlot(spec_);
                }
                2 => {
                    FeedbackVectorSpec::AddLoadICSlot(spec_);
                }
                3 => {
                    FeedbackVectorSpec::AddKeyedLoadICSlot(spec_);
                }
                _ => {}
            }
        }
        let vector = NewFeedbackVector_FeedbackVectorSpec(isolate, spec_);
        rt::local!(helper, FeedbackVectorHelper);
        FeedbackVectorHelper::ctor(helper, vector);
        let _helper = rt::guard(helper);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(40, FeedbackVectorHelper::slot_count(helper));
        rt::check!(_cmp, V8_Fatal, c"40 == helper.slot_count()");
        // Meanwhile set some feedback values and type feedback values to
        // verify the data structure remains intact.
        FeedbackVector::SynchronizedSet(
            vector.internal_op_arrow_const_e867b().op_arrow(),
            FeedbackSlot::new_i32(0),
            Tagged_MaybeObject::internal_new_T_674_e6ea9::<FeedbackVector>(vector.internal_op_deref_const_a21ff()),
            UPDATE_WRITE_BARRIER,
        );
        // Verify the metadata is correctly set up from the spec.
        for i in 0..40i32 {
            let kind = FeedbackVector::GetKind(
                vector.internal_op_arrow_const_e867b().op_arrow(),
                FeedbackVectorHelper::slot(helper, i),
            );
            match i % 4 {
                0 => {
                    let _cmp = base_CmpEQImpl_T_T_424_16181(feedback_slot_kind::kForIn, kind);
                    rt::check!(_cmp, V8_Fatal, c"FeedbackSlotKind::kForIn == kind");
                }
                1 => {
                    let _cmp = base_CmpEQImpl_T_T_424_16181(feedback_slot_kind::kCall, kind);
                    rt::check!(_cmp, V8_Fatal, c"FeedbackSlotKind::kCall == kind");
                }
                2 => {
                    let _cmp = base_CmpEQImpl_T_T_424_16181(feedback_slot_kind::kLoadProperty, kind);
                    rt::check!(_cmp, V8_Fatal, c"FeedbackSlotKind::kLoadProperty == kind");
                }
                3 => {
                    let _cmp = base_CmpEQImpl_T_T_424_16181(feedback_slot_kind::kLoadKeyed, kind);
                    rt::check!(_cmp, V8_Fatal, c"FeedbackSlotKind::kLoadKeyed == kind");
                }
                _ => {}
            }
        }
    }
}

pub static FeedbackVectorTest_VectorICMetadata_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_VectorICMetadata_Test_test_info_() {
    *FeedbackVectorTest_VectorICMetadata_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_35f5);
            string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"VectorICMetadata".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        94,
                    );
                    t_2.live()
                },
                GetTypeId_FeedbackVectorTest(),
                SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                    94,
                ),
                SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                    94,
                ),
                unique_ptr_35f5::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_VectorICMetadata_Test>>(
                        TestFactoryImpl::<FeedbackVectorTest_VectorICMetadata_Test>::internal_new_edac1(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FeedbackVectorTest_VectorICMetadata_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorCallICStates_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorCallICStates_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_VectorCallICStates_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_VectorCallICStates_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_VectorCallICStates_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_VectorCallICStates_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_VectorCallICStates_Test),
    pub Setup: unsafe fn(*mut FeedbackVectorTest_VectorCallICStates_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_VectorCallICStates_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_VectorCallICStates_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_VectorCallICStates_Test_vtable {
        destroy: FeedbackVectorTest_VectorCallICStates_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_VectorCallICStates_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_VectorCallICStates_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_VectorCallICStates_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_VectorCallICStates_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        // Make sure function f has a call that uses a type feedback slot.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function foo() { return 17; };%EnsureFeedbackVectorForFunction(f);function f(a) { a(); } f(foo);"
                .as_ptr(),
        );
        let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"f".as_ptr());
        // There should be one IC.
        let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let slot = FeedbackSlot::new_i32(0);
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor(nexus, isolate, feedback_vector, slot);
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"f(function() { return 16; })".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::GENERIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::GENERIC == nexus.ic_state()");
        // After a collection, state should remain GENERIC.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<Isolate>(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::GENERIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::GENERIC == nexus.ic_state()");
    }
}

pub static FeedbackVectorTest_VectorCallICStates_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_VectorCallICStates_Test_test_info_() {
    *FeedbackVectorTest_VectorCallICStates_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_712a);
        string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VectorCallICStates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    146,
                );
                t_2.live()
            },
            GetTypeId_FeedbackVectorTest(),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                146,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                146,
            ),
            unique_ptr_712a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_VectorCallICStates_Test>>(
                    TestFactoryImpl::<FeedbackVectorTest_VectorCallICStates_Test>::internal_new_438e7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTest_VectorCallICStates_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

/// Test the Call IC states transfer with Function.prototype.apply
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorCallICStateApply_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorCallICStateApply_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_VectorCallICStateApply_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_VectorCallICStateApply_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_VectorCallICStateApply_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_VectorCallICStateApply_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_VectorCallICStateApply_Test),
    pub Setup:
        unsafe fn(*mut FeedbackVectorTest_VectorCallICStateApply_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_VectorCallICStateApply_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_VectorCallICStateApply_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_VectorCallICStateApply_Test_vtable {
        destroy: FeedbackVectorTest_VectorCallICStateApply_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_VectorCallICStateApply_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_VectorCallICStateApply_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_VectorCallICStateApply_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_VectorCallICStateApply_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test the Call IC states transfer with Function.prototype.apply
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        // Make sure function f has a call that uses a type feedback slot.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"var F;%EnsureFeedbackVectorForFunction(foo);function foo() { return F.apply(null, arguments); }F = Math.min;foo();".as_ptr());
        let foo = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"foo".as_ptr());
        let F = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"F".as_ptr());
        let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::feedback_vector(foo.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let slot = FeedbackSlot::new_i32(4);
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor(
            nexus,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            feedback_vector,
            slot,
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        let _cmp = base_CmpEQImpl_T_T_424_100d3(
            call_feedback_content::kReceiver,
            FeedbackNexus::GetCallFeedbackContent(nexus),
        );
        rt::check!(_cmp, V8_Fatal, c"CallFeedbackContent::kReceiver == nexus.GetCallFeedbackContent()");
        let mut heap_object = Tagged_HeapObject::new();
        rt::check!(
            FeedbackNexus::GetFeedback(nexus)
                .base
                .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object),
            V8_Fatal,
            c"nexus.GetFeedback().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = CmpEQImpl_T_Tagged_HeapObject_ref_424::<JSFunction>(F.internal_op_deref_const_6bcd5(), heap_object);
        rt::check!(_cmp, V8_Fatal, c"*F == heap_object");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"F = Math.max;foo();".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        let _cmp =
            base_CmpEQImpl_T_T_424_100d3(call_feedback_content::kTarget, FeedbackNexus::GetCallFeedbackContent(nexus));
        rt::check!(_cmp, V8_Fatal, c"CallFeedbackContent::kTarget == nexus.GetCallFeedbackContent()");
        rt::check!(
            FeedbackNexus::GetFeedback(nexus)
                .base
                .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object),
            V8_Fatal,
            c"nexus.GetFeedback().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = CmpEQImpl_T_Tagged_HeapObject_ref_424::<JSFunction>(
            Isolate::function_prototype_apply(isolate).internal_op_deref_const_a21ff(),
            heap_object,
        );
        rt::check!(_cmp, V8_Fatal, c"*isolate->function_prototype_apply() == heap_object");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"F.apply = (function () { return; });foo();".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::GENERIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::GENERIC == nexus.ic_state()");
    }
}

pub static FeedbackVectorTest_VectorCallICStateApply_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_VectorCallICStateApply_Test_test_info_() {
    *FeedbackVectorTest_VectorCallICStateApply_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fb45);
        string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VectorCallICStateApply".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            GetTypeId_FeedbackVectorTest(),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                174,
            ),
            unique_ptr_fb45::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_VectorCallICStateApply_Test>>(
                    TestFactoryImpl::<FeedbackVectorTest_VectorCallICStateApply_Test>::internal_new_ccd7b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTest_VectorCallICStateApply_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorCallFeedback_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorCallFeedback_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_VectorCallFeedback_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_VectorCallFeedback_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_VectorCallFeedback_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_VectorCallFeedback_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_VectorCallFeedback_Test),
    pub Setup: unsafe fn(*mut FeedbackVectorTest_VectorCallFeedback_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_VectorCallFeedback_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_VectorCallFeedback_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_VectorCallFeedback_Test_vtable {
        destroy: FeedbackVectorTest_VectorCallFeedback_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_VectorCallFeedback_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_VectorCallFeedback_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_VectorCallFeedback_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_VectorCallFeedback_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        // Make sure function f has a call that uses a type feedback slot.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function foo() { return 17; }%EnsureFeedbackVectorForFunction(f);function f(a) { a(); } f(foo);".as_ptr(),
        );
        let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"f".as_ptr());
        let foo = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"foo".as_ptr());
        // There should be one IC.
        let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let slot = FeedbackSlot::new_i32(0);
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor(
            nexus,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            feedback_vector,
            slot,
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        let mut heap_object = Tagged_HeapObject::new();
        rt::check!(
            FeedbackNexus::GetFeedback(nexus)
                .base
                .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object),
            V8_Fatal,
            c"nexus.GetFeedback().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp =
            CmpEQImpl_T_Tagged_HeapObject_ref_424::<JSFunction>(foo.internal_op_deref_const_6bcd5(), heap_object);
        rt::check!(_cmp, V8_Fatal, c"*foo == heap_object");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<Isolate>(),
        );
        // It should stay monomorphic even after a GC.
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
    }
}

pub static FeedbackVectorTest_VectorCallFeedback_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_VectorCallFeedback_Test_test_info_() {
    *FeedbackVectorTest_VectorCallFeedback_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_970a_e970a);
        string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VectorCallFeedback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    213,
                );
                t_2.live()
            },
            GetTypeId_FeedbackVectorTest(),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                213,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                213,
            ),
            __Cr_unique_ptr_970a_e970a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_VectorCallFeedback_Test>>(
                    TestFactoryImpl::<FeedbackVectorTest_VectorCallFeedback_Test>::internal_new_f32fd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTest_VectorCallFeedback_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorPolymorphicCallFeedback_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorPolymorphicCallFeedback_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_VectorPolymorphicCallFeedback_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_VectorPolymorphicCallFeedback_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_VectorPolymorphicCallFeedback_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_VectorPolymorphicCallFeedback_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_VectorPolymorphicCallFeedback_Test),
    pub Setup: unsafe fn(
        *mut FeedbackVectorTest_VectorPolymorphicCallFeedback_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_VectorPolymorphicCallFeedback_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_VectorPolymorphicCallFeedback_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_VectorPolymorphicCallFeedback_Test_vtable {
        destroy: FeedbackVectorTest_VectorPolymorphicCallFeedback_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_VectorPolymorphicCallFeedback_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_VectorPolymorphicCallFeedback_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_VectorPolymorphicCallFeedback_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_VectorPolymorphicCallFeedback_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).lazy_feedback_allocation, false);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        // Make sure the call feedback of a() in f() becomes polymorphic.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function foo_maker() { return () => { return 17; } }a_foo = foo_maker();function f(a) { a(); } f(foo_maker());f(foo_maker());".as_ptr());
        let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"f".as_ptr());
        let a_foo = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"a_foo".as_ptr());
        // There should be one IC.
        let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let slot = FeedbackSlot::new_i32(0);
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor(
            nexus,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            feedback_vector,
            slot,
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::POLYMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::POLYMORPHIC == nexus.ic_state()");
        let mut heap_object = Tagged_HeapObject::new();
        rt::check!(
            FeedbackNexus::GetFeedback(nexus)
                .base
                .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object),
            V8_Fatal,
            c"nexus.GetFeedback().GetHeapObjectIfWeak(&heap_object)"
        );
        rt::check!(IsFeedbackCell_Tagged_HeapObject(heap_object), V8_Fatal, c"IsFeedbackCell(heap_object)");
        // Ensure this is the feedback cell for the closure returned by
        // foo_maker.
        let _cmp = CmpEQImpl_Tagged_HeapObject_ref_T_424::<FeedbackCell>(
            heap_object,
            JSFunction::raw_feedback_cell(a_foo.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"heap_object == a_foo->raw_feedback_cell()");
    }
}

pub static FeedbackVectorTest_VectorPolymorphicCallFeedback_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_VectorPolymorphicCallFeedback_Test_test_info_() {
    *FeedbackVectorTest_VectorPolymorphicCallFeedback_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ac8);
        string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VectorPolymorphicCallFeedback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    242,
                );
                t_2.live()
            },
            GetTypeId_FeedbackVectorTest(),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                242,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                242,
            ),
            unique_ptr_7ac8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_VectorPolymorphicCallFeedback_Test>>(
                    TestFactoryImpl::<FeedbackVectorTest_VectorPolymorphicCallFeedback_Test>::internal_new_f5dcc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTest_VectorPolymorphicCallFeedback_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorCallFeedbackForArray_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorCallFeedbackForArray_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_VectorCallFeedbackForArray_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_VectorCallFeedbackForArray_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_VectorCallFeedbackForArray_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_VectorCallFeedbackForArray_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_VectorCallFeedbackForArray_Test),
    pub Setup:
        unsafe fn(*mut FeedbackVectorTest_VectorCallFeedbackForArray_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_VectorCallFeedbackForArray_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_VectorCallFeedbackForArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_VectorCallFeedbackForArray_Test_vtable {
        destroy: FeedbackVectorTest_VectorCallFeedbackForArray_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_VectorCallFeedbackForArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_VectorCallFeedbackForArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_VectorCallFeedbackForArray_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_VectorCallFeedbackForArray_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        // Make sure function f has a call that uses a type feedback slot.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function f(a) { a(); };%EnsureFeedbackVectorForFunction(f);f(Array);".as_ptr(),
        );
        let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"f".as_ptr());
        // There should be one IC.
        let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let slot = FeedbackSlot::new_i32(0);
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor(
            nexus,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            feedback_vector,
            slot,
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        let mut heap_object = Tagged_HeapObject::new();
        rt::check!(
            FeedbackNexus::GetFeedback(nexus)
                .base
                .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object),
            V8_Fatal,
            c"nexus.GetFeedback().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = CmpEQImpl_T_Tagged_HeapObject_ref_424::<JSFunction>(
            Isolate::array_function(isolate).internal_op_deref_const_a21ff(),
            heap_object,
        );
        rt::check!(_cmp, V8_Fatal, c"*isolate->array_function() == heap_object");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<Isolate>(),
        );
        // It should stay monomorphic even after a GC.
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
    }
}

pub static FeedbackVectorTest_VectorCallFeedbackForArray_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_VectorCallFeedbackForArray_Test_test_info_() {
    *FeedbackVectorTest_VectorCallFeedbackForArray_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1a82_31a82);
        string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VectorCallFeedbackForArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    272,
                );
                t_2.live()
            },
            GetTypeId_FeedbackVectorTest(),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                272,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                272,
            ),
            __Cr_unique_ptr_1a82_31a82::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_VectorCallFeedbackForArray_Test>>(
                    TestFactoryImpl::<FeedbackVectorTest_VectorCallFeedbackForArray_Test>::internal_new_f1fe9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTest_VectorCallFeedbackForArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorCallCounts_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorCallCounts_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_VectorCallCounts_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_VectorCallCounts_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_VectorCallCounts_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_VectorCallCounts_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_VectorCallCounts_Test),
    pub Setup: unsafe fn(*mut FeedbackVectorTest_VectorCallCounts_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_VectorCallCounts_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_VectorCallCounts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_VectorCallCounts_Test_vtable {
        destroy: FeedbackVectorTest_VectorCallCounts_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_VectorCallCounts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_VectorCallCounts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_VectorCallCounts_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_VectorCallCounts_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        // Make sure function f has a call that uses a type feedback slot.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function foo() { return 17; }%EnsureFeedbackVectorForFunction(f);function f(a) { a(); } f(foo);".as_ptr(),
        );
        let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"f".as_ptr());
        // There should be one IC.
        let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let slot = FeedbackSlot::new_i32(0);
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor(
            nexus,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            feedback_vector,
            slot,
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"f(foo); f(foo);".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(3, FeedbackNexus::GetCallCount(nexus));
        rt::check!(_cmp, V8_Fatal, c"3 == nexus.GetCallCount()");
        // Send the IC megamorphic, but we should still have incrementing counts.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"f(function() { return 12; });".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::GENERIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::GENERIC == nexus.ic_state()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(4, FeedbackNexus::GetCallCount(nexus));
        rt::check!(_cmp, V8_Fatal, c"4 == nexus.GetCallCount()");
    }
}

pub static FeedbackVectorTest_VectorCallCounts_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_VectorCallCounts_Test_test_info_() {
    *FeedbackVectorTest_VectorCallCounts_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_9397);
            string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"VectorCallCounts".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        300,
                    );
                    t_2.live()
                },
                GetTypeId_FeedbackVectorTest(),
                SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                    300,
                ),
                SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                    300,
                ),
                unique_ptr_9397::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_VectorCallCounts_Test>>(
                        TestFactoryImpl::<FeedbackVectorTest_VectorCallCounts_Test>::internal_new_021c3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FeedbackVectorTest_VectorCallCounts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorConstructCounts_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorConstructCounts_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_VectorConstructCounts_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_VectorConstructCounts_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_VectorConstructCounts_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_VectorConstructCounts_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_VectorConstructCounts_Test),
    pub Setup: unsafe fn(*mut FeedbackVectorTest_VectorConstructCounts_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_VectorConstructCounts_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_VectorConstructCounts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_VectorConstructCounts_Test_vtable {
        destroy: FeedbackVectorTest_VectorConstructCounts_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_VectorConstructCounts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_VectorConstructCounts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_VectorConstructCounts_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_VectorConstructCounts_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        // Make sure function f has a call that uses a type feedback slot.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function Foo() {}%EnsureFeedbackVectorForFunction(f);function f(a) { new a(); } f(Foo);".as_ptr(),
        );
        let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"f".as_ptr());
        let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let slot = FeedbackSlot::new_i32(0);
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor(
            nexus,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            feedback_vector,
            slot,
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        rt::check!(
            FeedbackVector::Get(feedback_vector.internal_op_arrow_const_e867b().op_arrow(), slot)
                .base
                .IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
            V8_Fatal,
            c"feedback_vector->Get(slot).IsWeak()"
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"f(Foo); f(Foo);".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(3, FeedbackNexus::GetCallCount(nexus));
        rt::check!(_cmp, V8_Fatal, c"3 == nexus.GetCallCount()");
        // Send the IC megamorphic, but we should still have incrementing counts.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"f(function() {});".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::GENERIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::GENERIC == nexus.ic_state()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(4, FeedbackNexus::GetCallCount(nexus));
        rt::check!(_cmp, V8_Fatal, c"4 == nexus.GetCallCount()");
    }
}

pub static FeedbackVectorTest_VectorConstructCounts_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_VectorConstructCounts_Test_test_info_() {
    *FeedbackVectorTest_VectorConstructCounts_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d319);
        string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VectorConstructCounts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    330,
                );
                t_2.live()
            },
            GetTypeId_FeedbackVectorTest(),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                330,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                330,
            ),
            unique_ptr_d319::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_VectorConstructCounts_Test>>(
                    TestFactoryImpl::<FeedbackVectorTest_VectorConstructCounts_Test>::internal_new_47eac(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTest_VectorConstructCounts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorSpeculationMode_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorSpeculationMode_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_VectorSpeculationMode_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_VectorSpeculationMode_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_VectorSpeculationMode_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_VectorSpeculationMode_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_VectorSpeculationMode_Test),
    pub Setup: unsafe fn(*mut FeedbackVectorTest_VectorSpeculationMode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_VectorSpeculationMode_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_VectorSpeculationMode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_VectorSpeculationMode_Test_vtable {
        destroy: FeedbackVectorTest_VectorSpeculationMode_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_VectorSpeculationMode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_VectorSpeculationMode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_VectorSpeculationMode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_VectorSpeculationMode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        // Make sure function f has a call that uses a type feedback slot.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function Foo() {}%EnsureFeedbackVectorForFunction(f);function f(a) { new a(); } f(Foo);".as_ptr(),
        );
        let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"f".as_ptr());
        let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let slot = FeedbackSlot::new_i32(0);
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor(
            nexus,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            feedback_vector,
            slot,
        );
        let _cmp =
            base_CmpEQImpl_T_T_424_100d3(speculation_mode::kAllowSpeculation, FeedbackNexus::GetSpeculationMode(nexus));
        rt::check!(_cmp, V8_Fatal, c"SpeculationMode::kAllowSpeculation == nexus.GetSpeculationMode()");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"f(Foo); f(Foo);".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(3, FeedbackNexus::GetCallCount(nexus));
        rt::check!(_cmp, V8_Fatal, c"3 == nexus.GetCallCount()");
        let _cmp =
            base_CmpEQImpl_T_T_424_100d3(speculation_mode::kAllowSpeculation, FeedbackNexus::GetSpeculationMode(nexus));
        rt::check!(_cmp, V8_Fatal, c"SpeculationMode::kAllowSpeculation == nexus.GetSpeculationMode()");
        FeedbackNexus::SetSpeculationMode(nexus, speculation_mode::kDisallowSpeculation);
        let _cmp = base_CmpEQImpl_T_T_424_100d3(
            speculation_mode::kDisallowSpeculation,
            FeedbackNexus::GetSpeculationMode(nexus),
        );
        rt::check!(_cmp, V8_Fatal, c"SpeculationMode::kDisallowSpeculation == nexus.GetSpeculationMode()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(3, FeedbackNexus::GetCallCount(nexus));
        rt::check!(_cmp, V8_Fatal, c"3 == nexus.GetCallCount()");
        FeedbackNexus::SetSpeculationMode(nexus, speculation_mode::kAllowSpeculation);
        let _cmp =
            base_CmpEQImpl_T_T_424_100d3(speculation_mode::kAllowSpeculation, FeedbackNexus::GetSpeculationMode(nexus));
        rt::check!(_cmp, V8_Fatal, c"SpeculationMode::kAllowSpeculation == nexus.GetSpeculationMode()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(3, FeedbackNexus::GetCallCount(nexus));
        rt::check!(_cmp, V8_Fatal, c"3 == nexus.GetCallCount()");
    }
}

pub static FeedbackVectorTest_VectorSpeculationMode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_VectorSpeculationMode_Test_test_info_() {
    *FeedbackVectorTest_VectorSpeculationMode_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a084);
        string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VectorSpeculationMode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    362,
                );
                t_2.live()
            },
            GetTypeId_FeedbackVectorTest(),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                362,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                362,
            ),
            unique_ptr_a084::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_VectorSpeculationMode_Test>>(
                    TestFactoryImpl::<FeedbackVectorTest_VectorSpeculationMode_Test>::internal_new_d1c52(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTest_VectorSpeculationMode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test),
    pub Setup: unsafe fn(
        *mut FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test_vtable {
        destroy: FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).use_ic.to_bool() {
            return;
        }
        if !(*v8_flags.p()).turbofan.to_bool() {
            return;
        }
        if (*v8_flags.p()).jitless.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function min() { return Math.min.apply(null, arguments); }function f(x) { return min(x, 0); }%PrepareFunctionForOptimization(min);%PrepareFunctionForOptimization(f);f(1);".as_ptr());
        let min = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"min".as_ptr());
        let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::feedback_vector(min.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let slot = FeedbackSlot::new_i32(6);
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor(
            nexus,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            feedback_vector,
            slot,
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        let _cmp =
            base_CmpEQImpl_T_T_424_100d3(speculation_mode::kAllowSpeculation, FeedbackNexus::GetSpeculationMode(nexus));
        rt::check!(_cmp, V8_Fatal, c"SpeculationMode::kAllowSpeculation == nexus.GetSpeculationMode()");
        let _cmp = base_CmpEQImpl_T_T_424_100d3(
            call_feedback_content::kReceiver,
            FeedbackNexus::GetCallFeedbackContent(nexus),
        );
        rt::check!(_cmp, V8_Fatal, c"CallFeedbackContent::kReceiver == nexus.GetCallFeedbackContent()");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"%OptimizeFunctionOnNextCall(f); f(1);".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        let _cmp =
            base_CmpEQImpl_T_T_424_100d3(speculation_mode::kAllowSpeculation, FeedbackNexus::GetSpeculationMode(nexus));
        rt::check!(_cmp, V8_Fatal, c"SpeculationMode::kAllowSpeculation == nexus.GetSpeculationMode()");
        let _cmp = base_CmpEQImpl_T_T_424_100d3(
            call_feedback_content::kReceiver,
            FeedbackNexus::GetCallFeedbackContent(nexus),
        );
        rt::check!(_cmp, V8_Fatal, c"CallFeedbackContent::kReceiver == nexus.GetCallFeedbackContent()");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"f({});".as_ptr(),
        ); // Deoptimizes.
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        let _cmp = base_CmpEQImpl_T_T_424_100d3(
            speculation_mode::kDisallowSpeculation,
            FeedbackNexus::GetSpeculationMode(nexus),
        );
        rt::check!(_cmp, V8_Fatal, c"SpeculationMode::kDisallowSpeculation == nexus.GetSpeculationMode()");
        let _cmp = base_CmpEQImpl_T_T_424_100d3(
            call_feedback_content::kReceiver,
            FeedbackNexus::GetCallFeedbackContent(nexus),
        );
        rt::check!(_cmp, V8_Fatal, c"CallFeedbackContent::kReceiver == nexus.GetCallFeedbackContent()");
    }
}

pub static FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test_test_info_() {
    *FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_71d2_571d2);
        string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VectorCallSpeculationModeAndFeedbackContent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    395,
                );
                t_2.live()
            },
            GetTypeId_FeedbackVectorTest(),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                395,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                395,
            ),
            __Cr_unique_ptr_71d2_571d2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test>,
                >(TestFactoryImpl::<
                    FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test,
                >::internal_new_b4ff8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTest_VectorCallSpeculationModeAndFeedbackContent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorLoadICStates_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorLoadICStates_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_VectorLoadICStates_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_VectorLoadICStates_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_VectorLoadICStates_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_VectorLoadICStates_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_VectorLoadICStates_Test),
    pub Setup: unsafe fn(*mut FeedbackVectorTest_VectorLoadICStates_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_VectorLoadICStates_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_VectorLoadICStates_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_VectorLoadICStates_Test_vtable {
        destroy: FeedbackVectorTest_VectorLoadICStates_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_VectorLoadICStates_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_VectorLoadICStates_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_VectorLoadICStates_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_VectorLoadICStates_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        // Make sure function f has a call that uses a type feedback slot.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"var o = { foo: 3 };%EnsureFeedbackVectorForFunction(f);function f(a) { return a.foo; } f(o);".as_ptr(),
        );
        let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"f".as_ptr());
        // There should be one IC.
        let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let slot = FeedbackSlot::new_i32(0);
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor(
            nexus,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            feedback_vector,
            slot,
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        // Verify that the monomorphic map is the one we expect.
        let mut v8_o = Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )))),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"o".as_ptr(),
                ),
            ),
        );
        let o = internal_Cast_T_SourceLocation_520_cef79::<crate::src::objects::objects::Object, JSObject>(
            Utils::OpenDirectHandle_Data_ptr(
                Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(&raw mut v8_o)) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            HeapObject::map(o.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            FeedbackNexus::GetFirstMap(nexus),
        );
        rt::check!(_cmp, V8_Fatal, c"o->map() == nexus.GetFirstMap()");
        // Now go polymorphic.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"f({ blarg: 3, foo: 2 })".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::POLYMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::POLYMORPHIC == nexus.ic_state()");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"delete o.foo;f(o)".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::POLYMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::POLYMORPHIC == nexus.ic_state()");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"f({ blarg: 3, torino: 10, foo: 2 })".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::POLYMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::POLYMORPHIC == nexus.ic_state()");
        rt::local!(maps, MapHandles);
        MapHandles::ctor::<Isolate, { base_kInlineSize_b0ac7 }>(maps, isolate);
        let _maps = rt::guard(maps);
        FeedbackNexus::ExtractMaps(nexus, maps);
        let _cmp = CmpEQImpl_i32_usize(4, MapHandles::size(maps));
        rt::check!(_cmp, V8_Fatal, c"4 == maps.size()");
        // Finally driven megamorphic.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"f({ blarg: 3, gran: 3, torino: 10, foo: 2 })".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MEGAMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MEGAMORPHIC == nexus.ic_state()");
        rt::check!(FeedbackNexus::GetFirstMap(nexus).base.is_null(), V8_Fatal, c"nexus.GetFirstMap().is_null()");
        // After a collection, state should not be reset to PREMONOMORPHIC.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<Isolate>(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MEGAMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MEGAMORPHIC == nexus.ic_state()");
    }
}

pub static FeedbackVectorTest_VectorLoadICStates_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_VectorLoadICStates_Test_test_info_() {
    *FeedbackVectorTest_VectorLoadICStates_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c32);
        string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VectorLoadICStates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    429,
                );
                t_2.live()
            },
            GetTypeId_FeedbackVectorTest(),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                429,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                429,
            ),
            unique_ptr_5c32::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_VectorLoadICStates_Test>>(
                    TestFactoryImpl::<FeedbackVectorTest_VectorLoadICStates_Test>::internal_new_59fc2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTest_VectorLoadICStates_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test),
    pub Setup: unsafe fn(
        *mut FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test_vtable {
        destroy: FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        // Function f has 5 LoadGlobalICs: 3 for {o} references outside of "typeof"
        // operator and 2 for {o} references inside "typeof" operator.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"o = 10;function f() {  var x = o || 10;  var y = typeof o;  return o , typeof o, x , y, o;}%EnsureFeedbackVectorForFunction(f);f();".as_ptr());
        let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"f".as_ptr());
        // There should be two IC slots for {o} references outside and inside
        // typeof operator respectively.
        let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        rt::local!(helper, FeedbackVectorHelper);
        FeedbackVectorHelper::ctor(helper, feedback_vector);
        let _helper = rt::guard(helper);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(4, FeedbackVectorHelper::slot_count(helper));
        rt::check!(_cmp, V8_Fatal, c"4 == helper.slot_count()");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            feedback_slot_kind::kLoadGlobalNotInsideTypeof,
            FeedbackVector::GetKind(
                FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                FeedbackVectorHelper::slot(helper, 0),
            ),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"FeedbackSlotKind::kLoadGlobalNotInsideTypeof == helper.vector()->GetKind(helper.slot(0))"
        );
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            feedback_slot_kind::kLoadGlobalInsideTypeof,
            FeedbackVector::GetKind(
                FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                FeedbackVectorHelper::slot(helper, 1),
            ),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"FeedbackSlotKind::kLoadGlobalInsideTypeof == helper.vector()->GetKind(helper.slot(1))"
        );
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            feedback_slot_kind::kTypeOf,
            FeedbackVector::GetKind(
                FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                FeedbackVectorHelper::slot(helper, 2),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"FeedbackSlotKind::kTypeOf == helper.vector()->GetKind(helper.slot(2))");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            feedback_slot_kind::kTypeOf,
            FeedbackVector::GetKind(
                FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                FeedbackVectorHelper::slot(helper, 3),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"FeedbackSlotKind::kTypeOf == helper.vector()->GetKind(helper.slot(3))");
        let slot1 = FeedbackVectorHelper::slot(helper, 0);
        let slot2 = FeedbackVectorHelper::slot(helper, 1);
        let slot3 = FeedbackVectorHelper::slot(helper, 2);
        let slot4 = FeedbackVectorHelper::slot(helper, 3);
        let _cmp: bool = {
            rt::local!(t_1, FeedbackNexus);
            FeedbackNexus::ctor(
                t_1,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                feedback_vector,
                slot1,
            );
            base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(t_1))
        };
        rt::check!(
            _cmp,
            V8_Fatal,
            c"InlineCacheState::MONOMORPHIC == FeedbackNexus(i_isolate(), feedback_vector, slot1).ic_state()"
        );
        let _cmp: bool = {
            rt::local!(t_2, FeedbackNexus);
            FeedbackNexus::ctor(
                t_2,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                feedback_vector,
                slot2,
            );
            base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(t_2))
        };
        rt::check!(
            _cmp,
            V8_Fatal,
            c"InlineCacheState::MONOMORPHIC == FeedbackNexus(i_isolate(), feedback_vector, slot2).ic_state()"
        );
        let _cmp: bool = {
            rt::local!(t_3, FeedbackNexus);
            FeedbackNexus::ctor(
                t_3,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                feedback_vector,
                slot3,
            );
            base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(t_3))
        };
        rt::check!(
            _cmp,
            V8_Fatal,
            c"InlineCacheState::MONOMORPHIC == FeedbackNexus(i_isolate(), feedback_vector, slot3).ic_state()"
        );
        let _cmp: bool = {
            rt::local!(t_4, FeedbackNexus);
            FeedbackNexus::ctor(
                t_4,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                feedback_vector,
                slot4,
            );
            base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(t_4))
        };
        rt::check!(
            _cmp,
            V8_Fatal,
            c"InlineCacheState::MONOMORPHIC == FeedbackNexus(i_isolate(), feedback_vector, slot4).ic_state()"
        );
    }
}

pub static FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test_test_info_() {
    *FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a1da_6a1da);
        string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VectorLoadGlobalICSlotSharing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_FeedbackVectorTest(),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                481,
            ),
            __Cr_unique_ptr_a1da_6a1da::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test>>(
                    TestFactoryImpl::<FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test>::internal_new_7ffc5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTest_VectorLoadGlobalICSlotSharing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorLoadICOnSmi_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorLoadICOnSmi_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_VectorLoadICOnSmi_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_VectorLoadICOnSmi_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_VectorLoadICOnSmi_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_VectorLoadICOnSmi_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_VectorLoadICOnSmi_Test),
    pub Setup: unsafe fn(*mut FeedbackVectorTest_VectorLoadICOnSmi_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_VectorLoadICOnSmi_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_VectorLoadICOnSmi_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_VectorLoadICOnSmi_Test_vtable {
        destroy: FeedbackVectorTest_VectorLoadICOnSmi_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_VectorLoadICOnSmi_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_VectorLoadICOnSmi_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_VectorLoadICOnSmi_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_VectorLoadICOnSmi_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let heap = Isolate::heap(isolate);
        // Make sure function f has a call that uses a type feedback slot.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"var o = { foo: 3 };%EnsureFeedbackVectorForFunction(f);function f(a) { return a.foo; } f(34);".as_ptr(),
        );
        let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"f".as_ptr());
        // There should be one IC.
        let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let slot = FeedbackSlot::new_i32(0);
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor(
            nexus,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            feedback_vector,
            slot,
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        // Verify that the monomorphic map is the one we expect.
        let number_map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
            ReadOnlyRoots::new(heap).heap_number_map(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(number_map, FeedbackNexus::GetFirstMap(nexus));
        rt::check!(_cmp, V8_Fatal, c"number_map == nexus.GetFirstMap()");
        // Now go polymorphic on o.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"f(o)".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::POLYMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::POLYMORPHIC == nexus.ic_state()");
        rt::local!(maps, MapHandles);
        MapHandles::ctor::<Isolate, { base_kInlineSize_b0ac7 }>(maps, isolate);
        let _maps = rt::guard(maps);
        FeedbackNexus::ExtractMaps(nexus, maps);
        let _cmp = CmpEQImpl_i32_usize(2, MapHandles::size(maps));
        rt::check!(_cmp, V8_Fatal, c"2 == maps.size()");
        // One of the maps should be the o map.
        let mut v8_o = Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )))),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"o".as_ptr(),
                ),
            ),
        );
        let o = internal_Cast_T_SourceLocation_520_cef79::<crate::src::objects::objects::Object, JSObject>(
            Utils::OpenDirectHandle_Data_ptr(
                Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(&raw mut v8_o)) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let mut number_map_found = false;
        let mut o_map_found = false;
        let mut begin_1 = MapHandles::begin(maps);
        let end_1 = MapHandles::end(maps);
        while !begin_1.internal_op_eq_T_const_1692_47631(&raw const end_1) {
            let current = *begin_1.internal_op_deref_const_421d1();
            if current.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(number_map.base.base) {
                number_map_found = true;
            } else if current.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(
                HeapObject::map(o.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).base.base,
            ) {
                o_map_found = true;
            }
            WrappedIterator_c67b::internal_op_inc_2ec0d(&raw mut begin_1);
        }
        rt::check!(number_map_found && o_map_found, V8_Fatal, c"number_map_found && o_map_found");
        // The degree of polymorphism doesn't change.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"f(100)".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::POLYMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::POLYMORPHIC == nexus.ic_state()");
        rt::local!(maps2, MapHandles);
        MapHandles::ctor::<Isolate, { base_kInlineSize_b0ac7 }>(maps2, isolate);
        let _maps2 = rt::guard(maps2);
        FeedbackNexus::ExtractMaps(nexus, maps2);
        let _cmp = CmpEQImpl_i32_usize(2, MapHandles::size(maps2));
        rt::check!(_cmp, V8_Fatal, c"2 == maps2.size()");
    }
}

pub static FeedbackVectorTest_VectorLoadICOnSmi_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_VectorLoadICOnSmi_Test_test_info_() {
    *FeedbackVectorTest_VectorLoadICOnSmi_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_ec92_7ec92);
            string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"VectorLoadICOnSmi".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        524,
                    );
                    t_2.live()
                },
                GetTypeId_FeedbackVectorTest(),
                SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                    524,
                ),
                SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                    524,
                ),
                __Cr_unique_ptr_ec92_7ec92::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_VectorLoadICOnSmi_Test>>(
                        TestFactoryImpl::<FeedbackVectorTest_VectorLoadICOnSmi_Test>::internal_new_2dbcc(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FeedbackVectorTest_VectorLoadICOnSmi_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test),
    pub Setup: unsafe fn(
        *mut FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test_vtable {
        destroy: FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        {
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function testvar(x) {  y = x;  y = a;  return y;}%EnsureFeedbackVectorForFunction(testvar);a = 3;testvar({});".as_ptr());
            let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"testvar".as_ptr());
            // There should be two LOAD_ICs, one for a and one for y at the end.
            let feedback_vector = internal_handle_T_Isolate_ptr_72_3c72b::<FeedbackVector>(
                JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            rt::local!(helper, FeedbackVectorHelper);
            FeedbackVectorHelper::ctor(helper, feedback_vector);
            let _helper = rt::guard(helper);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(3, FeedbackVectorHelper::slot_count(helper));
            rt::check!(_cmp, V8_Fatal, c"3 == helper.slot_count()");
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kStoreGlobalSloppy,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 0),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"FeedbackSlotKind::kStoreGlobalSloppy == helper.vector()->GetKind(helper.slot(0))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kLoadGlobalNotInsideTypeof,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 1),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"FeedbackSlotKind::kLoadGlobalNotInsideTypeof == helper.vector()->GetKind(helper.slot(1))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kLoadGlobalNotInsideTypeof,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 2),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"FeedbackSlotKind::kLoadGlobalNotInsideTypeof == helper.vector()->GetKind(helper.slot(2))"
            );
        }
        {
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function testprop(x) {  'use strict';  x.blue = a;}%EnsureFeedbackVectorForFunction(testprop);testprop({ blue: 3 });".as_ptr());
            let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"testprop".as_ptr());
            // There should be one LOAD_IC, for the load of a.
            let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
                JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            rt::local!(helper, FeedbackVectorHelper);
            FeedbackVectorHelper::ctor(helper, feedback_vector);
            let _helper_2 = rt::guard(helper);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(2, FeedbackVectorHelper::slot_count(helper));
            rt::check!(_cmp, V8_Fatal, c"2 == helper.slot_count()");
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kLoadGlobalNotInsideTypeof,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 0),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"FeedbackSlotKind::kLoadGlobalNotInsideTypeof == helper.vector()->GetKind(helper.slot(0))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kSetNamedStrict,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 1),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"FeedbackSlotKind::kSetNamedStrict == helper.vector()->GetKind(helper.slot(1))"
            );
        }
        {
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function testpropfunc(x) {  x().blue = a;  return x().blue;}%EnsureFeedbackVectorForFunction(testpropfunc);function makeresult() { return { blue: 3 }; }testpropfunc(makeresult);".as_ptr());
            let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"testpropfunc".as_ptr());
            // There should be 1 LOAD_GLOBAL_IC to load x (in both cases), 2 CALL_ICs
            // to call x and a LOAD_IC to load blue.
            let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
                JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            rt::local!(helper, FeedbackVectorHelper);
            FeedbackVectorHelper::ctor(helper, feedback_vector);
            let _helper_3 = rt::guard(helper);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(5, FeedbackVectorHelper::slot_count(helper));
            rt::check!(_cmp, V8_Fatal, c"5 == helper.slot_count()");
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kCall,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 0),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"FeedbackSlotKind::kCall == helper.vector()->GetKind(helper.slot(0))");
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kLoadGlobalNotInsideTypeof,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 1),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"FeedbackSlotKind::kLoadGlobalNotInsideTypeof == helper.vector()->GetKind(helper.slot(1))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kSetNamedSloppy,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 2),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"FeedbackSlotKind::kSetNamedSloppy == helper.vector()->GetKind(helper.slot(2))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kCall,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 3),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"FeedbackSlotKind::kCall == helper.vector()->GetKind(helper.slot(3))");
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kLoadProperty,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 4),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"FeedbackSlotKind::kLoadProperty == helper.vector()->GetKind(helper.slot(4))");
        }
        {
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function testkeyedprop(x) {  x[0] = a;  return x[0];}%EnsureFeedbackVectorForFunction(testkeyedprop);testkeyedprop([0, 1, 2]);".as_ptr());
            let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"testkeyedprop".as_ptr());
            // There should be 1 LOAD_GLOBAL_ICs for the load of a, and one
            // KEYED_LOAD_IC for the load of x[0] in the return statement.
            let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
                JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            rt::local!(helper, FeedbackVectorHelper);
            FeedbackVectorHelper::ctor(helper, feedback_vector);
            let _helper_4 = rt::guard(helper);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(3, FeedbackVectorHelper::slot_count(helper));
            rt::check!(_cmp, V8_Fatal, c"3 == helper.slot_count()");
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kLoadGlobalNotInsideTypeof,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 0),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"FeedbackSlotKind::kLoadGlobalNotInsideTypeof == helper.vector()->GetKind(helper.slot(0))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kSetKeyedSloppy,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 1),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"FeedbackSlotKind::kSetKeyedSloppy == helper.vector()->GetKind(helper.slot(1))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kLoadKeyed,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 2),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"FeedbackSlotKind::kLoadKeyed == helper.vector()->GetKind(helper.slot(2))");
        }
        {
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function testkeyedprop(x) {  'use strict';  x[0] = a;  return x[0];}%EnsureFeedbackVectorForFunction(testkeyedprop);testkeyedprop([0, 1, 2]);".as_ptr());
            let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"testkeyedprop".as_ptr());
            // There should be 1 LOAD_GLOBAL_ICs for the load of a, and one
            // KEYED_LOAD_IC for the load of x[0] in the return statement.
            let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
                JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            rt::local!(helper, FeedbackVectorHelper);
            FeedbackVectorHelper::ctor(helper, feedback_vector);
            let _helper_5 = rt::guard(helper);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(3, FeedbackVectorHelper::slot_count(helper));
            rt::check!(_cmp, V8_Fatal, c"3 == helper.slot_count()");
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kLoadGlobalNotInsideTypeof,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 0),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"FeedbackSlotKind::kLoadGlobalNotInsideTypeof == helper.vector()->GetKind(helper.slot(0))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kSetKeyedStrict,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 1),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"FeedbackSlotKind::kSetKeyedStrict == helper.vector()->GetKind(helper.slot(1))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kLoadKeyed,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 2),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"FeedbackSlotKind::kLoadKeyed == helper.vector()->GetKind(helper.slot(2))");
        }
        {
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function testcompound(x) {  'use strict';  x.old = x.young = x.in_between = a;  return x.old + x.young;}%EnsureFeedbackVectorForFunction(testcompound);testcompound({ old: 3, young: 3, in_between: 3 });".as_ptr());
            let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"testcompound".as_ptr());
            // There should be 1 LOAD_GLOBAL_IC for load of a and 2 LOAD_ICs, for load
            // of x.old and x.young. The `+` in `x.old + x.young` carries embedded
            // feedback in the BytecodeArray, so no FeedbackVector slot is allocated.
            let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
                JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            rt::local!(helper, FeedbackVectorHelper);
            FeedbackVectorHelper::ctor(helper, feedback_vector);
            let _helper_6 = rt::guard(helper);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(6, FeedbackVectorHelper::slot_count(helper));
            rt::check!(_cmp, V8_Fatal, c"6 == helper.slot_count()");
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kLoadGlobalNotInsideTypeof,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 0),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"FeedbackSlotKind::kLoadGlobalNotInsideTypeof == helper.vector()->GetKind(helper.slot(0))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kSetNamedStrict,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 1),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"FeedbackSlotKind::kSetNamedStrict == helper.vector()->GetKind(helper.slot(1))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kSetNamedStrict,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 2),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"FeedbackSlotKind::kSetNamedStrict == helper.vector()->GetKind(helper.slot(2))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kSetNamedStrict,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 3),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"FeedbackSlotKind::kSetNamedStrict == helper.vector()->GetKind(helper.slot(3))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kLoadProperty,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 4),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"FeedbackSlotKind::kLoadProperty == helper.vector()->GetKind(helper.slot(4))");
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                feedback_slot_kind::kLoadProperty,
                FeedbackVector::GetKind(
                    FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    FeedbackVectorHelper::slot(helper, 5),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"FeedbackSlotKind::kLoadProperty == helper.vector()->GetKind(helper.slot(5))");
        }
    }
}

pub static FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test_test_info_() {
    *FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a9f7);
        string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReferenceContextAllocatesNoSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    580,
                );
                t_2.live()
            },
            GetTypeId_FeedbackVectorTest(),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                580,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                580,
            ),
            unique_ptr_a9f7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test>>(
                    TestFactoryImpl::<FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test>::internal_new_28e31(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTest_ReferenceContextAllocatesNoSlots_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorStoreICBasic_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_VectorStoreICBasic_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_VectorStoreICBasic_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_VectorStoreICBasic_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_VectorStoreICBasic_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_VectorStoreICBasic_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_VectorStoreICBasic_Test),
    pub Setup: unsafe fn(*mut FeedbackVectorTest_VectorStoreICBasic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_VectorStoreICBasic_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_VectorStoreICBasic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_VectorStoreICBasic_Test_vtable {
        destroy: FeedbackVectorTest_VectorStoreICBasic_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_VectorStoreICBasic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_VectorStoreICBasic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_VectorStoreICBasic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_VectorStoreICBasic_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function f(a) {  a.foo = 5;};%EnsureFeedbackVectorForFunction(f);var a = { foo: 3 };f(a);f(a);f(a);"
                .as_ptr(),
        );
        let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"f".as_ptr());
        // There should be one IC slot.
        let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        rt::local!(helper, FeedbackVectorHelper);
        FeedbackVectorHelper::ctor(helper, feedback_vector);
        let _helper = rt::guard(helper);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, FeedbackVectorHelper::slot_count(helper));
        rt::check!(_cmp, V8_Fatal, c"1 == helper.slot_count()");
        let slot = FeedbackSlot::new_i32(0);
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor(
            nexus,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            feedback_vector,
            slot,
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
    }
}

pub static FeedbackVectorTest_VectorStoreICBasic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_VectorStoreICBasic_Test_test_info_() {
    *FeedbackVectorTest_VectorStoreICBasic_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_defe);
        string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VectorStoreICBasic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    723,
                );
                t_2.live()
            },
            GetTypeId_FeedbackVectorTest(),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                723,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                723,
            ),
            unique_ptr_defe::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_VectorStoreICBasic_Test>>(
                    TestFactoryImpl::<FeedbackVectorTest_VectorStoreICBasic_Test>::internal_new_d0d38(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTest_VectorStoreICBasic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test),
    pub Setup:
        unsafe fn(*mut FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test_vtable {
        destroy: FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function f(v) {  return {a: 0, b: v, c: 0};}%EnsureFeedbackVectorForFunction(f);f(1);f(2);f(3);".as_ptr(),
        );
        let f = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"f".as_ptr());
        // There should be one IC slot.
        let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::feedback_vector(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        rt::local!(helper, FeedbackVectorHelper);
        FeedbackVectorHelper::ctor(helper, feedback_vector);
        let _helper = rt::guard(helper);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, FeedbackVectorHelper::slot_count(helper));
        rt::check!(_cmp, V8_Fatal, c"2 == helper.slot_count()");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            feedback_slot_kind::kLiteral,
            FeedbackVector::GetKind(
                FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                FeedbackVectorHelper::slot(helper, 0),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"FeedbackSlotKind::kLiteral == helper.vector()->GetKind(helper.slot(0))");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            feedback_slot_kind::kDefineNamedOwn,
            FeedbackVector::GetKind(
                FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                FeedbackVectorHelper::slot(helper, 1),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"FeedbackSlotKind::kDefineNamedOwn == helper.vector()->GetKind(helper.slot(1))");
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor(
            nexus,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            feedback_vector,
            FeedbackVectorHelper::slot(helper, 1),
        );
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
    }
}

pub static FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test_test_info_() {
    *FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2899);
        string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DefineNamedOwnInLiteralIC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    748,
                );
                t_2.live()
            },
            GetTypeId_FeedbackVectorTest(),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                748,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                748,
            ),
            unique_ptr_2899::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test>>(
                    TestFactoryImpl::<FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test>::internal_new_520b0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTest_DefineNamedOwnInLiteralIC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_DefineNamedOwnIC_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_DefineNamedOwnIC_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_DefineNamedOwnIC_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_DefineNamedOwnIC_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_DefineNamedOwnIC_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_DefineNamedOwnIC_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_DefineNamedOwnIC_Test),
    pub Setup: unsafe fn(*mut FeedbackVectorTest_DefineNamedOwnIC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_DefineNamedOwnIC_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_DefineNamedOwnIC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_DefineNamedOwnIC_Test_vtable {
        destroy: FeedbackVectorTest_DefineNamedOwnIC_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_DefineNamedOwnIC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_DefineNamedOwnIC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_DefineNamedOwnIC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_DefineNamedOwnIC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).lazy_feedback_allocation, false);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"var C = class {  a = 1;};new C();new C();new C();".as_ptr(),
        );
        let c = FeedbackVectorTest::GetFunction(this as *mut FeedbackVectorTest, c"C".as_ptr());
        let initializer =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                crate::src::objects::objects::Object,
                JSFunction,
            >(
                JSReceiver::GetProperty_DirectHandle_Name(
                    isolate,
                    DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(c),
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                        FactoryBase::<Factory>::internal_class_fields_symbol_0dead(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                )
                .ToHandleChecked(),
                SourceLocation::CurrentIfDebug(),
            ));
        // There should be one IC slot in the instance members initializer.
        let feedback_vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::feedback_vector(initializer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        rt::local!(helper, FeedbackVectorHelper);
        FeedbackVectorHelper::ctor(helper, feedback_vector);
        let _helper = rt::guard(helper);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, FeedbackVectorHelper::slot_count(helper));
        rt::check!(_cmp, V8_Fatal, c"1 == helper.slot_count()");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            feedback_slot_kind::kDefineNamedOwn,
            FeedbackVector::GetKind(
                FeedbackVectorHelper::vector(helper).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                FeedbackVectorHelper::slot(helper, 0),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"FeedbackSlotKind::kDefineNamedOwn == helper.vector()->GetKind(helper.slot(0))");
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor(nexus, isolate, feedback_vector, FeedbackVectorHelper::slot(helper, 0));
        let _cmp = base_CmpEQImpl_T_T_424_d4273(inline_cache_state::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, V8_Fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
    }
}

pub static FeedbackVectorTest_DefineNamedOwnIC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_DefineNamedOwnIC_Test_test_info_() {
    *FeedbackVectorTest_DefineNamedOwnIC_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_16e7);
            string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DefineNamedOwnIC".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        773,
                    );
                    t_2.live()
                },
                GetTypeId_FeedbackVectorTest(),
                SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                    773,
                ),
                SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                    773,
                ),
                unique_ptr_16e7::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_DefineNamedOwnIC_Test>>(
                        TestFactoryImpl::<FeedbackVectorTest_DefineNamedOwnIC_Test>::internal_new_86cf9(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FeedbackVectorTest_DefineNamedOwnIC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_MaxLengthAndSizeFor_Test {
    pub base: FeedbackVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest_MaxLengthAndSizeFor_Test_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest_MaxLengthAndSizeFor_Test),
    pub delete: unsafe fn(*mut FeedbackVectorTest_MaxLengthAndSizeFor_Test),
    pub SetUp: unsafe fn(*mut FeedbackVectorTest_MaxLengthAndSizeFor_Test),
    pub TearDown: unsafe fn(*mut FeedbackVectorTest_MaxLengthAndSizeFor_Test),
    pub TestBody: unsafe fn(*mut FeedbackVectorTest_MaxLengthAndSizeFor_Test),
    pub Setup: unsafe fn(*mut FeedbackVectorTest_MaxLengthAndSizeFor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FeedbackVectorTest_MaxLengthAndSizeFor_Test_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTest_MaxLengthAndSizeFor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTest_MaxLengthAndSizeFor_Test_vtable {
        destroy: FeedbackVectorTest_MaxLengthAndSizeFor_Test::dtor,
        delete: |p0| unsafe {
            FeedbackVectorTest_MaxLengthAndSizeFor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FeedbackVectorTest_MaxLengthAndSizeFor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FeedbackVectorTest_MaxLengthAndSizeFor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackVectorTest::ctor(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const FeedbackVectorTest_MaxLengthAndSizeFor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"FeedbackVector::kHeaderSize".as_ptr(),
                c"FeedbackVector::SizeFor(0)".as_ptr(),
                FeedbackVector_kHeaderSize_.p(),
                &FeedbackVector::SizeFor(0),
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
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        810,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"FeedbackVector::kHeaderSize + 10 * kTaggedSize".as_ptr(),
                c"FeedbackVector::SizeFor(10)".as_ptr(),
                &(FeedbackVector::kHeaderSize + 10 * kTaggedSize),
                &FeedbackVector::SizeFor(10),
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
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        812,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"FeedbackVector::kHeaderSize + FeedbackVector::kMaxLength * kTaggedSize".as_ptr(),
                c"FeedbackVector::SizeFor(FeedbackVector::kMaxLength)".as_ptr(),
                &(FeedbackVector::kHeaderSize + FeedbackVector::kMaxLength * kTaggedSize),
                &FeedbackVector::SizeFor(FeedbackVector::kMaxLength),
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
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        815,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_10, Matcher_string_ref);
                    !DeathTest::Create(
                        c"{ FeedbackVector::SizeFor(-1); }".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_10.p(), c".*".as_ptr());
                            t_10.live()
                        },
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        817,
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
                                FeedbackVector::SizeFor(-1);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        817,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_14, Matcher_string_ref);
                    !DeathTest::Create(
                        c"{ FeedbackVector::SizeFor(FeedbackVector::kMaxLength + 1); }".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_14.p(), c".*".as_ptr());
                            t_14.live()
                        },
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        819,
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
                                FeedbackVector::SizeFor(FeedbackVector::kMaxLength + 1);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        819,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_18, Matcher_string_ref);
                    !DeathTest::Create(
                        c"{ FeedbackVector::SizeFor(1 << 30); }".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_18.p(), c".*".as_ptr());
                            t_18.live()
                        },
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        820,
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
                                FeedbackVector::SizeFor(1 << 30);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        820,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
            break;
        }
    }
}

pub static FeedbackVectorTest_MaxLengthAndSizeFor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FeedbackVectorTest_MaxLengthAndSizeFor_Test_test_info_() {
    *FeedbackVectorTest_MaxLengthAndSizeFor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b0fb);
        string::ctor_0(t_1.p(), c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MaxLengthAndSizeFor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    802,
                );
                t_2.live()
            },
            GetTypeId_FeedbackVectorTest(),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                802,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                802,
            ),
            unique_ptr_b0fb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FeedbackVectorTest_MaxLengthAndSizeFor_Test>>(
                    TestFactoryImpl::<FeedbackVectorTest_MaxLengthAndSizeFor_Test>::internal_new_8690e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTest_MaxLengthAndSizeFor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FeedbackVectorTest::dtor(this as *mut FeedbackVectorTest); }
}
