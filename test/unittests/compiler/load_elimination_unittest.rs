// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/load-elimination-unittest.cc

use crate::include::v8_internal::EXTERNAL_POINTER_NULL_TAG;
use crate::lib::functional::function_113;
use crate::lib::memory::{
    UniquePtrLoadEliminationTestAliasAnalysisForFinishRegionTest,
    UniquePtrLoadEliminationTestLoadElementAndLoadElementTest,
    UniquePtrLoadEliminationTestLoadElementOnFalseBranchOfDiamondTest,
    UniquePtrLoadEliminationTestLoadElementOnTrueBranchOfDiamondTest,
    UniquePtrLoadEliminationTestLoadElementWithTypeMismatchTest, UniquePtrLoadEliminationTestLoadFieldAndLoadFieldTest,
    UniquePtrLoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest,
    UniquePtrLoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest,
    UniquePtrLoadEliminationTestLoadFieldWithTypeMismatchTest,
    UniquePtrLoadEliminationTestStoreElementAndLoadElementTest,
    UniquePtrLoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest,
    UniquePtrLoadEliminationTestStoreFieldAndKillFieldsTest, UniquePtrLoadEliminationTestStoreFieldAndLoadFieldTest,
    UniquePtrLoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{TupleNodePtrMatcherNode, TupleNodePtrNodeNode_3};
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::{AllocationType, BranchHint, TAGGED_SIZE};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, RegionObservability};
use crate::src::compiler::globals::BaseTaggedness;
use crate::src::compiler::graph_reducer::AdvancedReducerEditor;
use crate::src::compiler::heap_refs::{MapRef, OptionalRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::load_elimination::LoadElimination;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::simplified_operator::{ConstFieldInfo, ElementAccess, FieldAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::name::Name;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::test_::unittests::compiler::graph_reducer_unittest::MockAdvancedReducerEditor;
use crate::test_::unittests::compiler::graph_unittest::{GraphTest, TypedGraphTest};
use crate::test_::unittests::compiler::node_test_utils::is_type_guard;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_load_elimination_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnythingMatcher, MatcherCastImplNodePtrMatcherNode, PredicateFormatterFromMatcher, __STATIC,
    make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::MockSpec;
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest {
    pub base: TypedGraphTest,
    pub simplified: SimplifiedOperatorBuilder,
    pub jsgraph: JSGraph,
}

impl LoadEliminationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedGraphTest::construct(this as *mut TypedGraphTest, 3);
        *(this as *mut *const rt::Table) = &raw const LOAD_ELIMINATION_TEST_VTABLE.0.0.slots as *const rt::Table;
        SimplifiedOperatorBuilder::construct(
            &raw mut (*this).simplified,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        JSGraph::construct(
            &raw mut (*this).jsgraph,
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            std::ptr::null_mut::<JSOperatorBuilder>(),
            Self::simplified(this),
            std::ptr::null_mut::<MachineOperatorBuilder>(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const LOAD_ELIMINATION_TEST_VTABLE.0.0.slots as *const rt::Table;
        JSGraph::destroy(&raw mut (*this).jsgraph);
        TypedGraphTest::destroy(this as *mut TypedGraphTest);
    }

    #[inline]
    pub unsafe fn jsgraph(this: *mut Self) -> *mut JSGraph { &raw mut (*this).jsgraph }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationTest),
    pub delete: unsafe fn(*mut LoadEliminationTest),
    pub set_up: unsafe fn(*mut LoadEliminationTest),
    pub tear_down: unsafe fn(*mut LoadEliminationTest),
    pub test_body: unsafe fn(*mut LoadEliminationTest),
    pub setup: unsafe fn(*mut LoadEliminationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_TEST_VTABLE: rt::Const<(rt::VTable<LoadEliminationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoadEliminationTestVtable {
            destroy: LoadEliminationTest::destroy,
            delete: |p0| unsafe {
                LoadEliminationTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadElementAndLoadElementTest {
    pub base: LoadEliminationTest,
}

impl LoadEliminationTestLoadElementAndLoadElementTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let index = GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned_small(), 1);
        let access = ElementAccess::new(
            BaseTaggedness::TaggedBase,
            TAGGED_SIZE,
            Type::any(),
            MachineType::AnyTagged(),
            WriteBarrierKind::NoWriteBarrier,
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(
                editor as *mut AdvancedReducerEditor,
                GraphTest::broker(this as *mut GraphTest),
                LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        LoadElimination::reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_element(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            effect,
            control,
        );
        let load1 = effect;
        LoadElimination::reduce(&raw mut load_elimination, load1);
        effect = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_element(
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
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_5, MockSpec<TupleNodePtrMatcherNode>);
            MockAdvancedReducerEditor::gmock_replace_with_value(
                t_5.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::construct_from_value(t.p(), load2);
                    t.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), load1);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_3.p(), load1);
                    t_3.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                        t_4.p(),
                        __STATIC.p(),
                    );
                    t_4.live()
                },
            );
            MockSpec::<TupleNodePtrMatcherNode>::internal_expected_at::<TupleNodePtrNodeNode_3, function_113>(
                MockSpec::<TupleNodePtrMatcherNode>::call(
                    t_5.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                59,
                c"editor".as_ptr(),
                c"ReplaceWithValue(load2, load1, load1, _)".as_ptr(),
            );
        }
        let r = LoadElimination::reduce(&raw mut load_elimination, load2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        61,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"load1".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const load1,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        62,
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
        rt::temp!(t_4, UniquePtrLoadEliminationTestLoadElementAndLoadElementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoadElementAndLoadElement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_load_elimination_test(),
            SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                40,
            ),
            SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                40,
            ),
            UniquePtrLoadEliminationTestLoadElementAndLoadElementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoadEliminationTestLoadElementAndLoadElementTest>>(TestFactoryImplVtable::<LoadEliminationTestLoadElementAndLoadElementTest>::new_load_elimination_test_load_element_and_load_element_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTestLoadElementAndLoadElementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadEliminationTest::construct(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LOAD_ELIMINATION_TEST_LOAD_ELEMENT_AND_LOAD_ELEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoadEliminationTest::destroy(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadElementAndLoadElementTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationTestLoadElementAndLoadElementTest),
    pub delete: unsafe fn(*mut LoadEliminationTestLoadElementAndLoadElementTest),
    pub set_up: unsafe fn(*mut LoadEliminationTestLoadElementAndLoadElementTest),
    pub tear_down: unsafe fn(*mut LoadEliminationTestLoadElementAndLoadElementTest),
    pub test_body: unsafe fn(*mut LoadEliminationTestLoadElementAndLoadElementTest),
    pub setup: unsafe fn(*mut LoadEliminationTestLoadElementAndLoadElementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_TEST_LOAD_ELEMENT_AND_LOAD_ELEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTestLoadElementAndLoadElementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTestLoadElementAndLoadElementTestVtable {
        destroy: LoadEliminationTestLoadElementAndLoadElementTest::destroy,
        delete: |p0| unsafe {
            LoadEliminationTestLoadElementAndLoadElementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoadEliminationTestLoadElementAndLoadElementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestStoreElementAndLoadElementTest {
    pub base: LoadEliminationTest,
}

impl LoadEliminationTestStoreElementAndLoadElementTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let index = GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned_small(), 1);
        let value = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 2);
        let access = ElementAccess::new(
            BaseTaggedness::TaggedBase,
            TAGGED_SIZE,
            Type::any(),
            MachineType::AnyTagged(),
            WriteBarrierKind::NoWriteBarrier,
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(
                editor as *mut AdvancedReducerEditor,
                GraphTest::broker(this as *mut GraphTest),
                LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        LoadElimination::reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::store_element(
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
        LoadElimination::reduce(&raw mut load_elimination, store);
        effect = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_element(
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
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_5, MockSpec<TupleNodePtrMatcherNode>);
            MockAdvancedReducerEditor::gmock_replace_with_value(
                t_5.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::construct_from_value(t.p(), load);
                    t.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), value);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_3.p(), store);
                    t_3.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                        t_4.p(),
                        __STATIC.p(),
                    );
                    t_4.live()
                },
            );
            MockSpec::<TupleNodePtrMatcherNode>::internal_expected_at::<TupleNodePtrNodeNode_3, function_113>(
                MockSpec::<TupleNodePtrMatcherNode>::call(
                    t_5.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                86,
                c"editor".as_ptr(),
                c"ReplaceWithValue(load, value, store, _)".as_ptr(),
            );
        }
        let r = LoadElimination::reduce(&raw mut load_elimination, load);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        88,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"value".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const value,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOAD_ELIMINATION_TEST_STORE_ELEMENT_AND_LOAD_ELEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_store_element_and_load_element_test_test_info() {
    *LOAD_ELIMINATION_TEST_STORE_ELEMENT_AND_LOAD_ELEMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoadEliminationTestStoreElementAndLoadElementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StoreElementAndLoadElement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_load_elimination_test(),
            SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                65,
            ),
            UniquePtrLoadEliminationTestStoreElementAndLoadElementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoadEliminationTestStoreElementAndLoadElementTest>>(TestFactoryImplVtable::<LoadEliminationTestStoreElementAndLoadElementTest>::new_load_elimination_test_store_element_and_load_element_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTestStoreElementAndLoadElementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadEliminationTest::construct(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LOAD_ELIMINATION_TEST_STORE_ELEMENT_AND_LOAD_ELEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoadEliminationTest::destroy(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestStoreElementAndLoadElementTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationTestStoreElementAndLoadElementTest),
    pub delete: unsafe fn(*mut LoadEliminationTestStoreElementAndLoadElementTest),
    pub set_up: unsafe fn(*mut LoadEliminationTestStoreElementAndLoadElementTest),
    pub tear_down: unsafe fn(*mut LoadEliminationTestStoreElementAndLoadElementTest),
    pub test_body: unsafe fn(*mut LoadEliminationTestStoreElementAndLoadElementTest),
    pub setup: unsafe fn(*mut LoadEliminationTestStoreElementAndLoadElementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_TEST_STORE_ELEMENT_AND_LOAD_ELEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTestStoreElementAndLoadElementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTestStoreElementAndLoadElementTestVtable {
        destroy: LoadEliminationTestStoreElementAndLoadElementTest::destroy,
        delete: |p0| unsafe {
            LoadEliminationTestStoreElementAndLoadElementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoadEliminationTestStoreElementAndLoadElementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest {
    pub base: LoadEliminationTest,
}

impl LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let index = GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned_small(), 1);
        let value = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 2);
        let access = ElementAccess::new(
            BaseTaggedness::TaggedBase,
            TAGGED_SIZE,
            Type::any(),
            MachineType::AnyTagged(),
            WriteBarrierKind::NoWriteBarrier,
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(
                editor as *mut AdvancedReducerEditor,
                GraphTest::broker(this as *mut GraphTest),
                LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        LoadElimination::reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::store_element(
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
        LoadElimination::reduce(&raw mut load_elimination, store1);
        effect = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::store_field(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &AccessBuilder::for_map(
                    WriteBarrierKind::MapWriteBarrier,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                ),
                true,
            ),
            object,
            value,
            effect,
            control,
        );
        let store2 = effect;
        LoadElimination::reduce(&raw mut load_elimination, store2);
        effect = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_element(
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
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_5, MockSpec<TupleNodePtrMatcherNode>);
            MockAdvancedReducerEditor::gmock_replace_with_value(
                t_5.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::construct_from_value(t.p(), load);
                    t.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), value);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_3.p(), store2);
                    t_3.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                        t_4.p(),
                        __STATIC.p(),
                    );
                    t_4.live()
                },
            );
            MockSpec::<TupleNodePtrMatcherNode>::internal_expected_at::<TupleNodePtrNodeNode_3, function_113>(
                MockSpec::<TupleNodePtrMatcherNode>::call(
                    t_5.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                118,
                c"editor".as_ptr(),
                c"ReplaceWithValue(load, value, store2, _)".as_ptr(),
            );
        }
        let r = LoadElimination::reduce(&raw mut load_elimination, load);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"value".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const value,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOAD_ELIMINATION_TEST_STORE_ELEMENT_AND_STORE_FIELD_AND_LOAD_ELEMENT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_store_element_and_store_field_and_load_element_test_test_info() {
    *LOAD_ELIMINATION_TEST_STORE_ELEMENT_AND_STORE_FIELD_AND_LOAD_ELEMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StoreElementAndStoreFieldAndLoadElement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_load_elimination_test(),
            SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                92,
            ),
            UniquePtrLoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest>>(TestFactoryImplVtable::<LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest>::new_load_elimination_test_store_element_and_store_field_and_load_element_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadEliminationTest::construct(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LOAD_ELIMINATION_TEST_STORE_ELEMENT_AND_STORE_FIELD_AND_LOAD_ELEMENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoadEliminationTest::destroy(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest),
    pub delete: unsafe fn(*mut LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest),
    pub set_up: unsafe fn(*mut LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest),
    pub tear_down: unsafe fn(*mut LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest),
    pub test_body: unsafe fn(*mut LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest),
    pub setup: unsafe fn(
        *mut LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_TEST_STORE_ELEMENT_AND_STORE_FIELD_AND_LOAD_ELEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTestVtable {
        destroy: LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest::destroy,
        delete: |p0| unsafe {
            LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadFieldAndLoadFieldTest {
    pub base: LoadEliminationTest,
}

impl LoadEliminationTestLoadFieldAndLoadFieldTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                std::ptr::null::<i8>(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(
                editor as *mut AdvancedReducerEditor,
                GraphTest::broker(this as *mut GraphTest),
                LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        LoadElimination::reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_field(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            control,
        );
        let load1 = effect;
        LoadElimination::reduce(&raw mut load_elimination, load1);
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_field(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            control,
        );
        let load2 = effect;
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_5, MockSpec<TupleNodePtrMatcherNode>);
            MockAdvancedReducerEditor::gmock_replace_with_value(
                t_5.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::construct_from_value(t.p(), load2);
                    t.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), load1);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_3.p(), load1);
                    t_3.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                        t_4.p(),
                        __STATIC.p(),
                    );
                    t_4.live()
                },
            );
            MockSpec::<TupleNodePtrMatcherNode>::internal_expected_at::<TupleNodePtrNodeNode_3, function_113>(
                MockSpec::<TupleNodePtrMatcherNode>::call(
                    t_5.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                144,
                c"editor".as_ptr(),
                c"ReplaceWithValue(load2, load1, load1, _)".as_ptr(),
            );
        }
        let r = LoadElimination::reduce(&raw mut load_elimination, load2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"load1".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const load1,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOAD_ELIMINATION_TEST_LOAD_FIELD_AND_LOAD_FIELD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_load_field_and_load_field_test_test_info() {
    *LOAD_ELIMINATION_TEST_LOAD_FIELD_AND_LOAD_FIELD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoadEliminationTestLoadFieldAndLoadFieldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoadFieldAndLoadField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_load_elimination_test(),
            SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                124,
            ),
            UniquePtrLoadEliminationTestLoadFieldAndLoadFieldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoadEliminationTestLoadFieldAndLoadFieldTest>>(TestFactoryImplVtable::<LoadEliminationTestLoadFieldAndLoadFieldTest>::new_load_elimination_test_load_field_and_load_field_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTestLoadFieldAndLoadFieldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadEliminationTest::construct(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LOAD_ELIMINATION_TEST_LOAD_FIELD_AND_LOAD_FIELD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoadEliminationTest::destroy(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadFieldAndLoadFieldTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationTestLoadFieldAndLoadFieldTest),
    pub delete: unsafe fn(*mut LoadEliminationTestLoadFieldAndLoadFieldTest),
    pub set_up: unsafe fn(*mut LoadEliminationTestLoadFieldAndLoadFieldTest),
    pub tear_down: unsafe fn(*mut LoadEliminationTestLoadFieldAndLoadFieldTest),
    pub test_body: unsafe fn(*mut LoadEliminationTestLoadFieldAndLoadFieldTest),
    pub setup: unsafe fn(*mut LoadEliminationTestLoadFieldAndLoadFieldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_TEST_LOAD_FIELD_AND_LOAD_FIELD_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTestLoadFieldAndLoadFieldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTestLoadFieldAndLoadFieldTestVtable {
        destroy: LoadEliminationTestLoadFieldAndLoadFieldTest::destroy,
        delete: |p0| unsafe {
            LoadEliminationTestLoadFieldAndLoadFieldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoadEliminationTestLoadFieldAndLoadFieldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestStoreFieldAndLoadFieldTest {
    pub base: LoadEliminationTest,
}

impl LoadEliminationTestStoreFieldAndLoadFieldTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let value = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                std::ptr::null::<i8>(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(
                editor as *mut AdvancedReducerEditor,
                GraphTest::broker(this as *mut GraphTest),
                LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        LoadElimination::reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::store_field(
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
        LoadElimination::reduce(&raw mut load_elimination, store);
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_field(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            control,
        );
        let load = effect;
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_5, MockSpec<TupleNodePtrMatcherNode>);
            MockAdvancedReducerEditor::gmock_replace_with_value(
                t_5.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::construct_from_value(t.p(), load);
                    t.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), value);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_3.p(), store);
                    t_3.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                        t_4.p(),
                        __STATIC.p(),
                    );
                    t_4.live()
                },
            );
            MockSpec::<TupleNodePtrMatcherNode>::internal_expected_at::<TupleNodePtrNodeNode_3, function_113>(
                MockSpec::<TupleNodePtrMatcherNode>::call(
                    t_5.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                170,
                c"editor".as_ptr(),
                c"ReplaceWithValue(load, value, store, _)".as_ptr(),
            );
        }
        let r = LoadElimination::reduce(&raw mut load_elimination, load);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        172,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"value".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const value,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOAD_ELIMINATION_TEST_STORE_FIELD_AND_LOAD_FIELD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_store_field_and_load_field_test_test_info() {
    *LOAD_ELIMINATION_TEST_STORE_FIELD_AND_LOAD_FIELD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoadEliminationTestStoreFieldAndLoadFieldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StoreFieldAndLoadField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_load_elimination_test(),
            SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                150,
            ),
            UniquePtrLoadEliminationTestStoreFieldAndLoadFieldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoadEliminationTestStoreFieldAndLoadFieldTest>>(TestFactoryImplVtable::<LoadEliminationTestStoreFieldAndLoadFieldTest>::new_load_elimination_test_store_field_and_load_field_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTestStoreFieldAndLoadFieldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadEliminationTest::construct(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LOAD_ELIMINATION_TEST_STORE_FIELD_AND_LOAD_FIELD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoadEliminationTest::destroy(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestStoreFieldAndLoadFieldTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationTestStoreFieldAndLoadFieldTest),
    pub delete: unsafe fn(*mut LoadEliminationTestStoreFieldAndLoadFieldTest),
    pub set_up: unsafe fn(*mut LoadEliminationTestStoreFieldAndLoadFieldTest),
    pub tear_down: unsafe fn(*mut LoadEliminationTestStoreFieldAndLoadFieldTest),
    pub test_body: unsafe fn(*mut LoadEliminationTestStoreFieldAndLoadFieldTest),
    pub setup: unsafe fn(*mut LoadEliminationTestStoreFieldAndLoadFieldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_TEST_STORE_FIELD_AND_LOAD_FIELD_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTestStoreFieldAndLoadFieldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTestStoreFieldAndLoadFieldTestVtable {
        destroy: LoadEliminationTestStoreFieldAndLoadFieldTest::destroy,
        delete: |p0| unsafe {
            LoadEliminationTestStoreFieldAndLoadFieldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoadEliminationTestStoreFieldAndLoadFieldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestStoreFieldAndKillFieldsTest {
    pub base: LoadEliminationTest,
}

impl LoadEliminationTestStoreFieldAndKillFieldsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let value = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        rt::local!(
            access1 = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                std::ptr::null::<i8>(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        // Offset that out of field cache size.
        rt::local!(
            access2 = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                2048 * TAGGED_SIZE,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                std::ptr::null::<i8>(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(
                editor as *mut AdvancedReducerEditor,
                GraphTest::broker(this as *mut GraphTest),
                LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        LoadElimination::reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::store_field(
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
        LoadElimination::reduce(&raw mut load_elimination, store1);
        // Invalidate caches of object.
        effect = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::store_field(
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
        LoadElimination::reduce(&raw mut load_elimination, store2);
        let store3 = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::store_field(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access1,
                true,
            ),
            object,
            value,
            effect,
            control,
        );
        let r = LoadElimination::reduce(&raw mut load_elimination, store3);
        // store3 shall not be replaced, since caches were invalidated.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"store3".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const store3,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOAD_ELIMINATION_TEST_STORE_FIELD_AND_KILL_FIELDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_store_field_and_kill_fields_test_test_info() {
    *LOAD_ELIMINATION_TEST_STORE_FIELD_AND_KILL_FIELDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoadEliminationTestStoreFieldAndKillFieldsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StoreFieldAndKillFields".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_load_elimination_test(),
            SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                176,
            ),
            SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                176,
            ),
            UniquePtrLoadEliminationTestStoreFieldAndKillFieldsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoadEliminationTestStoreFieldAndKillFieldsTest>>(TestFactoryImplVtable::<LoadEliminationTestStoreFieldAndKillFieldsTest>::new_load_elimination_test_store_field_and_kill_fields_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTestStoreFieldAndKillFieldsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadEliminationTest::construct(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LOAD_ELIMINATION_TEST_STORE_FIELD_AND_KILL_FIELDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoadEliminationTest::destroy(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestStoreFieldAndKillFieldsTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationTestStoreFieldAndKillFieldsTest),
    pub delete: unsafe fn(*mut LoadEliminationTestStoreFieldAndKillFieldsTest),
    pub set_up: unsafe fn(*mut LoadEliminationTestStoreFieldAndKillFieldsTest),
    pub tear_down: unsafe fn(*mut LoadEliminationTestStoreFieldAndKillFieldsTest),
    pub test_body: unsafe fn(*mut LoadEliminationTestStoreFieldAndKillFieldsTest),
    pub setup: unsafe fn(*mut LoadEliminationTestStoreFieldAndKillFieldsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_TEST_STORE_FIELD_AND_KILL_FIELDS_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTestStoreFieldAndKillFieldsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTestStoreFieldAndKillFieldsTestVtable {
        destroy: LoadEliminationTestStoreFieldAndKillFieldsTest::destroy,
        delete: |p0| unsafe {
            LoadEliminationTestStoreFieldAndKillFieldsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoadEliminationTestStoreFieldAndKillFieldsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest {
    pub base: LoadEliminationTest,
}

impl LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let value = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
        let index = GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned_small(), 2);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                std::ptr::null::<i8>(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(
                editor as *mut AdvancedReducerEditor,
                GraphTest::broker(this as *mut GraphTest),
                LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        LoadElimination::reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::store_field(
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
        LoadElimination::reduce(&raw mut load_elimination, store1);
        effect = TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::store_element(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &AccessBuilder::for_fixed_array_element(),
            ),
            object,
            index,
            object,
            effect,
            control,
        );
        let store2 = effect;
        LoadElimination::reduce(&raw mut load_elimination, store2);
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_field(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            control,
        );
        let load = effect;
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_5, MockSpec<TupleNodePtrMatcherNode>);
            MockAdvancedReducerEditor::gmock_replace_with_value(
                t_5.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::construct_from_value(t.p(), load);
                    t.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), value);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_3.p(), store2);
                    t_3.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                        t_4.p(),
                        __STATIC.p(),
                    );
                    t_4.live()
                },
            );
            MockSpec::<TupleNodePtrMatcherNode>::internal_expected_at::<TupleNodePtrNodeNode_3, function_113>(
                MockSpec::<TupleNodePtrMatcherNode>::call(
                    t_5.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                242,
                c"editor".as_ptr(),
                c"ReplaceWithValue(load, value, store2, _)".as_ptr(),
            );
        }
        let r = LoadElimination::reduce(&raw mut load_elimination, load);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        244,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"value".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const value,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        245,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOAD_ELIMINATION_TEST_STORE_FIELD_AND_STORE_ELEMENT_AND_LOAD_FIELD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_store_field_and_store_element_and_load_field_test_test_info() {
    *LOAD_ELIMINATION_TEST_STORE_FIELD_AND_STORE_ELEMENT_AND_LOAD_FIELD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StoreFieldAndStoreElementAndLoadField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_load_elimination_test(),
            SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                216,
            ),
            SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                216,
            ),
            UniquePtrLoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest>>(TestFactoryImplVtable::<LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest>::new_load_elimination_test_store_field_and_store_element_and_load_field_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadEliminationTest::construct(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LOAD_ELIMINATION_TEST_STORE_FIELD_AND_STORE_ELEMENT_AND_LOAD_FIELD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoadEliminationTest::destroy(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest),
    pub delete: unsafe fn(*mut LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest),
    pub set_up: unsafe fn(*mut LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest),
    pub tear_down: unsafe fn(*mut LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest),
    pub test_body: unsafe fn(*mut LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest),
    pub setup: unsafe fn(
        *mut LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_TEST_STORE_FIELD_AND_STORE_ELEMENT_AND_LOAD_FIELD_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTestVtable {
        destroy: LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest::destroy,
        delete: |p0| unsafe {
            LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest {
    pub base: LoadEliminationTest,
}

impl LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let index = GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned_small(), 1);
        let check = GraphTest::parameter_type(this as *mut GraphTest, Type::boolean(), 2);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let mut control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let access = ElementAccess::new(
            BaseTaggedness::TaggedBase,
            TAGGED_SIZE,
            Type::any(),
            MachineType::AnyTagged(),
            WriteBarrierKind::NoWriteBarrier,
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(
                editor as *mut AdvancedReducerEditor,
                GraphTest::broker(this as *mut GraphTest),
                LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        LoadElimination::reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        let branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            check,
            control,
        );
        let if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let etrue = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_element(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            effect,
            if_true,
        );
        LoadElimination::reduce(&raw mut load_elimination, etrue);
        let if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let efalse = effect;
        control = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true,
            if_false,
        );
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::effect_phi(GraphTest::common(this as *mut GraphTest), 2),
            etrue,
            efalse,
            control,
        );
        LoadElimination::reduce(&raw mut load_elimination, effect);
        let load = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_element(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            effect,
            control,
        );
        let r = LoadElimination::reduce(&raw mut load_elimination, load);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        279,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const load,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        280,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOAD_ELIMINATION_TEST_LOAD_ELEMENT_ON_TRUE_BRANCH_OF_DIAMOND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_load_element_on_true_branch_of_diamond_test_test_info() {
    *LOAD_ELIMINATION_TEST_LOAD_ELEMENT_ON_TRUE_BRANCH_OF_DIAMOND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoadEliminationTestLoadElementOnTrueBranchOfDiamondTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoadElementOnTrueBranchOfDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_load_elimination_test(),
            SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                248,
            ),
            UniquePtrLoadEliminationTestLoadElementOnTrueBranchOfDiamondTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest>>(TestFactoryImplVtable::<LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest>::new_load_elimination_test_load_element_on_true_branch_of_diamond_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadEliminationTest::construct(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LOAD_ELIMINATION_TEST_LOAD_ELEMENT_ON_TRUE_BRANCH_OF_DIAMOND_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoadEliminationTest::destroy(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadElementOnTrueBranchOfDiamondTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest),
    pub delete: unsafe fn(*mut LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest),
    pub set_up: unsafe fn(*mut LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest),
    pub tear_down: unsafe fn(*mut LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest),
    pub test_body: unsafe fn(*mut LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest),
    pub setup:
        unsafe fn(*mut LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_TEST_LOAD_ELEMENT_ON_TRUE_BRANCH_OF_DIAMOND_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTestLoadElementOnTrueBranchOfDiamondTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTestLoadElementOnTrueBranchOfDiamondTestVtable {
        destroy: LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest::destroy,
        delete: |p0| unsafe {
            LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest {
    pub base: LoadEliminationTest,
}

impl LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let index = GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned_small(), 1);
        let check = GraphTest::parameter_type(this as *mut GraphTest, Type::boolean(), 2);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let mut control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let access = ElementAccess::new(
            BaseTaggedness::TaggedBase,
            TAGGED_SIZE,
            Type::any(),
            MachineType::AnyTagged(),
            WriteBarrierKind::NoWriteBarrier,
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(
                editor as *mut AdvancedReducerEditor,
                GraphTest::broker(this as *mut GraphTest),
                LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        LoadElimination::reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        let branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            check,
            control,
        );
        let if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let etrue = effect;
        let if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let efalse = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_element(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            effect,
            if_false,
        );
        LoadElimination::reduce(&raw mut load_elimination, efalse);
        control = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true,
            if_false,
        );
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::effect_phi(GraphTest::common(this as *mut GraphTest), 2),
            etrue,
            efalse,
            control,
        );
        LoadElimination::reduce(&raw mut load_elimination, effect);
        let load = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_element(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            effect,
            control,
        );
        let r = LoadElimination::reduce(&raw mut load_elimination, load);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        314,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const load,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        315,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOAD_ELIMINATION_TEST_LOAD_ELEMENT_ON_FALSE_BRANCH_OF_DIAMOND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_load_element_on_false_branch_of_diamond_test_test_info() {
    *LOAD_ELIMINATION_TEST_LOAD_ELEMENT_ON_FALSE_BRANCH_OF_DIAMOND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoadEliminationTestLoadElementOnFalseBranchOfDiamondTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoadElementOnFalseBranchOfDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_load_elimination_test(),
            SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                283,
            ),
            SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                283,
            ),
            UniquePtrLoadEliminationTestLoadElementOnFalseBranchOfDiamondTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest>>(TestFactoryImplVtable::<LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest>::new_load_elimination_test_load_element_on_false_branch_of_diamond_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadEliminationTest::construct(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LOAD_ELIMINATION_TEST_LOAD_ELEMENT_ON_FALSE_BRANCH_OF_DIAMOND_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoadEliminationTest::destroy(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadElementOnFalseBranchOfDiamondTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest),
    pub delete: unsafe fn(*mut LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest),
    pub set_up: unsafe fn(*mut LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest),
    pub tear_down: unsafe fn(*mut LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest),
    pub test_body: unsafe fn(*mut LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest),
    pub setup:
        unsafe fn(*mut LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_TEST_LOAD_ELEMENT_ON_FALSE_BRANCH_OF_DIAMOND_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTestLoadElementOnFalseBranchOfDiamondTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTestLoadElementOnFalseBranchOfDiamondTestVtable {
        destroy: LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest::destroy,
        delete: |p0| unsafe {
            LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest {
    pub base: LoadEliminationTest,
}

impl LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let check = GraphTest::parameter_type(this as *mut GraphTest, Type::boolean(), 1);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let mut control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                std::ptr::null::<i8>(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(
                editor as *mut AdvancedReducerEditor,
                GraphTest::broker(this as *mut GraphTest),
                LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        LoadElimination::reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        let branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            check,
            control,
        );
        let if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let etrue = effect;
        let if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let efalse = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_field(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            if_false,
        );
        LoadElimination::reduce(&raw mut load_elimination, efalse);
        control = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true,
            if_false,
        );
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::effect_phi(GraphTest::common(this as *mut GraphTest), 2),
            etrue,
            efalse,
            control,
        );
        LoadElimination::reduce(&raw mut load_elimination, effect);
        let load = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_field(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            control,
        );
        let r = LoadElimination::reduce(&raw mut load_elimination, load);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        350,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const load,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        351,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOAD_ELIMINATION_TEST_LOAD_FIELD_ON_FALSE_BRANCH_OF_DIAMOND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_load_field_on_false_branch_of_diamond_test_test_info() {
    *LOAD_ELIMINATION_TEST_LOAD_FIELD_ON_FALSE_BRANCH_OF_DIAMOND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoadFieldOnFalseBranchOfDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_load_elimination_test(),
            SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                318,
            ),
            SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                318,
            ),
            UniquePtrLoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest>>(TestFactoryImplVtable::<LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest>::new_load_elimination_test_load_field_on_false_branch_of_diamond_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadEliminationTest::construct(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LOAD_ELIMINATION_TEST_LOAD_FIELD_ON_FALSE_BRANCH_OF_DIAMOND_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoadEliminationTest::destroy(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest),
    pub delete: unsafe fn(*mut LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest),
    pub set_up: unsafe fn(*mut LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest),
    pub tear_down: unsafe fn(*mut LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest),
    pub test_body: unsafe fn(*mut LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest),
    pub setup:
        unsafe fn(*mut LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_TEST_LOAD_FIELD_ON_FALSE_BRANCH_OF_DIAMOND_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTestVtable {
        destroy: LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest::destroy,
        delete: |p0| unsafe {
            LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest {
    pub base: LoadEliminationTest,
}

impl LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let check = GraphTest::parameter_type(this as *mut GraphTest, Type::boolean(), 1);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let mut control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                std::ptr::null::<i8>(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(
                editor as *mut AdvancedReducerEditor,
                GraphTest::broker(this as *mut GraphTest),
                LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        LoadElimination::reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        let branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            check,
            control,
        );
        let if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let etrue = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_field(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            if_true,
        );
        LoadElimination::reduce(&raw mut load_elimination, etrue);
        let if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let efalse = effect;
        control = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true,
            if_false,
        );
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::effect_phi(GraphTest::common(this as *mut GraphTest), 2),
            etrue,
            efalse,
            control,
        );
        LoadElimination::reduce(&raw mut load_elimination, effect);
        let load = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_field(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            control,
        );
        let r = LoadElimination::reduce(&raw mut load_elimination, load);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        386,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const load,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        387,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOAD_ELIMINATION_TEST_LOAD_FIELD_ON_TRUE_BRANCH_OF_DIAMOND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_load_field_on_true_branch_of_diamond_test_test_info() {
    *LOAD_ELIMINATION_TEST_LOAD_FIELD_ON_TRUE_BRANCH_OF_DIAMOND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoadFieldOnTrueBranchOfDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_load_elimination_test(),
            SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                354,
            ),
            SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                354,
            ),
            UniquePtrLoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest>>(TestFactoryImplVtable::<LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest>::new_load_elimination_test_load_field_on_true_branch_of_diamond_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadEliminationTest::construct(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LOAD_ELIMINATION_TEST_LOAD_FIELD_ON_TRUE_BRANCH_OF_DIAMOND_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoadEliminationTest::destroy(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest),
    pub delete: unsafe fn(*mut LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest),
    pub set_up: unsafe fn(*mut LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest),
    pub tear_down: unsafe fn(*mut LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest),
    pub test_body: unsafe fn(*mut LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest),
    pub setup:
        unsafe fn(*mut LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_TEST_LOAD_FIELD_ON_TRUE_BRANCH_OF_DIAMOND_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTestVtable {
        destroy: LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest::destroy,
        delete: |p0| unsafe {
            LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadFieldWithTypeMismatchTest {
    pub base: LoadEliminationTest,
}

impl LoadEliminationTestLoadFieldWithTypeMismatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let value = GraphTest::parameter_type(this as *mut GraphTest, Type::signed32(), 1);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::unsigned31(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                std::ptr::null::<i8>(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(
                editor as *mut AdvancedReducerEditor,
                GraphTest::broker(this as *mut GraphTest),
                LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        LoadElimination::reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::store_field(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
                true,
            ),
            object,
            value,
            effect,
            control,
        );
        LoadElimination::reduce(&raw mut load_elimination, effect);
        let load = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_field(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            object,
            effect,
            control,
        );
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_5, Matcher<*mut Node>);
            rt::temp!(t_6, Matcher<*mut Node>);
            rt::temp!(t_7, MockSpec<TupleNodePtrMatcherNode>);
            MockAdvancedReducerEditor::gmock_replace_with_value(
                t_7.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::construct_from_value(t.p(), load);
                    t.live()
                },
                {
                    is_type_guard(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), value);
                            t_2.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                                t_4.p(),
                                __STATIC.p(),
                            );
                            t_4.live()
                        },
                    );
                    t_3.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                        t_5.p(),
                        __STATIC.p(),
                    );
                    t_5.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                        t_6.p(),
                        __STATIC.p(),
                    );
                    t_6.live()
                },
            );
            MockSpec::<TupleNodePtrMatcherNode>::internal_expected_at::<TupleNodePtrNodeNode_3, function_113>(
                MockSpec::<TupleNodePtrMatcherNode>::call(
                    t_7.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                411,
                c"editor".as_ptr(),
                c"ReplaceWithValue(load, IsTypeGuard(value, _), _, _)".as_ptr(),
            );
        }
        let r = LoadElimination::reduce(&raw mut load_elimination, load);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        413,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_type_guard(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), value);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                                t_2.p(),
                                __STATIC.p(),
                            );
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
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
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        414,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOAD_ELIMINATION_TEST_LOAD_FIELD_WITH_TYPE_MISMATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_load_field_with_type_mismatch_test_test_info() {
    *LOAD_ELIMINATION_TEST_LOAD_FIELD_WITH_TYPE_MISMATCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoadEliminationTestLoadFieldWithTypeMismatchTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoadFieldWithTypeMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_load_elimination_test(),
            SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                390,
            ),
            SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                390,
            ),
            UniquePtrLoadEliminationTestLoadFieldWithTypeMismatchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoadEliminationTestLoadFieldWithTypeMismatchTest>>(TestFactoryImplVtable::<LoadEliminationTestLoadFieldWithTypeMismatchTest>::new_load_elimination_test_load_field_with_type_mismatch_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTestLoadFieldWithTypeMismatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadEliminationTest::construct(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LOAD_ELIMINATION_TEST_LOAD_FIELD_WITH_TYPE_MISMATCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoadEliminationTest::destroy(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadFieldWithTypeMismatchTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationTestLoadFieldWithTypeMismatchTest),
    pub delete: unsafe fn(*mut LoadEliminationTestLoadFieldWithTypeMismatchTest),
    pub set_up: unsafe fn(*mut LoadEliminationTestLoadFieldWithTypeMismatchTest),
    pub tear_down: unsafe fn(*mut LoadEliminationTestLoadFieldWithTypeMismatchTest),
    pub test_body: unsafe fn(*mut LoadEliminationTestLoadFieldWithTypeMismatchTest),
    pub setup: unsafe fn(*mut LoadEliminationTestLoadFieldWithTypeMismatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_TEST_LOAD_FIELD_WITH_TYPE_MISMATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTestLoadFieldWithTypeMismatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTestLoadFieldWithTypeMismatchTestVtable {
        destroy: LoadEliminationTestLoadFieldWithTypeMismatchTest::destroy,
        delete: |p0| unsafe {
            LoadEliminationTestLoadFieldWithTypeMismatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoadEliminationTestLoadFieldWithTypeMismatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadElementWithTypeMismatchTest {
    pub base: LoadEliminationTest,
}

impl LoadEliminationTestLoadElementWithTypeMismatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let index = GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned_small(), 1);
        let value = GraphTest::parameter_type(this as *mut GraphTest, Type::signed32(), 2);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let access = ElementAccess::new(
            BaseTaggedness::TaggedBase,
            TAGGED_SIZE,
            Type::unsigned31(),
            MachineType::AnyTagged(),
            WriteBarrierKind::NoWriteBarrier,
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(
                editor as *mut AdvancedReducerEditor,
                GraphTest::broker(this as *mut GraphTest),
                LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        LoadElimination::reduce(&raw mut load_elimination, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
        effect = TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::store_element(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            value,
            effect,
            control,
        );
        LoadElimination::reduce(&raw mut load_elimination, effect);
        let load = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_element(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                &raw const access,
            ),
            object,
            index,
            effect,
            control,
        );
        let r = LoadElimination::reduce(&raw mut load_elimination, load);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        438,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const load,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        439,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOAD_ELIMINATION_TEST_LOAD_ELEMENT_WITH_TYPE_MISMATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_load_element_with_type_mismatch_test_test_info() {
    *LOAD_ELIMINATION_TEST_LOAD_ELEMENT_WITH_TYPE_MISMATCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoadEliminationTestLoadElementWithTypeMismatchTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoadElementWithTypeMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_load_elimination_test(),
            SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                417,
            ),
            SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                417,
            ),
            UniquePtrLoadEliminationTestLoadElementWithTypeMismatchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoadEliminationTestLoadElementWithTypeMismatchTest>>(TestFactoryImplVtable::<LoadEliminationTestLoadElementWithTypeMismatchTest>::new_load_elimination_test_load_element_with_type_mismatch_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTestLoadElementWithTypeMismatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadEliminationTest::construct(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LOAD_ELIMINATION_TEST_LOAD_ELEMENT_WITH_TYPE_MISMATCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoadEliminationTest::destroy(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadElementWithTypeMismatchTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationTestLoadElementWithTypeMismatchTest),
    pub delete: unsafe fn(*mut LoadEliminationTestLoadElementWithTypeMismatchTest),
    pub set_up: unsafe fn(*mut LoadEliminationTestLoadElementWithTypeMismatchTest),
    pub tear_down: unsafe fn(*mut LoadEliminationTestLoadElementWithTypeMismatchTest),
    pub test_body: unsafe fn(*mut LoadEliminationTestLoadElementWithTypeMismatchTest),
    pub setup: unsafe fn(*mut LoadEliminationTestLoadElementWithTypeMismatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_TEST_LOAD_ELEMENT_WITH_TYPE_MISMATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTestLoadElementWithTypeMismatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTestLoadElementWithTypeMismatchTestVtable {
        destroy: LoadEliminationTestLoadElementWithTypeMismatchTest::destroy,
        delete: |p0| unsafe {
            LoadEliminationTestLoadElementWithTypeMismatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoadEliminationTestLoadElementWithTypeMismatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestAliasAnalysisForFinishRegionTest {
    pub base: LoadEliminationTest,
}

impl LoadEliminationTestAliasAnalysisForFinishRegionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let value0 = GraphTest::parameter_type(this as *mut GraphTest, Type::signed32(), 0);
        let value1 = GraphTest::parameter_type(this as *mut GraphTest, Type::signed32(), 1);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::signed32(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                std::ptr::null::<i8>(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(
                editor as *mut AdvancedReducerEditor,
                GraphTest::broker(this as *mut GraphTest),
                LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        LoadElimination::reduce(&raw mut load_elimination, effect);
        effect = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::begin_region(
                GraphTest::common(this as *mut GraphTest),
                RegionObservability::NotObservable,
            ),
            effect,
        );
        LoadElimination::reduce(&raw mut load_elimination, effect);
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::allocate(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                Type::any(),
                AllocationType::Young,
            ),
            JSGraph::constant_no_hole(LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest), 16.0),
            effect,
            control,
        );
        let object0 = effect;
        LoadElimination::reduce(&raw mut load_elimination, effect);
        effect = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::finish_region(GraphTest::common(this as *mut GraphTest)),
            object0,
            effect,
        );
        let region0 = effect;
        LoadElimination::reduce(&raw mut load_elimination, effect);
        effect = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::begin_region(
                GraphTest::common(this as *mut GraphTest),
                RegionObservability::NotObservable,
            ),
            effect,
        );
        LoadElimination::reduce(&raw mut load_elimination, effect);
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::allocate(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                Type::any(),
                AllocationType::Young,
            ),
            JSGraph::constant_no_hole(LoadEliminationTest::jsgraph(this as *mut LoadEliminationTest), 16.0),
            effect,
            control,
        );
        let object1 = effect;
        LoadElimination::reduce(&raw mut load_elimination, effect);
        effect = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::finish_region(GraphTest::common(this as *mut GraphTest)),
            object1,
            effect,
        );
        let region1 = effect;
        LoadElimination::reduce(&raw mut load_elimination, effect);
        effect = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::store_field(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
                true,
            ),
            region0,
            value0,
            effect,
            control,
        );
        LoadElimination::reduce(&raw mut load_elimination, effect);
        effect = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::store_field(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
                true,
            ),
            region1,
            value1,
            effect,
            control,
        );
        LoadElimination::reduce(&raw mut load_elimination, effect);
        let load = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::load_field(
                LoadEliminationTest::simplified(this as *mut LoadEliminationTest),
                access,
            ),
            region0,
            effect,
            control,
        );
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_5, MockSpec<TupleNodePtrMatcherNode>);
            MockAdvancedReducerEditor::gmock_replace_with_value(
                t_5.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::construct_from_value(t.p(), load);
                    t.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), value0);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_3.p(), effect);
                    t_3.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                        t_4.p(),
                        __STATIC.p(),
                    );
                    t_4.live()
                },
            );
            MockSpec::<TupleNodePtrMatcherNode>::internal_expected_at::<TupleNodePtrNodeNode_3, function_113>(
                MockSpec::<TupleNodePtrMatcherNode>::call(
                    t_5.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                493,
                c"editor".as_ptr(),
                c"ReplaceWithValue(load, value0, effect, _)".as_ptr(),
            );
        }
        let r = LoadElimination::reduce(&raw mut load_elimination, load);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        495,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"value0".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const value0,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                        496,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOAD_ELIMINATION_TEST_ALIAS_ANALYSIS_FOR_FINISH_REGION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_alias_analysis_for_finish_region_test_test_info() {
    *LOAD_ELIMINATION_TEST_ALIAS_ANALYSIS_FOR_FINISH_REGION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoadEliminationTestAliasAnalysisForFinishRegionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoadEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AliasAnalysisForFinishRegion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_load_elimination_test(),
            SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                442,
            ),
            SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/load-elimination-unittest.cc".as_ptr(),
                442,
            ),
            UniquePtrLoadEliminationTestAliasAnalysisForFinishRegionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoadEliminationTestAliasAnalysisForFinishRegionTest>>(TestFactoryImplVtable::<LoadEliminationTestAliasAnalysisForFinishRegionTest>::new_load_elimination_test_alias_analysis_for_finish_region_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoadEliminationTestAliasAnalysisForFinishRegionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadEliminationTest::construct(this as *mut LoadEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const LOAD_ELIMINATION_TEST_ALIAS_ANALYSIS_FOR_FINISH_REGION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoadEliminationTest::destroy(this as *mut LoadEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestAliasAnalysisForFinishRegionTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationTestAliasAnalysisForFinishRegionTest),
    pub delete: unsafe fn(*mut LoadEliminationTestAliasAnalysisForFinishRegionTest),
    pub set_up: unsafe fn(*mut LoadEliminationTestAliasAnalysisForFinishRegionTest),
    pub tear_down: unsafe fn(*mut LoadEliminationTestAliasAnalysisForFinishRegionTest),
    pub test_body: unsafe fn(*mut LoadEliminationTestAliasAnalysisForFinishRegionTest),
    pub setup:
        unsafe fn(*mut LoadEliminationTestAliasAnalysisForFinishRegionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_TEST_ALIAS_ANALYSIS_FOR_FINISH_REGION_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationTestAliasAnalysisForFinishRegionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationTestAliasAnalysisForFinishRegionTestVtable {
        destroy: LoadEliminationTestAliasAnalysisForFinishRegionTest::destroy,
        delete: |p0| unsafe {
            LoadEliminationTestAliasAnalysisForFinishRegionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoadEliminationTestAliasAnalysisForFinishRegionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
