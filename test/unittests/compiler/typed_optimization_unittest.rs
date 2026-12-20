// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/typed-optimization-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_1dfa, unique_ptr_3d02, unique_ptr_4238, unique_ptr_4c7c, unique_ptr_7478,
    unique_ptr_c1d4, unique_ptr_ca40, unique_ptr_e8ae, unique_ptr_f5ab,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::graph_reducer::{AdvancedReducer_Editor, GraphReducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::typed_optimization::TypedOptimization;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::string::InternalizedString;
use crate::test_::unittests::compiler::graph_unittest::{GraphTest, TypedGraphTest};
use crate::test_::unittests::compiler::node_test_utils::{
    IsBooleanNot, IsHeapConstant, IsNumberConstant, IsNumberEqual, IsNumberToBoolean, IsObjectIsUndetectable,
    IsReferenceEqual,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::MakePredicateFormatterFromMatcher_Matcher_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TypedOptimizationTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, TestWithNativeContextAndZone, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, internal_MakePredicateFormatterFromMatcher_T_1737_827cb,
};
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
pub struct TypedOptimizationTest {
    pub base: TypedGraphTest,
    pub simplified_: SimplifiedOperatorBuilder,
    pub deps_: CompilationDependencies,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_vtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTest),
    pub delete: unsafe fn(*mut TypedOptimizationTest),
    pub SetUp: unsafe fn(*mut TypedOptimizationTest),
    pub TearDown: unsafe fn(*mut TypedOptimizationTest),
    pub TestBody: unsafe fn(*mut TypedOptimizationTest),
    pub Setup: unsafe fn(*mut TypedOptimizationTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedOptimizationTest_VTABLE: rt::Const<(rt::VTable<TypedOptimizationTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedOptimizationTest_vtable {
            destroy: TypedOptimizationTest::dtor,
            delete: |p0| unsafe {
                TypedOptimizationTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypedOptimizationTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedGraphTest::ctor(this as *mut TypedGraphTest, 3);
        *(this as *mut *const rt::Table) = &raw const TypedOptimizationTest_VTABLE.0.0.slots as *const rt::Table;
        SimplifiedOperatorBuilder::ctor(
            &raw mut (*this).simplified_,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        CompilationDependencies::ctor(
            &raw mut (*this).deps_,
            GraphTest::broker(this as *mut GraphTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TypedOptimizationTest_VTABLE.0.0.slots as *const rt::Table;
        CompilationDependencies::dtor(&raw mut (*this).deps_);
        TypedGraphTest::dtor(this as *mut TypedGraphTest);
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(machine, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        rt::local!(javascript, JSOperatorBuilder);
        JSOperatorBuilder::ctor(
            javascript,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        rt::local!(jsgraph, JSGraph);
        JSGraph::ctor(
            jsgraph,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            javascript,
            Self::simplified(this),
            machine,
        );
        let _jsgraph = rt::guard(jsgraph);
        rt::local!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
            GraphTest::broker(this as *mut GraphTest),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        rt::local!(reducer, TypedOptimization);
        TypedOptimization::ctor(
            reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            &raw mut (*this).deps_,
            jsgraph,
            GraphTest::broker(this as *mut GraphTest),
        );
        let _reducer = rt::guard(reducer);
        TypedOptimization::Reduce(reducer, node)
    }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified_ }
}

// -----------------------------------------------------------------------------
// ToBoolean

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ToBooleanWithBoolean_Test {
    pub base: TypedOptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ToBooleanWithBoolean_Test_vtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithBoolean_Test),
    pub delete: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithBoolean_Test),
    pub SetUp: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithBoolean_Test),
    pub TearDown: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithBoolean_Test),
    pub TestBody: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithBoolean_Test),
    pub Setup:
        unsafe fn(*mut TypedOptimizationTest_ToBooleanWithBoolean_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedOptimizationTest_ToBooleanWithBoolean_Test_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTest_ToBooleanWithBoolean_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTest_ToBooleanWithBoolean_Test_vtable {
        destroy: TypedOptimizationTest_ToBooleanWithBoolean_Test::dtor,
        delete: |p0| unsafe {
            TypedOptimizationTest_ToBooleanWithBoolean_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedOptimizationTest_ToBooleanWithBoolean_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedOptimizationTest_ToBooleanWithBoolean_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Boolean(), 0);
        let r = TypedOptimizationTest::Reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ToBoolean(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                input,
            ),
        );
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
                            __data_: c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        53,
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
                c"input".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const input,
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
                        c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedOptimizationTest::ctor(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const TypedOptimizationTest_ToBooleanWithBoolean_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // ToBoolean
    }
}

pub static TypedOptimizationTest_ToBooleanWithBoolean_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypedOptimizationTest_ToBooleanWithBoolean_Test_test_info_() {
    *TypedOptimizationTest_ToBooleanWithBoolean_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3d02);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToBooleanWithBoolean".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            GetTypeId_TypedOptimizationTest(),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                50,
            ),
            unique_ptr_3d02::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TypedOptimizationTest_ToBooleanWithBoolean_Test>>(
                    TestFactoryImpl::<TypedOptimizationTest_ToBooleanWithBoolean_Test>::internal_new_12c6c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedOptimizationTest_ToBooleanWithBoolean_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedOptimizationTest::dtor(this as *mut TypedOptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ToBooleanWithOrderedNumber_Test {
    pub base: TypedOptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ToBooleanWithOrderedNumber_Test_vtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithOrderedNumber_Test),
    pub delete: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithOrderedNumber_Test),
    pub SetUp: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithOrderedNumber_Test),
    pub TearDown: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithOrderedNumber_Test),
    pub TestBody: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithOrderedNumber_Test),
    pub Setup: unsafe fn(
        *mut TypedOptimizationTest_ToBooleanWithOrderedNumber_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedOptimizationTest_ToBooleanWithOrderedNumber_Test_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTest_ToBooleanWithOrderedNumber_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTest_ToBooleanWithOrderedNumber_Test_vtable {
        destroy: TypedOptimizationTest_ToBooleanWithOrderedNumber_Test::dtor,
        delete: |p0| unsafe {
            TypedOptimizationTest_ToBooleanWithOrderedNumber_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedOptimizationTest_ToBooleanWithOrderedNumber_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedOptimizationTest_ToBooleanWithOrderedNumber_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(this as *mut GraphTest, Type::OrderedNumber(), 0);
        let r = TypedOptimizationTest::Reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ToBoolean(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                input,
            ),
        );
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
                            __data_: c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        60,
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
            {
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_10, Matcher<f64>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsBooleanNot(t_6.p(), {
                        IsNumberEqual(
                            t_7.p(),
                            {
                                <Matcher<*mut Node>>::ctor_Node_ptr(t_8.p(), input);
                                t_8.live()
                            },
                            {
                                IsNumberConstant(t_9.p(), {
                                    <Matcher<f64>>::ctor_f64(t_10.p(), 0.0);
                                    t_10.live()
                                });
                                t_9.live()
                            },
                        );
                        t_7.live()
                    });
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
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
                        c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedOptimizationTest::ctor(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const TypedOptimizationTest_ToBooleanWithOrderedNumber_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypedOptimizationTest_ToBooleanWithOrderedNumber_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TypedOptimizationTest_ToBooleanWithOrderedNumber_Test_test_info_() {
    *TypedOptimizationTest_ToBooleanWithOrderedNumber_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1dfa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToBooleanWithOrderedNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            GetTypeId_TypedOptimizationTest(),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                57,
            ),
            unique_ptr_1dfa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TypedOptimizationTest_ToBooleanWithOrderedNumber_Test>>(
                    TestFactoryImpl::<TypedOptimizationTest_ToBooleanWithOrderedNumber_Test>::internal_new_545b8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedOptimizationTest_ToBooleanWithOrderedNumber_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedOptimizationTest::dtor(this as *mut TypedOptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ToBooleanWithNumber_Test {
    pub base: TypedOptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ToBooleanWithNumber_Test_vtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithNumber_Test),
    pub delete: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithNumber_Test),
    pub SetUp: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithNumber_Test),
    pub TearDown: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithNumber_Test),
    pub TestBody: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithNumber_Test),
    pub Setup:
        unsafe fn(*mut TypedOptimizationTest_ToBooleanWithNumber_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedOptimizationTest_ToBooleanWithNumber_Test_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTest_ToBooleanWithNumber_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTest_ToBooleanWithNumber_Test_vtable {
        destroy: TypedOptimizationTest_ToBooleanWithNumber_Test::dtor,
        delete: |p0| unsafe {
            TypedOptimizationTest_ToBooleanWithNumber_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedOptimizationTest_ToBooleanWithNumber_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedOptimizationTest_ToBooleanWithNumber_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Number(), 0);
        let r = TypedOptimizationTest::Reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ToBoolean(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                input,
            ),
        );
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
                            __data_: c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        68,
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
            {
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsNumberToBoolean(t_6.p(), {
                        <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), input);
                        t_7.live()
                    });
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedOptimizationTest::ctor(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const TypedOptimizationTest_ToBooleanWithNumber_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypedOptimizationTest_ToBooleanWithNumber_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypedOptimizationTest_ToBooleanWithNumber_Test_test_info_() {
    *TypedOptimizationTest_ToBooleanWithNumber_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4238);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToBooleanWithNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    65,
                );
                t_2.live()
            },
            GetTypeId_TypedOptimizationTest(),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                65,
            ),
            unique_ptr_4238::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TypedOptimizationTest_ToBooleanWithNumber_Test>>(
                    TestFactoryImpl::<TypedOptimizationTest_ToBooleanWithNumber_Test>::internal_new_5bc34(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedOptimizationTest_ToBooleanWithNumber_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedOptimizationTest::dtor(this as *mut TypedOptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test {
    pub base: TypedOptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test_vtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test),
    pub delete: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test),
    pub SetUp: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test),
    pub TearDown: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test),
    pub TestBody: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test),
    pub Setup: unsafe fn(
        *mut TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test_vtable {
        destroy: TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test::dtor,
        delete: |p0| unsafe {
            TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(this as *mut GraphTest, Type::DetectableReceiverOrNull(), 0);
        let r = TypedOptimizationTest::Reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ToBoolean(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                input,
            ),
        );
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
                            __data_: c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        75,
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
            {
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsBooleanNot(t_6.p(), {
                        IsReferenceEqual(
                            t_7.p(),
                            {
                                <Matcher<*mut Node>>::ctor_Node_ptr(t_8.p(), input);
                                t_8.live()
                            },
                            {
                                GraphTest::IsNullConstant(t_9.p(), this as *mut GraphTest);
                                t_9.live()
                            },
                        );
                        t_7.live()
                    });
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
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
                        c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedOptimizationTest::ctor(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test_test_info_() {
    *TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c1d4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToBooleanWithDetectableReceiverOrNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    72,
                );
                t_2.live()
            },
            GetTypeId_TypedOptimizationTest(),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                72,
            ),
            unique_ptr_c1d4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test>,
                >(TestFactoryImpl::<
                    TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test,
                >::internal_new_1fa94());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedOptimizationTest_ToBooleanWithDetectableReceiverOrNull_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedOptimizationTest::dtor(this as *mut TypedOptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test {
    pub base: TypedOptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test_vtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test),
    pub delete: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test),
    pub SetUp: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test),
    pub TearDown: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test),
    pub TestBody: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test),
    pub Setup: unsafe fn(
        *mut TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test_vtable {
        destroy: TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test::dtor,
        delete: |p0| unsafe {
            TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(this as *mut GraphTest, Type::ReceiverOrNullOrUndefined(), 0);
        let r = TypedOptimizationTest::Reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ToBoolean(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                input,
            ),
        );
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
                            __data_: c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        83,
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
            {
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsBooleanNot(t_6.p(), {
                        IsObjectIsUndetectable(t_7.p(), {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_8.p(), input);
                            t_8.live()
                        });
                        t_7.live()
                    });
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedOptimizationTest::ctor(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test_test_info_() {
    *TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ca40);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToBooleanWithReceiverOrNullOrUndefined".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    80,
                );
                t_2.live()
            },
            GetTypeId_TypedOptimizationTest(),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                80,
            ),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                80,
            ),
            unique_ptr_ca40::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test>,
                >(TestFactoryImpl::<
                    TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test,
                >::internal_new_fe40e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedOptimizationTest_ToBooleanWithReceiverOrNullOrUndefined_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedOptimizationTest::dtor(this as *mut TypedOptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ToBooleanWithString_Test {
    pub base: TypedOptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ToBooleanWithString_Test_vtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithString_Test),
    pub delete: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithString_Test),
    pub SetUp: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithString_Test),
    pub TearDown: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithString_Test),
    pub TestBody: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithString_Test),
    pub Setup:
        unsafe fn(*mut TypedOptimizationTest_ToBooleanWithString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedOptimizationTest_ToBooleanWithString_Test_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTest_ToBooleanWithString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTest_ToBooleanWithString_Test_vtable {
        destroy: TypedOptimizationTest_ToBooleanWithString_Test::dtor,
        delete: |p0| unsafe {
            TypedOptimizationTest_ToBooleanWithString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedOptimizationTest_ToBooleanWithString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedOptimizationTest_ToBooleanWithString_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(this as *mut GraphTest, Type::String_(), 0);
        let r = TypedOptimizationTest::Reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ToBoolean(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                input,
            ),
        );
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
                            __data_: c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        90,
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
            {
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsBooleanNot(t_6.p(), {
                        IsReferenceEqual(
                            t_7.p(),
                            {
                                <Matcher<*mut Node>>::ctor_Node_ptr(t_8.p(), input);
                                t_8.live()
                            },
                            {
                                IsHeapConstant(
                                    t_9.p(),
                                    Handle::<HeapObject>::new_T_172::<InternalizedString>(
                                        FactoryBase::<Factory>::internal_empty_string_2ea47(
                                            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<
                                                WithDefaultPlatformMixin<Test>,
                                            >(
                                                this as *const WithInternalIsolateMixin<
                                                    WithContextMixin<TestWithIsolate>,
                                                >,
                                            ) as *mut FactoryBase<Factory>,
                                        ),
                                    ),
                                );
                                t_9.live()
                            },
                        );
                        t_7.live()
                    });
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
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
                        c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedOptimizationTest::ctor(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const TypedOptimizationTest_ToBooleanWithString_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypedOptimizationTest_ToBooleanWithString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypedOptimizationTest_ToBooleanWithString_Test_test_info_() {
    *TypedOptimizationTest_ToBooleanWithString_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4c7c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToBooleanWithString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    87,
                );
                t_2.live()
            },
            GetTypeId_TypedOptimizationTest(),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                87,
            ),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                87,
            ),
            unique_ptr_4c7c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TypedOptimizationTest_ToBooleanWithString_Test>>(
                    TestFactoryImpl::<TypedOptimizationTest_ToBooleanWithString_Test>::internal_new_7383c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedOptimizationTest_ToBooleanWithString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedOptimizationTest::dtor(this as *mut TypedOptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ToBooleanWithAny_Test {
    pub base: TypedOptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ToBooleanWithAny_Test_vtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithAny_Test),
    pub delete: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithAny_Test),
    pub SetUp: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithAny_Test),
    pub TearDown: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithAny_Test),
    pub TestBody: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithAny_Test),
    pub Setup: unsafe fn(*mut TypedOptimizationTest_ToBooleanWithAny_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedOptimizationTest_ToBooleanWithAny_Test_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTest_ToBooleanWithAny_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTest_ToBooleanWithAny_Test_vtable {
        destroy: TypedOptimizationTest_ToBooleanWithAny_Test::dtor,
        delete: |p0| unsafe {
            TypedOptimizationTest_ToBooleanWithAny_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedOptimizationTest_ToBooleanWithAny_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedOptimizationTest_ToBooleanWithAny_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let r = TypedOptimizationTest::Reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ToBoolean(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                input,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: false,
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
                            __data_: c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        99,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedOptimizationTest::ctor(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const TypedOptimizationTest_ToBooleanWithAny_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypedOptimizationTest_ToBooleanWithAny_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypedOptimizationTest_ToBooleanWithAny_Test_test_info_() {
    *TypedOptimizationTest_ToBooleanWithAny_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7478);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToBooleanWithAny".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    96,
                );
                t_2.live()
            },
            GetTypeId_TypedOptimizationTest(),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                96,
            ),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                96,
            ),
            unique_ptr_7478::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TypedOptimizationTest_ToBooleanWithAny_Test>>(
                    TestFactoryImpl::<TypedOptimizationTest_ToBooleanWithAny_Test>::internal_new_a7a4e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedOptimizationTest_ToBooleanWithAny_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedOptimizationTest::dtor(this as *mut TypedOptimizationTest); }
}

