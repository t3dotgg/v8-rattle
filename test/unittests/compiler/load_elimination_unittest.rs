// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/load-elimination-unittest.cc

use crate::include::v8_internal::kExternalPointerNullTag;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_014e_5014e, __Cr_unique_ptr_3a9b_23a9b, __Cr_unique_ptr_976c_6976c, __Cr_unique_ptr_df56_bdf56,
    make_unique_T_712, unique_ptr_44f6, unique_ptr_473c, unique_ptr_5acf, unique_ptr_6a36, unique_ptr_8cac,
    unique_ptr_964f, unique_ptr_f2bc, unique_ptr_fb52, unique_ptr_ff2c, unique_ptr_ff81,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple_Matcher_Node_ptr_c7d4;
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::{allocation_type, branch_hint, kTaggedSize};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, branch_semantics, region_observability};
use crate::src::compiler::globals::kTaggedBase;
use crate::src::compiler::graph_reducer::AdvancedReducer_Editor;
use crate::src::compiler::heap_refs::{MapRef, OptionalRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::load_elimination::LoadElimination;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::simplified_operator::{ConstFieldInfo, ElementAccess, FieldAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::write_barrier_kind::{kMapWriteBarrier, kNoWriteBarrier};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::name::Name;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::test_::unittests::compiler::graph_reducer_unittest::MockAdvancedReducerEditor;
use crate::test_::unittests::compiler::graph_unittest::{GraphTest, TypedGraphTest};
use crate::test_::unittests::compiler::node_test_utils::IsTypeGuard;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::MakePredicateFormatterFromMatcher_Matcher_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_LoadEliminationTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, TestWithNativeContextAndZone, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, unused__,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::MockSpec;
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest {
    pub base: TypedGraphTest,
    pub simplified_: SimplifiedOperatorBuilder,
    pub jsgraph_: JSGraph,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_vtable {
    pub destroy: unsafe fn(*mut LoadEliminationTest),
    pub delete: unsafe fn(*mut LoadEliminationTest),
    pub SetUp: unsafe fn(*mut LoadEliminationTest),
    pub TearDown: unsafe fn(*mut LoadEliminationTest),
    pub TestBody: unsafe fn(*mut LoadEliminationTest),
    pub Setup: unsafe fn(*mut LoadEliminationTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoadEliminationTest_VTABLE: rt::Const<(rt::VTable<LoadEliminationTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoadEliminationTest_vtable {
            destroy: LoadEliminationTest::dtor,
            delete: |p0| unsafe {
                LoadEliminationTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoadEliminationTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedGraphTest::ctor(this as *mut TypedGraphTest, 3);
        *(this as *mut *const rt::Table) = &raw const LoadEliminationTest_VTABLE.0.0.slots as *const rt::Table;
        SimplifiedOperatorBuilder::ctor(
            &raw mut (*this).simplified_,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        JSGraph::ctor(
            &raw mut (*this).jsgraph_,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            std::ptr::null_mut::<JSOperatorBuilder>(),
            Self::simplified(this),
            std::ptr::null_mut::<MachineOperatorBuilder>(),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const LoadEliminationTest_VTABLE.0.0.slots as *const rt::Table;
        JSGraph::dtor(&raw mut (*this).jsgraph_);
        TypedGraphTest::dtor(this as *mut TypedGraphTest);
    }

    #[inline]
    pub unsafe fn jsgraph(this: *mut Self) -> *mut JSGraph { &raw mut (*this).jsgraph_ }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_LoadElementAndLoadElement_Test {
    pub base: LoadEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_LoadElementAndLoadElement_Test_vtable {
    pub destroy: unsafe fn(*mut LoadEliminationTest_LoadElementAndLoadElement_Test),
    pub delete: unsafe fn(*mut LoadEliminationTest_LoadElementAndLoadElement_Test),
    pub SetUp: unsafe fn(*mut LoadEliminationTest_LoadElementAndLoadElement_Test),
    pub TearDown: unsafe fn(*mut LoadEliminationTest_LoadElementAndLoadElement_Test),
    pub TestBody: unsafe fn(*mut LoadEliminationTest_LoadElementAndLoadElement_Test),
    pub Setup:
        unsafe fn(*mut LoadEliminationTest_LoadElementAndLoadElement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoadEliminationTest_LoadElementAndLoadElement_Test_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTest_LoadElementAndLoadElement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTest_LoadElementAndLoadElement_Test_vtable {
        destroy: LoadEliminationTest_LoadElementAndLoadElement_Test::dtor,
        delete: |p0| unsafe {
            LoadEliminationTest_LoadElementAndLoadElement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoadEliminationTest_LoadElementAndLoadElement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoadEliminationTest_LoadElementAndLoadElement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadEliminationTest::ctor(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LoadEliminationTest_LoadElementAndLoadElement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let index = GraphTest::Parameter_Type(this as *mut GraphTest, Type::UnsignedSmall(), 1);
        let access = ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            kTaggedSize,
            Type::Any(),
            MachineType::AnyTagged(),
            kNoWriteBarrier,
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        let mut load_elimination = LoadElimination::new(
            editor as *mut AdvancedReducer_Editor,
            GraphTest::broker(this as *mut GraphTest),
            LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _load_elimination = rt::guard(&raw mut load_elimination);
        LoadElimination::Reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadElement(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            effect,
            control,
        );
        let load1 = effect;
        LoadElimination::Reduce(&raw mut load_elimination, load1);
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadElement(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            effect,
            control,
        );
        let load2 = effect;
        {
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_5, Matcher<*mut Node>);
            rt::temp!(t_1, MockSpec<tuple_Matcher_Node_ptr_c7d4>);
            MockAdvancedReducerEditor::gmock_ReplaceWithValue(
                t_1.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), load2);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), load1);
                    t_3.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_4.p(), load1);
                    t_4.live()
                },
                {
                    <Matcher<*mut Node>>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                        t_5.p(),
                        unused__.p(),
                    );
                    t_5.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_c7d4>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_4cb73(
                MockSpec::<tuple_Matcher_Node_ptr_c7d4>::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                59,
                c"editor".as_ptr(),
                c"ReplaceWithValue(load2, load1, load1, _)".as_ptr(),
            );
        }
        let r = LoadElimination::Reduce(&raw mut load_elimination, load2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        61,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"load1".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const load1,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static LoadEliminationTest_LoadElementAndLoadElement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoadEliminationTest_LoadElementAndLoadElement_Test_test_info_() {
    *LoadEliminationTest_LoadElementAndLoadElement_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_964f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoadElementAndLoadElement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    40,
                );
                t_2.live()
            },
            GetTypeId_LoadEliminationTest(),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                40,
            ),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                40,
            ),
            unique_ptr_964f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoadEliminationTest_LoadElementAndLoadElement_Test>>(
                    TestFactoryImpl::<LoadEliminationTest_LoadElementAndLoadElement_Test>::internal_new_0a00c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTest_LoadElementAndLoadElement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoadEliminationTest::dtor(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_StoreElementAndLoadElement_Test {
    pub base: LoadEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_StoreElementAndLoadElement_Test_vtable {
    pub destroy: unsafe fn(*mut LoadEliminationTest_StoreElementAndLoadElement_Test),
    pub delete: unsafe fn(*mut LoadEliminationTest_StoreElementAndLoadElement_Test),
    pub SetUp: unsafe fn(*mut LoadEliminationTest_StoreElementAndLoadElement_Test),
    pub TearDown: unsafe fn(*mut LoadEliminationTest_StoreElementAndLoadElement_Test),
    pub TestBody: unsafe fn(*mut LoadEliminationTest_StoreElementAndLoadElement_Test),
    pub Setup:
        unsafe fn(*mut LoadEliminationTest_StoreElementAndLoadElement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoadEliminationTest_StoreElementAndLoadElement_Test_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTest_StoreElementAndLoadElement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTest_StoreElementAndLoadElement_Test_vtable {
        destroy: LoadEliminationTest_StoreElementAndLoadElement_Test::dtor,
        delete: |p0| unsafe {
            LoadEliminationTest_StoreElementAndLoadElement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoadEliminationTest_StoreElementAndLoadElement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoadEliminationTest_StoreElementAndLoadElement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadEliminationTest::ctor(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LoadEliminationTest_StoreElementAndLoadElement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let index = GraphTest::Parameter_Type(this as *mut GraphTest, Type::UnsignedSmall(), 1);
        let value = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 2);
        let access = ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            kTaggedSize,
            Type::Any(),
            MachineType::AnyTagged(),
            kNoWriteBarrier,
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        let mut load_elimination = LoadElimination::new(
            editor as *mut AdvancedReducer_Editor,
            GraphTest::broker(this as *mut GraphTest),
            LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _load_elimination = rt::guard(&raw mut load_elimination);
        LoadElimination::Reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::StoreElement(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            value,
            effect,
            control,
        );
        let store = effect;
        LoadElimination::Reduce(&raw mut load_elimination, store);
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadElement(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            effect,
            control,
        );
        let load = effect;
        {
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_5, Matcher<*mut Node>);
            rt::temp!(t_1, MockSpec<tuple_Matcher_Node_ptr_c7d4>);
            MockAdvancedReducerEditor::gmock_ReplaceWithValue(
                t_1.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), load);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), value);
                    t_3.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_4.p(), store);
                    t_4.live()
                },
                {
                    <Matcher<*mut Node>>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                        t_5.p(),
                        unused__.p(),
                    );
                    t_5.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_c7d4>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_4cb73(
                MockSpec::<tuple_Matcher_Node_ptr_c7d4>::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                86,
                c"editor".as_ptr(),
                c"ReplaceWithValue(load, value, store, _)".as_ptr(),
            );
        }
        let r = LoadElimination::Reduce(&raw mut load_elimination, load);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        88,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"value".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const value,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static LoadEliminationTest_StoreElementAndLoadElement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoadEliminationTest_StoreElementAndLoadElement_Test_test_info_() {
    *LoadEliminationTest_StoreElementAndLoadElement_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5acf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StoreElementAndLoadElement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    65,
                );
                t_2.live()
            },
            GetTypeId_LoadEliminationTest(),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                65,
            ),
            unique_ptr_5acf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoadEliminationTest_StoreElementAndLoadElement_Test>>(
                    TestFactoryImpl::<LoadEliminationTest_StoreElementAndLoadElement_Test>::internal_new_65591(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTest_StoreElementAndLoadElement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoadEliminationTest::dtor(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test {
    pub base: LoadEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test_vtable {
    pub destroy: unsafe fn(*mut LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test),
    pub delete: unsafe fn(*mut LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test),
    pub SetUp: unsafe fn(*mut LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test),
    pub TearDown: unsafe fn(*mut LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test),
    pub TestBody: unsafe fn(*mut LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test),
    pub Setup: unsafe fn(
        *mut LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test_vtable {
        destroy: LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test::dtor,
        delete: |p0| unsafe {
            LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadEliminationTest::ctor(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let index = GraphTest::Parameter_Type(this as *mut GraphTest, Type::UnsignedSmall(), 1);
        let value = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 2);
        let access = ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            kTaggedSize,
            Type::Any(),
            MachineType::AnyTagged(),
            kNoWriteBarrier,
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        let mut load_elimination = LoadElimination::new(
            editor as *mut AdvancedReducer_Editor,
            GraphTest::broker(this as *mut GraphTest),
            LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _load_elimination = rt::guard(&raw mut load_elimination);
        LoadElimination::Reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::StoreElement(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            value,
            effect,
            control,
        );
        let store1 = effect;
        LoadElimination::Reduce(&raw mut load_elimination, store1);
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::StoreField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                true,
            ),
            object,
            value,
            effect,
            control,
        );
        let store2 = effect;
        LoadElimination::Reduce(&raw mut load_elimination, store2);
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadElement(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            effect,
            control,
        );
        let load = effect;
        {
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_5, Matcher<*mut Node>);
            rt::temp!(t_1, MockSpec<tuple_Matcher_Node_ptr_c7d4>);
            MockAdvancedReducerEditor::gmock_ReplaceWithValue(
                t_1.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), load);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), value);
                    t_3.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_4.p(), store2);
                    t_4.live()
                },
                {
                    <Matcher<*mut Node>>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                        t_5.p(),
                        unused__.p(),
                    );
                    t_5.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_c7d4>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_4cb73(
                MockSpec::<tuple_Matcher_Node_ptr_c7d4>::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                118,
                c"editor".as_ptr(),
                c"ReplaceWithValue(load, value, store2, _)".as_ptr(),
            );
        }
        let r = LoadElimination::Reduce(&raw mut load_elimination, load);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"value".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const value,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test_test_info_() {
    *LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6a36);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StoreElementAndStoreFieldAndLoadElement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            GetTypeId_LoadEliminationTest(),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_6a36::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test>,
                >(TestFactoryImpl::<
                    LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test,
                >::internal_new_27e5f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTest_StoreElementAndStoreFieldAndLoadElement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoadEliminationTest::dtor(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_LoadFieldAndLoadField_Test {
    pub base: LoadEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_LoadFieldAndLoadField_Test_vtable {
    pub destroy: unsafe fn(*mut LoadEliminationTest_LoadFieldAndLoadField_Test),
    pub delete: unsafe fn(*mut LoadEliminationTest_LoadFieldAndLoadField_Test),
    pub SetUp: unsafe fn(*mut LoadEliminationTest_LoadFieldAndLoadField_Test),
    pub TearDown: unsafe fn(*mut LoadEliminationTest_LoadFieldAndLoadField_Test),
    pub TestBody: unsafe fn(*mut LoadEliminationTest_LoadFieldAndLoadField_Test),
    pub Setup:
        unsafe fn(*mut LoadEliminationTest_LoadFieldAndLoadField_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoadEliminationTest_LoadFieldAndLoadField_Test_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTest_LoadFieldAndLoadField_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTest_LoadFieldAndLoadField_Test_vtable {
        destroy: LoadEliminationTest_LoadFieldAndLoadField_Test::dtor,
        delete: |p0| unsafe {
            LoadEliminationTest_LoadFieldAndLoadField_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoadEliminationTest_LoadFieldAndLoadField_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoadEliminationTest_LoadFieldAndLoadField_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadEliminationTest::ctor(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LoadEliminationTest_LoadFieldAndLoadField_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            kTaggedSize,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kNoWriteBarrier,
            std::ptr::null::<i8>(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        let mut load_elimination = LoadElimination::new(
            editor as *mut AdvancedReducer_Editor,
            GraphTest::broker(this as *mut GraphTest),
            LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _load_elimination = rt::guard(&raw mut load_elimination);
        LoadElimination::Reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            control,
        );
        let load1 = effect;
        LoadElimination::Reduce(&raw mut load_elimination, load1);
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            control,
        );
        let load2 = effect;
        {
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_5, Matcher<*mut Node>);
            rt::temp!(t_1, MockSpec<tuple_Matcher_Node_ptr_c7d4>);
            MockAdvancedReducerEditor::gmock_ReplaceWithValue(
                t_1.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), load2);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), load1);
                    t_3.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_4.p(), load1);
                    t_4.live()
                },
                {
                    <Matcher<*mut Node>>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                        t_5.p(),
                        unused__.p(),
                    );
                    t_5.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_c7d4>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_4cb73(
                MockSpec::<tuple_Matcher_Node_ptr_c7d4>::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                144,
                c"editor".as_ptr(),
                c"ReplaceWithValue(load2, load1, load1, _)".as_ptr(),
            );
        }
        let r = LoadElimination::Reduce(&raw mut load_elimination, load2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"load1".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const load1,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static LoadEliminationTest_LoadFieldAndLoadField_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoadEliminationTest_LoadFieldAndLoadField_Test_test_info_() {
    *LoadEliminationTest_LoadFieldAndLoadField_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_976c_6976c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoadFieldAndLoadField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_LoadEliminationTest(),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                124,
            ),
            __Cr_unique_ptr_976c_6976c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoadEliminationTest_LoadFieldAndLoadField_Test>>(
                    TestFactoryImpl::<LoadEliminationTest_LoadFieldAndLoadField_Test>::internal_new_c954d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTest_LoadFieldAndLoadField_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoadEliminationTest::dtor(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_StoreFieldAndLoadField_Test {
    pub base: LoadEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_StoreFieldAndLoadField_Test_vtable {
    pub destroy: unsafe fn(*mut LoadEliminationTest_StoreFieldAndLoadField_Test),
    pub delete: unsafe fn(*mut LoadEliminationTest_StoreFieldAndLoadField_Test),
    pub SetUp: unsafe fn(*mut LoadEliminationTest_StoreFieldAndLoadField_Test),
    pub TearDown: unsafe fn(*mut LoadEliminationTest_StoreFieldAndLoadField_Test),
    pub TestBody: unsafe fn(*mut LoadEliminationTest_StoreFieldAndLoadField_Test),
    pub Setup:
        unsafe fn(*mut LoadEliminationTest_StoreFieldAndLoadField_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoadEliminationTest_StoreFieldAndLoadField_Test_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTest_StoreFieldAndLoadField_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTest_StoreFieldAndLoadField_Test_vtable {
        destroy: LoadEliminationTest_StoreFieldAndLoadField_Test::dtor,
        delete: |p0| unsafe {
            LoadEliminationTest_StoreFieldAndLoadField_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoadEliminationTest_StoreFieldAndLoadField_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoadEliminationTest_StoreFieldAndLoadField_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadEliminationTest::ctor(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LoadEliminationTest_StoreFieldAndLoadField_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let value = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            kTaggedSize,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kNoWriteBarrier,
            std::ptr::null::<i8>(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        let mut load_elimination = LoadElimination::new(
            editor as *mut AdvancedReducer_Editor,
            GraphTest::broker(this as *mut GraphTest),
            LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _load_elimination = rt::guard(&raw mut load_elimination);
        LoadElimination::Reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::StoreField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
                true,
            ),
            object,
            value,
            effect,
            control,
        );
        let store = effect;
        LoadElimination::Reduce(&raw mut load_elimination, store);
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            control,
        );
        let load = effect;
        {
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_5, Matcher<*mut Node>);
            rt::temp!(t_1, MockSpec<tuple_Matcher_Node_ptr_c7d4>);
            MockAdvancedReducerEditor::gmock_ReplaceWithValue(
                t_1.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), load);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), value);
                    t_3.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_4.p(), store);
                    t_4.live()
                },
                {
                    <Matcher<*mut Node>>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                        t_5.p(),
                        unused__.p(),
                    );
                    t_5.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_c7d4>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_4cb73(
                MockSpec::<tuple_Matcher_Node_ptr_c7d4>::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                170,
                c"editor".as_ptr(),
                c"ReplaceWithValue(load, value, store, _)".as_ptr(),
            );
        }
        let r = LoadElimination::Reduce(&raw mut load_elimination, load);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        172,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"value".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const value,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static LoadEliminationTest_StoreFieldAndLoadField_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoadEliminationTest_StoreFieldAndLoadField_Test_test_info_() {
    *LoadEliminationTest_StoreFieldAndLoadField_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fb52);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StoreFieldAndLoadField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            GetTypeId_LoadEliminationTest(),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                150,
            ),
            unique_ptr_fb52::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoadEliminationTest_StoreFieldAndLoadField_Test>>(
                    TestFactoryImpl::<LoadEliminationTest_StoreFieldAndLoadField_Test>::internal_new_3640f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTest_StoreFieldAndLoadField_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoadEliminationTest::dtor(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_StoreFieldAndKillFields_Test {
    pub base: LoadEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_StoreFieldAndKillFields_Test_vtable {
    pub destroy: unsafe fn(*mut LoadEliminationTest_StoreFieldAndKillFields_Test),
    pub delete: unsafe fn(*mut LoadEliminationTest_StoreFieldAndKillFields_Test),
    pub SetUp: unsafe fn(*mut LoadEliminationTest_StoreFieldAndKillFields_Test),
    pub TearDown: unsafe fn(*mut LoadEliminationTest_StoreFieldAndKillFields_Test),
    pub TestBody: unsafe fn(*mut LoadEliminationTest_StoreFieldAndKillFields_Test),
    pub Setup:
        unsafe fn(*mut LoadEliminationTest_StoreFieldAndKillFields_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoadEliminationTest_StoreFieldAndKillFields_Test_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTest_StoreFieldAndKillFields_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTest_StoreFieldAndKillFields_Test_vtable {
        destroy: LoadEliminationTest_StoreFieldAndKillFields_Test::dtor,
        delete: |p0| unsafe {
            LoadEliminationTest_StoreFieldAndKillFields_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoadEliminationTest_StoreFieldAndKillFields_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoadEliminationTest_StoreFieldAndKillFields_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadEliminationTest::ctor(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LoadEliminationTest_StoreFieldAndKillFields_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let value = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        rt::local!(access1, FieldAccess);
        FieldAccess::ctor(
            access1,
            kTaggedBase,
            kTaggedSize,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kNoWriteBarrier,
            std::ptr::null::<i8>(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        // Offset that out of field cache size.
        rt::local!(access2, FieldAccess);
        FieldAccess::ctor(
            access2,
            kTaggedBase,
            2048 * kTaggedSize,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kNoWriteBarrier,
            std::ptr::null::<i8>(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        let mut load_elimination = LoadElimination::new(
            editor as *mut AdvancedReducer_Editor,
            GraphTest::broker(this as *mut GraphTest),
            LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _load_elimination = rt::guard(&raw mut load_elimination);
        LoadElimination::Reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::StoreField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access1,
                true,
            ),
            object,
            value,
            effect,
            control,
        );
        let store1 = effect;
        LoadElimination::Reduce(&raw mut load_elimination, store1);
        // Invalidate caches of object.
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::StoreField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access2,
                true,
            ),
            object,
            value,
            effect,
            control,
        );
        let store2 = effect;
        LoadElimination::Reduce(&raw mut load_elimination, store2);
        let store3 = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::StoreField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access1,
                true,
            ),
            object,
            value,
            effect,
            control,
        );
        let r = LoadElimination::Reduce(&raw mut load_elimination, store3);
        // store3 shall not be replaced, since caches were invalidated.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"store3".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const store3,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static LoadEliminationTest_StoreFieldAndKillFields_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoadEliminationTest_StoreFieldAndKillFields_Test_test_info_() {
    *LoadEliminationTest_StoreFieldAndKillFields_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff81);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StoreFieldAndKillFields".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    176,
                );
                t_2.live()
            },
            GetTypeId_LoadEliminationTest(),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                176,
            ),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                176,
            ),
            unique_ptr_ff81::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoadEliminationTest_StoreFieldAndKillFields_Test>>(
                    TestFactoryImpl::<LoadEliminationTest_StoreFieldAndKillFields_Test>::internal_new_e475b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTest_StoreFieldAndKillFields_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoadEliminationTest::dtor(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test {
    pub base: LoadEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test_vtable {
    pub destroy: unsafe fn(*mut LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test),
    pub delete: unsafe fn(*mut LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test),
    pub SetUp: unsafe fn(*mut LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test),
    pub TearDown: unsafe fn(*mut LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test),
    pub TestBody: unsafe fn(*mut LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test),
    pub Setup: unsafe fn(
        *mut LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test_vtable {
        destroy: LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test::dtor,
        delete: |p0| unsafe {
            LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadEliminationTest::ctor(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let value = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
        let index = GraphTest::Parameter_Type(this as *mut GraphTest, Type::UnsignedSmall(), 2);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            kTaggedSize,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kNoWriteBarrier,
            std::ptr::null::<i8>(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        let mut load_elimination = LoadElimination::new(
            editor as *mut AdvancedReducer_Editor,
            GraphTest::broker(this as *mut GraphTest),
            LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _load_elimination = rt::guard(&raw mut load_elimination);
        LoadElimination::Reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::StoreField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
                true,
            ),
            object,
            value,
            effect,
            control,
        );
        let store1 = effect;
        LoadElimination::Reduce(&raw mut load_elimination, store1);
        effect = TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::StoreElement(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &AccessBuilder::ForFixedArrayElement(),
            ),
            object,
            index,
            object,
            effect,
            control,
        );
        let store2 = effect;
        LoadElimination::Reduce(&raw mut load_elimination, store2);
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            control,
        );
        let load = effect;
        {
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_5, Matcher<*mut Node>);
            rt::temp!(t_1, MockSpec<tuple_Matcher_Node_ptr_c7d4>);
            MockAdvancedReducerEditor::gmock_ReplaceWithValue(
                t_1.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), load);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), value);
                    t_3.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_4.p(), store2);
                    t_4.live()
                },
                {
                    <Matcher<*mut Node>>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                        t_5.p(),
                        unused__.p(),
                    );
                    t_5.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_c7d4>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_4cb73(
                MockSpec::<tuple_Matcher_Node_ptr_c7d4>::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                242,
                c"editor".as_ptr(),
                c"ReplaceWithValue(load, value, store2, _)".as_ptr(),
            );
        }
        let r = LoadElimination::Reduce(&raw mut load_elimination, load);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        244,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"value".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const value,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        245,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test_test_info_() {
    *LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8cac);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StoreFieldAndStoreElementAndLoadField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    216,
                );
                t_2.live()
            },
            GetTypeId_LoadEliminationTest(),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                216,
            ),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                216,
            ),
            unique_ptr_8cac::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test>,
                >(TestFactoryImpl::<
                    LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test,
                >::internal_new_9d6c5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTest_StoreFieldAndStoreElementAndLoadField_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoadEliminationTest::dtor(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test {
    pub base: LoadEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test_vtable {
    pub destroy: unsafe fn(*mut LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test),
    pub delete: unsafe fn(*mut LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test),
    pub SetUp: unsafe fn(*mut LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test),
    pub TearDown: unsafe fn(*mut LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test),
    pub TestBody: unsafe fn(*mut LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test),
    pub Setup: unsafe fn(
        *mut LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test_vtable {
        destroy: LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test::dtor,
        delete: |p0| unsafe {
            LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadEliminationTest::ctor(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let index = GraphTest::Parameter_Type(this as *mut GraphTest, Type::UnsignedSmall(), 1);
        let check = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Boolean(), 2);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let mut control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let access = ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            kTaggedSize,
            Type::Any(),
            MachineType::AnyTagged(),
            kNoWriteBarrier,
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        let mut load_elimination = LoadElimination::new(
            editor as *mut AdvancedReducer_Editor,
            GraphTest::broker(this as *mut GraphTest),
            LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _load_elimination = rt::guard(&raw mut load_elimination);
        LoadElimination::Reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            check,
            control,
        );
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let etrue = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadElement(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            effect,
            if_true,
        );
        LoadElimination::Reduce(&raw mut load_elimination, etrue);
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let efalse = effect;
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true,
            if_false,
        );
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::EffectPhi(GraphTest::common(this as *mut GraphTest), 2),
            etrue,
            efalse,
            control,
        );
        LoadElimination::Reduce(&raw mut load_elimination, effect);
        let load = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadElement(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            effect,
            control,
        );
        let r = LoadElimination::Reduce(&raw mut load_elimination, load);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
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
                            __data_: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        279,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const load,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        280,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test_test_info_() {
    *LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f2bc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoadElementOnTrueBranchOfDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    248,
                );
                t_2.live()
            },
            GetTypeId_LoadEliminationTest(),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                248,
            ),
            unique_ptr_f2bc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test>,
                >(TestFactoryImpl::<
                    LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test,
                >::internal_new_98a0f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTest_LoadElementOnTrueBranchOfDiamond_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoadEliminationTest::dtor(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test {
    pub base: LoadEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test_vtable {
    pub destroy: unsafe fn(*mut LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test),
    pub delete: unsafe fn(*mut LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test),
    pub SetUp: unsafe fn(*mut LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test),
    pub TearDown: unsafe fn(*mut LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test),
    pub TestBody: unsafe fn(*mut LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test),
    pub Setup: unsafe fn(
        *mut LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test_vtable {
        destroy: LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test::dtor,
        delete: |p0| unsafe {
            LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadEliminationTest::ctor(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let index = GraphTest::Parameter_Type(this as *mut GraphTest, Type::UnsignedSmall(), 1);
        let check = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Boolean(), 2);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let mut control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let access = ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            kTaggedSize,
            Type::Any(),
            MachineType::AnyTagged(),
            kNoWriteBarrier,
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        let mut load_elimination = LoadElimination::new(
            editor as *mut AdvancedReducer_Editor,
            GraphTest::broker(this as *mut GraphTest),
            LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _load_elimination = rt::guard(&raw mut load_elimination);
        LoadElimination::Reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            check,
            control,
        );
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let etrue = effect;
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let efalse = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadElement(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            effect,
            if_false,
        );
        LoadElimination::Reduce(&raw mut load_elimination, efalse);
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true,
            if_false,
        );
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::EffectPhi(GraphTest::common(this as *mut GraphTest), 2),
            etrue,
            efalse,
            control,
        );
        LoadElimination::Reduce(&raw mut load_elimination, effect);
        let load = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadElement(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            effect,
            control,
        );
        let r = LoadElimination::Reduce(&raw mut load_elimination, load);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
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
                            __data_: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        314,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const load,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        315,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test_test_info_() {
    *LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_473c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoadElementOnFalseBranchOfDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    283,
                );
                t_2.live()
            },
            GetTypeId_LoadEliminationTest(),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                283,
            ),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                283,
            ),
            unique_ptr_473c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test>,
                >(TestFactoryImpl::<
                    LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test,
                >::internal_new_97fc9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTest_LoadElementOnFalseBranchOfDiamond_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoadEliminationTest::dtor(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test {
    pub base: LoadEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test_vtable {
    pub destroy: unsafe fn(*mut LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test),
    pub delete: unsafe fn(*mut LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test),
    pub SetUp: unsafe fn(*mut LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test),
    pub TearDown: unsafe fn(*mut LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test),
    pub TestBody: unsafe fn(*mut LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test),
    pub Setup: unsafe fn(
        *mut LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test_vtable {
        destroy: LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test::dtor,
        delete: |p0| unsafe {
            LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadEliminationTest::ctor(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let check = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Boolean(), 1);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let mut control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            kTaggedSize,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kNoWriteBarrier,
            std::ptr::null::<i8>(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        let mut load_elimination = LoadElimination::new(
            editor as *mut AdvancedReducer_Editor,
            GraphTest::broker(this as *mut GraphTest),
            LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _load_elimination = rt::guard(&raw mut load_elimination);
        LoadElimination::Reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            check,
            control,
        );
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let etrue = effect;
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let efalse = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            if_false,
        );
        LoadElimination::Reduce(&raw mut load_elimination, efalse);
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true,
            if_false,
        );
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::EffectPhi(GraphTest::common(this as *mut GraphTest), 2),
            etrue,
            efalse,
            control,
        );
        LoadElimination::Reduce(&raw mut load_elimination, effect);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            control,
        );
        let r = LoadElimination::Reduce(&raw mut load_elimination, load);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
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
                            __data_: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        350,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const load,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        351,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test_test_info_() {
    *LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_df56_bdf56);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoadFieldOnFalseBranchOfDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    318,
                );
                t_2.live()
            },
            GetTypeId_LoadEliminationTest(),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                318,
            ),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                318,
            ),
            __Cr_unique_ptr_df56_bdf56::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test>>(
                    TestFactoryImpl::<LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test>::internal_new_e4c3d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTest_LoadFieldOnFalseBranchOfDiamond_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoadEliminationTest::dtor(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test {
    pub base: LoadEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test_vtable {
    pub destroy: unsafe fn(*mut LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test),
    pub delete: unsafe fn(*mut LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test),
    pub SetUp: unsafe fn(*mut LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test),
    pub TearDown: unsafe fn(*mut LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test),
    pub TestBody: unsafe fn(*mut LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test),
    pub Setup: unsafe fn(
        *mut LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test_vtable {
        destroy: LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test::dtor,
        delete: |p0| unsafe {
            LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadEliminationTest::ctor(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let check = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Boolean(), 1);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let mut control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            kTaggedSize,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kNoWriteBarrier,
            std::ptr::null::<i8>(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        let mut load_elimination = LoadElimination::new(
            editor as *mut AdvancedReducer_Editor,
            GraphTest::broker(this as *mut GraphTest),
            LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _load_elimination = rt::guard(&raw mut load_elimination);
        LoadElimination::Reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            check,
            control,
        );
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let etrue = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            if_true,
        );
        LoadElimination::Reduce(&raw mut load_elimination, etrue);
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let efalse = effect;
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true,
            if_false,
        );
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::EffectPhi(GraphTest::common(this as *mut GraphTest), 2),
            etrue,
            efalse,
            control,
        );
        LoadElimination::Reduce(&raw mut load_elimination, effect);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            control,
        );
        let r = LoadElimination::Reduce(&raw mut load_elimination, load);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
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
                            __data_: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        386,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const load,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        387,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test_test_info_() {
    *LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff2c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoadFieldOnTrueBranchOfDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    354,
                );
                t_2.live()
            },
            GetTypeId_LoadEliminationTest(),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                354,
            ),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                354,
            ),
            unique_ptr_ff2c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test>>(
                    TestFactoryImpl::<LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test>::internal_new_e1683(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTest_LoadFieldOnTrueBranchOfDiamond_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoadEliminationTest::dtor(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_LoadFieldWithTypeMismatch_Test {
    pub base: LoadEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_LoadFieldWithTypeMismatch_Test_vtable {
    pub destroy: unsafe fn(*mut LoadEliminationTest_LoadFieldWithTypeMismatch_Test),
    pub delete: unsafe fn(*mut LoadEliminationTest_LoadFieldWithTypeMismatch_Test),
    pub SetUp: unsafe fn(*mut LoadEliminationTest_LoadFieldWithTypeMismatch_Test),
    pub TearDown: unsafe fn(*mut LoadEliminationTest_LoadFieldWithTypeMismatch_Test),
    pub TestBody: unsafe fn(*mut LoadEliminationTest_LoadFieldWithTypeMismatch_Test),
    pub Setup:
        unsafe fn(*mut LoadEliminationTest_LoadFieldWithTypeMismatch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoadEliminationTest_LoadFieldWithTypeMismatch_Test_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTest_LoadFieldWithTypeMismatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTest_LoadFieldWithTypeMismatch_Test_vtable {
        destroy: LoadEliminationTest_LoadFieldWithTypeMismatch_Test::dtor,
        delete: |p0| unsafe {
            LoadEliminationTest_LoadFieldWithTypeMismatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoadEliminationTest_LoadFieldWithTypeMismatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoadEliminationTest_LoadFieldWithTypeMismatch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadEliminationTest::ctor(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LoadEliminationTest_LoadFieldWithTypeMismatch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let value = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Signed32(), 1);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            kTaggedSize,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Unsigned31(),
            MachineType::AnyTagged(),
            kNoWriteBarrier,
            std::ptr::null::<i8>(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        let mut load_elimination = LoadElimination::new(
            editor as *mut AdvancedReducer_Editor,
            GraphTest::broker(this as *mut GraphTest),
            LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _load_elimination = rt::guard(&raw mut load_elimination);
        LoadElimination::Reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::StoreField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
                true,
            ),
            object,
            value,
            effect,
            control,
        );
        LoadElimination::Reduce(&raw mut load_elimination, effect);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            control,
        );
        {
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_5, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_6, Matcher<*mut Node>);
            rt::temp!(t_7, Matcher<*mut Node>);
            rt::temp!(t_1, MockSpec<tuple_Matcher_Node_ptr_c7d4>);
            MockAdvancedReducerEditor::gmock_ReplaceWithValue(
                t_1.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), load);
                    t_2.live()
                },
                {
                    IsTypeGuard(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_4.p(), value);
                            t_4.live()
                        },
                        {
                            <Matcher<*mut Node>>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                                t_5.p(),
                                unused__.p(),
                            );
                            t_5.live()
                        },
                    );
                    t_3.live()
                },
                {
                    <Matcher<*mut Node>>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                        t_6.p(),
                        unused__.p(),
                    );
                    t_6.live()
                },
                {
                    <Matcher<*mut Node>>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                        t_7.p(),
                        unused__.p(),
                    );
                    t_7.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_c7d4>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_4cb73(
                MockSpec::<tuple_Matcher_Node_ptr_c7d4>::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                411,
                c"editor".as_ptr(),
                c"ReplaceWithValue(load, IsTypeGuard(value, _), _, _)".as_ptr(),
            );
        }
        let r = LoadElimination::Reduce(&raw mut load_elimination, load);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        413,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_15, Matcher<*mut Node>);
                rt::temp!(t_16, Matcher<*mut Node>);
                rt::temp!(t_14, Matcher<*mut Node>);
                rt::temp!(t_13, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_13.p(), {
                    IsTypeGuard(
                        t_14.p(),
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_15.p(), value);
                            t_15.live()
                        },
                        {
                            <Matcher<*mut Node>>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                                t_16.p(),
                                unused__.p(),
                            );
                            t_16.live()
                        },
                    );
                    t_14.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_13.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        414,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }
}

pub static LoadEliminationTest_LoadFieldWithTypeMismatch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoadEliminationTest_LoadFieldWithTypeMismatch_Test_test_info_() {
    *LoadEliminationTest_LoadFieldWithTypeMismatch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_44f6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoadFieldWithTypeMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    390,
                );
                t_2.live()
            },
            GetTypeId_LoadEliminationTest(),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                390,
            ),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                390,
            ),
            unique_ptr_44f6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoadEliminationTest_LoadFieldWithTypeMismatch_Test>>(
                    TestFactoryImpl::<LoadEliminationTest_LoadFieldWithTypeMismatch_Test>::internal_new_69401(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTest_LoadFieldWithTypeMismatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoadEliminationTest::dtor(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_LoadElementWithTypeMismatch_Test {
    pub base: LoadEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_LoadElementWithTypeMismatch_Test_vtable {
    pub destroy: unsafe fn(*mut LoadEliminationTest_LoadElementWithTypeMismatch_Test),
    pub delete: unsafe fn(*mut LoadEliminationTest_LoadElementWithTypeMismatch_Test),
    pub SetUp: unsafe fn(*mut LoadEliminationTest_LoadElementWithTypeMismatch_Test),
    pub TearDown: unsafe fn(*mut LoadEliminationTest_LoadElementWithTypeMismatch_Test),
    pub TestBody: unsafe fn(*mut LoadEliminationTest_LoadElementWithTypeMismatch_Test),
    pub Setup:
        unsafe fn(*mut LoadEliminationTest_LoadElementWithTypeMismatch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoadEliminationTest_LoadElementWithTypeMismatch_Test_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTest_LoadElementWithTypeMismatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTest_LoadElementWithTypeMismatch_Test_vtable {
        destroy: LoadEliminationTest_LoadElementWithTypeMismatch_Test::dtor,
        delete: |p0| unsafe {
            LoadEliminationTest_LoadElementWithTypeMismatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoadEliminationTest_LoadElementWithTypeMismatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoadEliminationTest_LoadElementWithTypeMismatch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadEliminationTest::ctor(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LoadEliminationTest_LoadElementWithTypeMismatch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let index = GraphTest::Parameter_Type(this as *mut GraphTest, Type::UnsignedSmall(), 1);
        let value = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Signed32(), 2);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let access = ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            kTaggedSize,
            Type::Unsigned31(),
            MachineType::AnyTagged(),
            kNoWriteBarrier,
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        let mut load_elimination = LoadElimination::new(
            editor as *mut AdvancedReducer_Editor,
            GraphTest::broker(this as *mut GraphTest),
            LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _load_elimination = rt::guard(&raw mut load_elimination);
        LoadElimination::Reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::StoreElement(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            value,
            effect,
            control,
        );
        LoadElimination::Reduce(&raw mut load_elimination, effect);
        let load = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadElement(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            effect,
            control,
        );
        let r = LoadElimination::Reduce(&raw mut load_elimination, load);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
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
                            __data_: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        438,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const load,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        439,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LoadEliminationTest_LoadElementWithTypeMismatch_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LoadEliminationTest_LoadElementWithTypeMismatch_Test_test_info_() {
    *LoadEliminationTest_LoadElementWithTypeMismatch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3a9b_23a9b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoadElementWithTypeMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    417,
                );
                t_2.live()
            },
            GetTypeId_LoadEliminationTest(),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                417,
            ),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                417,
            ),
            __Cr_unique_ptr_3a9b_23a9b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoadEliminationTest_LoadElementWithTypeMismatch_Test>>(
                    TestFactoryImpl::<LoadEliminationTest_LoadElementWithTypeMismatch_Test>::internal_new_45946(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTest_LoadElementWithTypeMismatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoadEliminationTest::dtor(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_AliasAnalysisForFinishRegion_Test {
    pub base: LoadEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest_AliasAnalysisForFinishRegion_Test_vtable {
    pub destroy: unsafe fn(*mut LoadEliminationTest_AliasAnalysisForFinishRegion_Test),
    pub delete: unsafe fn(*mut LoadEliminationTest_AliasAnalysisForFinishRegion_Test),
    pub SetUp: unsafe fn(*mut LoadEliminationTest_AliasAnalysisForFinishRegion_Test),
    pub TearDown: unsafe fn(*mut LoadEliminationTest_AliasAnalysisForFinishRegion_Test),
    pub TestBody: unsafe fn(*mut LoadEliminationTest_AliasAnalysisForFinishRegion_Test),
    pub Setup: unsafe fn(
        *mut LoadEliminationTest_AliasAnalysisForFinishRegion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoadEliminationTest_AliasAnalysisForFinishRegion_Test_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTest_AliasAnalysisForFinishRegion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTest_AliasAnalysisForFinishRegion_Test_vtable {
        destroy: LoadEliminationTest_AliasAnalysisForFinishRegion_Test::dtor,
        delete: |p0| unsafe {
            LoadEliminationTest_AliasAnalysisForFinishRegion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoadEliminationTest_AliasAnalysisForFinishRegion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoadEliminationTest_AliasAnalysisForFinishRegion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadEliminationTest::ctor(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LoadEliminationTest_AliasAnalysisForFinishRegion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let value0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Signed32(), 0);
        let value1 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Signed32(), 1);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            kTaggedSize,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Signed32(),
            MachineType::AnyTagged(),
            kNoWriteBarrier,
            std::ptr::null::<i8>(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        let mut load_elimination = LoadElimination::new(
            editor as *mut AdvancedReducer_Editor,
            GraphTest::broker(this as *mut GraphTest),
            LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _load_elimination = rt::guard(&raw mut load_elimination);
        LoadElimination::Reduce(&raw mut load_elimination, effect);
        effect = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::BeginRegion(
                GraphTest::common(this as *mut GraphTest),
                region_observability::kNotObservable,
            ),
            effect,
        );
        LoadElimination::Reduce(&raw mut load_elimination, effect);
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::Allocate(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                Type::Any(),
                allocation_type::kYoung,
            ),
            JSGraph::ConstantNoHole(LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest), 16.0),
            effect,
            control,
        );
        let object0 = effect;
        LoadElimination::Reduce(&raw mut load_elimination, effect);
        effect = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::FinishRegion(GraphTest::common(this as *mut GraphTest)),
            object0,
            effect,
        );
        let region0 = effect;
        LoadElimination::Reduce(&raw mut load_elimination, effect);
        effect = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::BeginRegion(
                GraphTest::common(this as *mut GraphTest),
                region_observability::kNotObservable,
            ),
            effect,
        );
        LoadElimination::Reduce(&raw mut load_elimination, effect);
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::Allocate(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                Type::Any(),
                allocation_type::kYoung,
            ),
            JSGraph::ConstantNoHole(LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest), 16.0),
            effect,
            control,
        );
        let object1 = effect;
        LoadElimination::Reduce(&raw mut load_elimination, effect);
        effect = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::FinishRegion(GraphTest::common(this as *mut GraphTest)),
            object1,
            effect,
        );
        let region1 = effect;
        LoadElimination::Reduce(&raw mut load_elimination, effect);
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::StoreField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
                true,
            ),
            region0,
            value0,
            effect,
            control,
        );
        LoadElimination::Reduce(&raw mut load_elimination, effect);
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::StoreField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
                true,
            ),
            region1,
            value1,
            effect,
            control,
        );
        LoadElimination::Reduce(&raw mut load_elimination, effect);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::LoadField(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            region0,
            effect,
            control,
        );
        {
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_5, Matcher<*mut Node>);
            rt::temp!(t_1, MockSpec<tuple_Matcher_Node_ptr_c7d4>);
            MockAdvancedReducerEditor::gmock_ReplaceWithValue(
                t_1.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), load);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), value0);
                    t_3.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_4.p(), effect);
                    t_4.live()
                },
                {
                    <Matcher<*mut Node>>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                        t_5.p(),
                        unused__.p(),
                    );
                    t_5.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_c7d4>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_4cb73(
                MockSpec::<tuple_Matcher_Node_ptr_c7d4>::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                493,
                c"editor".as_ptr(),
                c"ReplaceWithValue(load, value0, effect, _)".as_ptr(),
            );
        }
        let r = LoadElimination::Reduce(&raw mut load_elimination, load);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        495,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"value0".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const value0,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        496,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static LoadEliminationTest_AliasAnalysisForFinishRegion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LoadEliminationTest_AliasAnalysisForFinishRegion_Test_test_info_() {
    *LoadEliminationTest_AliasAnalysisForFinishRegion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_014e_5014e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AliasAnalysisForFinishRegion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    442,
                );
                t_2.live()
            },
            GetTypeId_LoadEliminationTest(),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                442,
            ),
            SuiteApiResolver::<LoadEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                442,
            ),
            __Cr_unique_ptr_014e_5014e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoadEliminationTest_AliasAnalysisForFinishRegion_Test>>(
                    TestFactoryImpl::<LoadEliminationTest_AliasAnalysisForFinishRegion_Test>::internal_new_bc921(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTest_AliasAnalysisForFinishRegion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoadEliminationTest::dtor(this as *mut LoadEliminationTest); }
}