/// -----------------------------------------------------------------------------
/// ReferenceEqual
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test {
    pub base: TypedOptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test_vtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test),
    pub delete: unsafe fn(*mut TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test),
    pub SetUp: unsafe fn(*mut TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test),
    pub TearDown: unsafe fn(*mut TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test),
    pub TestBody: unsafe fn(*mut TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test),
    pub Setup: unsafe fn(
        *mut TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test_vtable {
        destroy: TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test::dtor,
        delete: |p0| unsafe {
            TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let left = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Boolean(), 0);
        let right = GraphTest::TrueConstant(this as *mut GraphTest);
        let r = TypedOptimizationTest::Reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ReferenceEqual(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                left,
                right,
            ),
        );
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
                            __data_: c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        109,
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
            PredicateFormatterFromMatcher::<*mut Node>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_33ad5(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<*mut Node>(left),
                c"r.replacement()".as_ptr(),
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
                        c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedOptimizationTest::ctor(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // ReferenceEqual
    }
}

pub static TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test_test_info_() {
    *TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f5ab);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReferenceEqualWithBooleanTrueConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            GetTypeId_TypedOptimizationTest(),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                104,
            ),
            unique_ptr_f5ab::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test>,
                >(TestFactoryImpl::<
                    TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test,
                >::internal_new_8bcbb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedOptimizationTest_ReferenceEqualWithBooleanTrueConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedOptimizationTest::dtor(this as *mut TypedOptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test {
    pub base: TypedOptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test_vtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test),
    pub delete: unsafe fn(*mut TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test),
    pub SetUp: unsafe fn(*mut TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test),
    pub TearDown: unsafe fn(*mut TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test),
    pub TestBody: unsafe fn(*mut TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test),
    pub Setup: unsafe fn(
        *mut TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test_vtable {
        destroy: TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test::dtor,
        delete: |p0| unsafe {
            TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let left = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Boolean(), 0);
        let right = GraphTest::FalseConstant(this as *mut GraphTest);
        let r = TypedOptimizationTest::Reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ReferenceEqual(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                left,
                right,
            ),
        );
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
                            __data_: c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        118,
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
            {
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsBooleanNot(t_6.p(), {
                        <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), left);
                        t_7.live()
                    });
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedOptimizationTest::ctor(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test_test_info_() {
    *TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e8ae);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReferenceEqualWithBooleanFalseConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            GetTypeId_TypedOptimizationTest(),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<TypedOptimizationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                113,
            ),
            unique_ptr_e8ae::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test>,
                >(TestFactoryImpl::<
                    TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test,
                >::internal_new_308e0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedOptimizationTest_ReferenceEqualWithBooleanFalseConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedOptimizationTest::dtor(this as *mut TypedOptimizationTest); }
}
