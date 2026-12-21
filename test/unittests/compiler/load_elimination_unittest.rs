// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/load-elimination-unittest.cc

use std::ptr;
use crate::instance_types;
use crate::include::v8_internal::EXTERNAL_POINTER_NULL_TAG;
use crate::lib::functional::function_9;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrLoadEliminationMapsTestCompareMapsWithMapsThatTheObjectHasNotTest,
    UniquePtrLoadEliminationMapsTestLoopThatChangesTheMapFirstTest,
    UniquePtrLoadEliminationMapsTestLoopThatStoresToAnObjectWithAnotherMapTest,
    UniquePtrLoadEliminationMapsTestMergeKeepsTheMapsOfBothSidesTest,
    UniquePtrLoadEliminationMapsTestMergeOfTooManyMapsTest,
    UniquePtrLoadEliminationMapsTestMergeWithASideThatKnowsNoMapsTest,
    UniquePtrLoadEliminationMapsTestObjectWithADeprecatedMapTest,
    UniquePtrLoadEliminationMapsTestPhiHasTheMapsOfItsInputsTest,
    UniquePtrLoadEliminationMapsTestStoreElementOfAnotherRepresentationTest,
    UniquePtrLoadEliminationMapsTestStoreFieldOfAnObjectThatCanHaveTheSameMapTest,
    UniquePtrLoadEliminationMapsTestStoreFieldOfAnObjectWhoseMapsAreUnknownTest,
    UniquePtrLoadEliminationMapsTestStoreFieldOfAnObjectWithAnotherMapTest,
    UniquePtrLoadEliminationMapsTestStringsChangeTheirMapsTest,
    UniquePtrLoadEliminationMapsTestTransitionOfAnObjectThatCanBeTheSameTest,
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
use crate::lib::string::string;
use crate::lib::tuple::{TupleNodeMatcherNode, tuple_4};
use crate::lib::utility::pair;
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::{AllocationType, BranchHint, TAGGED_SIZE};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{BranchSemantics, RegionObservability};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::BaseTaggedness;
use crate::src::compiler::heap_refs::{MapRef, OptionalMapRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::make_ref_handle;
use crate::src::compiler::load_elimination::LoadElimination;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{
    CheckMapsFlag, ConstFieldInfo, ElementAccess, ElementsTransition, ElementsTransitionMode, FieldAccess,
    SimplifiedOperatorBuilder,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::test_::unittests::compiler::graph_reducer_unittest::MockAdvancedReducerEditor;
use crate::test_::unittests::compiler::graph_unittest::TypedGraphTest;
use crate::test_::unittests::compiler::node_test_utils::is_type_guard;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_load_elimination_maps_test, get_type_id_load_elimination_test,
};
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnythingMatcher, N__STATIC, PredicateFormatterFromMatcher,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::{NiceMock, StrictMock};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::MockSpec;
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_eq, expect_eq_2, expect_eq_4,
    expect_eq_5, expect_false, expect_false_2, expect_ne, expect_ne_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTest {
    pub base: TypedGraphTest,
    pub simplified: SimplifiedOperatorBuilder,
    pub jsgraph: JSGraph,
}

rt::derives!(LoadEliminationTest, base: TypedGraphTest);

impl LoadEliminationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedGraphTest::construct(self, 3);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOAD_ELIMINATION_TEST_VTABLE));
        self.simplified.construct(self.zone());
        self.jsgraph.construct(
            TestWithNativeContext::isolate(self),
            self.graph(),
            self.common(),
            Ptr::null(),
            self.simplified(),
            Ptr::null(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOAD_ELIMINATION_TEST_VTABLE));
        self.jsgraph.destroy();
        TypedGraphTest::destroy(self);
    }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph.p() }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.simplified.p() }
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
        type_info: ptr::null(),
        slots: LoadEliminationTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationTestLoadElementAndLoadElementTest {
    pub base: LoadEliminationTest,
}

rt::derives!(LoadEliminationTestLoadElementAndLoadElementTest, base: LoadEliminationTest);

impl LoadEliminationTestLoadElementAndLoadElementTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let mut effect = self.graph().start();
        let control = self.graph().start();
        let index = self.parameter_type(Type::unsigned_small(), 1);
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
            load_elimination = LoadElimination::new(editor.cast(), self.broker(), self.jsgraph(), self.zone())
        );
        load_elimination.reduce(self.graph().start());
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().load_element(access.p()),
            object,
            index,
            effect,
            control,
        );
        let load1 = effect;
        load_elimination.reduce(load1);
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().load_element(access.p()),
            object,
            index,
            effect,
            control,
        );
        let load2 = effect;
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(load2);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(load1);
            let a_2 = t_2.live();
            rt::temp!(t_3, Matcher<Ptr<Node>>);
            t_3.p().construct_from_value(load1);
            let a_3 = t_3.live();
            rt::temp!(t_4, Matcher<Ptr<Node>>);
            t_4.p().construct_from_value_void::<AnythingMatcher>(N__STATIC.p());
            rt::temp!(t_5, MockSpec<TupleNodeMatcherNode>);
            editor.gmock_replace_with_value(t_5.p(), a, a_2, a_3, t_4.live());
            t_5.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, function_9<*mut Node, *mut Node, *mut Node, *mut Node>>(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 60, c"editor".p(), c"ReplaceWithValue(load2, load1, load1, _)".p());
        }
        let r = load_elimination.reduce(load2);
        assert_true!(r.changed(), c"../../test/unittests/compiler/load-elimination-unittest.cc", c"r.Changed()", 62);
        expect_eq_5!(
            load1.p(),
            Ptr::to(&mut r.replacement()),
            c"load1",
            c"r.replacement()",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            63
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoadElementAndLoadElement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 41)).0), get_type_id_load_elimination_test(), SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 41), SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 41), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationTestLoadElementAndLoadElementTest>(TestFactoryImpl::<LoadEliminationTestLoadElementAndLoadElementTest>::new_load_elimination_test_load_element_and_load_element_test())).0).release().cast())
    };
}

impl LoadEliminationTestLoadElementAndLoadElementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_TEST_LOAD_ELEMENT_AND_LOAD_ELEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoadEliminationTestLoadElementAndLoadElementTestVtable {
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
pub struct LoadEliminationTestStoreElementAndLoadElementTest {
    pub base: LoadEliminationTest,
}

rt::derives!(LoadEliminationTestStoreElementAndLoadElementTest, base: LoadEliminationTest);

impl LoadEliminationTestStoreElementAndLoadElementTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let mut effect = self.graph().start();
        let control = self.graph().start();
        let index = self.parameter_type(Type::unsigned_small(), 1);
        let value = self.parameter_type(Type::any(), 2);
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
            load_elimination = LoadElimination::new(editor.cast(), self.broker(), self.jsgraph(), self.zone())
        );
        load_elimination.reduce(self.graph().start());
        effect = self.graph().new_node_with_5_nodes(
            self.simplified().store_element(access.p()),
            object,
            index,
            value,
            effect,
            control,
        );
        let store = effect;
        load_elimination.reduce(store);
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().load_element(access.p()),
            object,
            index,
            effect,
            control,
        );
        let load = effect;
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(load);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(value);
            let a_2 = t_2.live();
            rt::temp!(t_3, Matcher<Ptr<Node>>);
            t_3.p().construct_from_value(store);
            let a_3 = t_3.live();
            rt::temp!(t_4, Matcher<Ptr<Node>>);
            t_4.p().construct_from_value_void::<AnythingMatcher>(N__STATIC.p());
            rt::temp!(t_5, MockSpec<TupleNodeMatcherNode>);
            editor.gmock_replace_with_value(t_5.p(), a, a_2, a_3, t_4.live());
            t_5.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, function_9<*mut Node, *mut Node, *mut Node, *mut Node>>(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 87, c"editor".p(), c"ReplaceWithValue(load, value, store, _)".p());
        }
        let r = load_elimination.reduce(load);
        assert_true!(r.changed(), c"../../test/unittests/compiler/load-elimination-unittest.cc", c"r.Changed()", 89);
        expect_eq_5!(
            value.p(),
            Ptr::to(&mut r.replacement()),
            c"value",
            c"r.replacement()",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            90
        );
    }
}

pub static LOAD_ELIMINATION_TEST_STORE_ELEMENT_AND_LOAD_ELEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_store_element_and_load_element_test_test_info() {
    *LOAD_ELIMINATION_TEST_STORE_ELEMENT_AND_LOAD_ELEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"StoreElementAndLoadElement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 66)).0), get_type_id_load_elimination_test(), SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 66), SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 66), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationTestStoreElementAndLoadElementTest>(TestFactoryImpl::<LoadEliminationTestStoreElementAndLoadElementTest>::new_load_elimination_test_store_element_and_load_element_test())).0).release().cast())
    };
}

impl LoadEliminationTestStoreElementAndLoadElementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_TEST_STORE_ELEMENT_AND_LOAD_ELEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoadEliminationTestStoreElementAndLoadElementTestVtable {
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
pub struct LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest {
    pub base: LoadEliminationTest,
}

rt::derives!(LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest, base: LoadEliminationTest);

impl LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let mut effect = self.graph().start();
        let control = self.graph().start();
        let index = self.parameter_type(Type::unsigned_small(), 1);
        let value = self.parameter_type(Type::any(), 2);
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
            load_elimination = LoadElimination::new(editor.cast(), self.broker(), self.jsgraph(), self.zone())
        );
        load_elimination.reduce(self.graph().start());
        effect = self.graph().new_node_with_5_nodes(
            self.simplified().store_element(access.p()),
            object,
            index,
            value,
            effect,
            control,
        );
        let store1 = effect;
        load_elimination.reduce(store1);
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(
                Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                true,
            ),
            object,
            value,
            effect,
            control,
        );
        let store2 = effect;
        load_elimination.reduce(store2);
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().load_element(access.p()),
            object,
            index,
            effect,
            control,
        );
        let load = effect;
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(load);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(value);
            let a_2 = t_2.live();
            rt::temp!(t_3, Matcher<Ptr<Node>>);
            t_3.p().construct_from_value(store2);
            let a_3 = t_3.live();
            rt::temp!(t_4, Matcher<Ptr<Node>>);
            t_4.p().construct_from_value_void::<AnythingMatcher>(N__STATIC.p());
            rt::temp!(t_5, MockSpec<TupleNodeMatcherNode>);
            editor.gmock_replace_with_value(t_5.p(), a, a_2, a_3, t_4.live());
            t_5.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, function_9<*mut Node, *mut Node, *mut Node, *mut Node>>(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 119, c"editor".p(), c"ReplaceWithValue(load, value, store2, _)".p());
        }
        let r = load_elimination.reduce(load);
        assert_true!(r.changed(), c"../../test/unittests/compiler/load-elimination-unittest.cc", c"r.Changed()", 121);
        expect_eq_5!(
            value.p(),
            Ptr::to(&mut r.replacement()),
            c"value",
            c"r.replacement()",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            122
        );
    }
}

pub static LOAD_ELIMINATION_TEST_STORE_ELEMENT_AND_STORE_FIELD_AND_LOAD_ELEMENT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_store_element_and_store_field_and_load_element_test_test_info() {
    *LOAD_ELIMINATION_TEST_STORE_ELEMENT_AND_STORE_FIELD_AND_LOAD_ELEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"StoreElementAndStoreFieldAndLoadElement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 93)).0), get_type_id_load_elimination_test(), SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 93), SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 93), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest>(TestFactoryImpl::<LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest>::new_load_elimination_test_store_element_and_store_field_and_load_element_test())).0).release().cast())
    };
}

impl LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_TEST_STORE_ELEMENT_AND_STORE_FIELD_AND_LOAD_ELEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoadEliminationTestStoreElementAndStoreFieldAndLoadElementTestVtable {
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
pub struct LoadEliminationTestLoadFieldAndLoadFieldTest {
    pub base: LoadEliminationTest,
}

rt::derives!(LoadEliminationTestLoadFieldAndLoadFieldTest, base: LoadEliminationTest);

impl LoadEliminationTestLoadFieldAndLoadFieldTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let mut effect = self.graph().start();
        let control = self.graph().start();
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::new(),
                OptionalMapRef::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                Ptr::null(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                SharedFlag::new(false)
            )
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(editor.cast(), self.broker(), self.jsgraph(), self.zone())
        );
        load_elimination.reduce(self.graph().start());
        effect = self.graph().new_node_with_3_nodes(self.simplified().load_field(access), object, effect, control);
        let load1 = effect;
        load_elimination.reduce(load1);
        effect = self.graph().new_node_with_3_nodes(self.simplified().load_field(access), object, effect, control);
        let load2 = effect;
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(load2);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(load1);
            let a_2 = t_2.live();
            rt::temp!(t_3, Matcher<Ptr<Node>>);
            t_3.p().construct_from_value(load1);
            let a_3 = t_3.live();
            rt::temp!(t_4, Matcher<Ptr<Node>>);
            t_4.p().construct_from_value_void::<AnythingMatcher>(N__STATIC.p());
            rt::temp!(t_5, MockSpec<TupleNodeMatcherNode>);
            editor.gmock_replace_with_value(t_5.p(), a, a_2, a_3, t_4.live());
            t_5.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, function_9<*mut Node, *mut Node, *mut Node, *mut Node>>(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 145, c"editor".p(), c"ReplaceWithValue(load2, load1, load1, _)".p());
        }
        let r = load_elimination.reduce(load2);
        assert_true!(r.changed(), c"../../test/unittests/compiler/load-elimination-unittest.cc", c"r.Changed()", 147);
        expect_eq_5!(
            load1.p(),
            Ptr::to(&mut r.replacement()),
            c"load1",
            c"r.replacement()",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            148
        );
    }
}

pub static LOAD_ELIMINATION_TEST_LOAD_FIELD_AND_LOAD_FIELD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_load_field_and_load_field_test_test_info() {
    *LOAD_ELIMINATION_TEST_LOAD_FIELD_AND_LOAD_FIELD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoadFieldAndLoadField".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 125)).0), get_type_id_load_elimination_test(), SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 125), SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 125), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationTestLoadFieldAndLoadFieldTest>(TestFactoryImpl::<LoadEliminationTestLoadFieldAndLoadFieldTest>::new_load_elimination_test_load_field_and_load_field_test())).0).release().cast())
    };
}

impl LoadEliminationTestLoadFieldAndLoadFieldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_TEST_LOAD_FIELD_AND_LOAD_FIELD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoadEliminationTestLoadFieldAndLoadFieldTestVtable {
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
pub struct LoadEliminationTestStoreFieldAndLoadFieldTest {
    pub base: LoadEliminationTest,
}

rt::derives!(LoadEliminationTestStoreFieldAndLoadFieldTest, base: LoadEliminationTest);

impl LoadEliminationTestStoreFieldAndLoadFieldTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let value = self.parameter_type(Type::any(), 1);
        let mut effect = self.graph().start();
        let control = self.graph().start();
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::new(),
                OptionalMapRef::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                Ptr::null(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                SharedFlag::new(false)
            )
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(editor.cast(), self.broker(), self.jsgraph(), self.zone())
        );
        load_elimination.reduce(self.graph().start());
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(access, true),
            object,
            value,
            effect,
            control,
        );
        let store = effect;
        load_elimination.reduce(store);
        effect = self.graph().new_node_with_3_nodes(self.simplified().load_field(access), object, effect, control);
        let load = effect;
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(load);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(value);
            let a_2 = t_2.live();
            rt::temp!(t_3, Matcher<Ptr<Node>>);
            t_3.p().construct_from_value(store);
            let a_3 = t_3.live();
            rt::temp!(t_4, Matcher<Ptr<Node>>);
            t_4.p().construct_from_value_void::<AnythingMatcher>(N__STATIC.p());
            rt::temp!(t_5, MockSpec<TupleNodeMatcherNode>);
            editor.gmock_replace_with_value(t_5.p(), a, a_2, a_3, t_4.live());
            t_5.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, function_9<*mut Node, *mut Node, *mut Node, *mut Node>>(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 171, c"editor".p(), c"ReplaceWithValue(load, value, store, _)".p());
        }
        let r = load_elimination.reduce(load);
        assert_true!(r.changed(), c"../../test/unittests/compiler/load-elimination-unittest.cc", c"r.Changed()", 173);
        expect_eq_5!(
            value.p(),
            Ptr::to(&mut r.replacement()),
            c"value",
            c"r.replacement()",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            174
        );
    }
}

pub static LOAD_ELIMINATION_TEST_STORE_FIELD_AND_LOAD_FIELD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_store_field_and_load_field_test_test_info() {
    *LOAD_ELIMINATION_TEST_STORE_FIELD_AND_LOAD_FIELD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"StoreFieldAndLoadField".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 151)).0), get_type_id_load_elimination_test(), SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 151), SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 151), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationTestStoreFieldAndLoadFieldTest>(TestFactoryImpl::<LoadEliminationTestStoreFieldAndLoadFieldTest>::new_load_elimination_test_store_field_and_load_field_test())).0).release().cast())
    };
}

impl LoadEliminationTestStoreFieldAndLoadFieldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_TEST_STORE_FIELD_AND_LOAD_FIELD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoadEliminationTestStoreFieldAndLoadFieldTestVtable {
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
pub struct LoadEliminationTestStoreFieldAndKillFieldsTest {
    pub base: LoadEliminationTest,
}

rt::derives!(LoadEliminationTestStoreFieldAndKillFieldsTest, base: LoadEliminationTest);

impl LoadEliminationTestStoreFieldAndKillFieldsTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let value = self.parameter_type(Type::any(), 1);
        let mut effect = self.graph().start();
        let control = self.graph().start();
        rt::local!(
            access1 = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::new(),
                OptionalMapRef::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                Ptr::null(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                SharedFlag::new(false)
            )
        );
        // Offset that out of field cache size.
        rt::local!(
            access2 = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                2048 * TAGGED_SIZE,
                MaybeHandle::new(),
                OptionalMapRef::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                Ptr::null(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                SharedFlag::new(false)
            )
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(editor.cast(), self.broker(), self.jsgraph(), self.zone())
        );
        load_elimination.reduce(self.graph().start());
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(access1, true),
            object,
            value,
            effect,
            control,
        );
        let store1 = effect;
        load_elimination.reduce(store1);
        // Invalidate caches of object.
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(access2, true),
            object,
            value,
            effect,
            control,
        );
        let store2 = effect;
        load_elimination.reduce(store2);
        let store3 = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(access1, true),
            object,
            value,
            effect,
            control,
        );
        let r = load_elimination.reduce(store3);
        // store3 shall not be replaced, since caches were invalidated.
        expect_eq_5!(
            store3.p(),
            Ptr::to(&mut r.replacement()),
            c"store3",
            c"r.replacement()",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            214
        );
    }
}

pub static LOAD_ELIMINATION_TEST_STORE_FIELD_AND_KILL_FIELDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_store_field_and_kill_fields_test_test_info() {
    *LOAD_ELIMINATION_TEST_STORE_FIELD_AND_KILL_FIELDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"StoreFieldAndKillFields".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 177)).0), get_type_id_load_elimination_test(), SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 177), SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 177), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationTestStoreFieldAndKillFieldsTest>(TestFactoryImpl::<LoadEliminationTestStoreFieldAndKillFieldsTest>::new_load_elimination_test_store_field_and_kill_fields_test())).0).release().cast())
    };
}

impl LoadEliminationTestStoreFieldAndKillFieldsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_TEST_STORE_FIELD_AND_KILL_FIELDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoadEliminationTestStoreFieldAndKillFieldsTestVtable {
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
pub struct LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest {
    pub base: LoadEliminationTest,
}

rt::derives!(LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest, base: LoadEliminationTest);

impl LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let value = self.parameter_type(Type::any(), 1);
        let index = self.parameter_type(Type::unsigned_small(), 2);
        let mut effect = self.graph().start();
        let control = self.graph().start();
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::new(),
                OptionalMapRef::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                Ptr::null(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                SharedFlag::new(false)
            )
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(editor.cast(), self.broker(), self.jsgraph(), self.zone())
        );
        load_elimination.reduce(self.graph().start());
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(access, true),
            object,
            value,
            effect,
            control,
        );
        let store1 = effect;
        load_elimination.reduce(store1);
        effect = self.graph().new_node_with_5_nodes(
            self.simplified().store_element(Ptr::to(&mut AccessBuilder::for_fixed_array_element())),
            object,
            index,
            object,
            effect,
            control,
        );
        let store2 = effect;
        load_elimination.reduce(store2);
        effect = self.graph().new_node_with_3_nodes(self.simplified().load_field(access), object, effect, control);
        let load = effect;
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(load);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(value);
            let a_2 = t_2.live();
            rt::temp!(t_3, Matcher<Ptr<Node>>);
            t_3.p().construct_from_value(store2);
            let a_3 = t_3.live();
            rt::temp!(t_4, Matcher<Ptr<Node>>);
            t_4.p().construct_from_value_void::<AnythingMatcher>(N__STATIC.p());
            rt::temp!(t_5, MockSpec<TupleNodeMatcherNode>);
            editor.gmock_replace_with_value(t_5.p(), a, a_2, a_3, t_4.live());
            t_5.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, function_9<*mut Node, *mut Node, *mut Node, *mut Node>>(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 243, c"editor".p(), c"ReplaceWithValue(load, value, store2, _)".p());
        }
        let r = load_elimination.reduce(load);
        assert_true!(r.changed(), c"../../test/unittests/compiler/load-elimination-unittest.cc", c"r.Changed()", 245);
        expect_eq_5!(
            value.p(),
            Ptr::to(&mut r.replacement()),
            c"value",
            c"r.replacement()",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            246
        );
    }
}

pub static LOAD_ELIMINATION_TEST_STORE_FIELD_AND_STORE_ELEMENT_AND_LOAD_FIELD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_store_field_and_store_element_and_load_field_test_test_info() {
    *LOAD_ELIMINATION_TEST_STORE_FIELD_AND_STORE_ELEMENT_AND_LOAD_FIELD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"StoreFieldAndStoreElementAndLoadField".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 217)).0), get_type_id_load_elimination_test(), SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 217), SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 217), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest>(TestFactoryImpl::<LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest>::new_load_elimination_test_store_field_and_store_element_and_load_field_test())).0).release().cast())
    };
}

impl LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_TEST_STORE_FIELD_AND_STORE_ELEMENT_AND_LOAD_FIELD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoadEliminationTestStoreFieldAndStoreElementAndLoadFieldTestVtable {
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
pub struct LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest {
    pub base: LoadEliminationTest,
}

rt::derives!(LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest, base: LoadEliminationTest);

impl LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let index = self.parameter_type(Type::unsigned_small(), 1);
        let check = self.parameter_type(Type::boolean(), 2);
        let mut effect = self.graph().start();
        let mut control = self.graph().start();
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
            load_elimination = LoadElimination::new(editor.cast(), self.broker(), self.jsgraph(), self.zone())
        );
        load_elimination.reduce(self.graph().start());
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let etrue = self.graph().new_node_with_4_nodes(
            self.simplified().load_element(access.p()),
            object,
            index,
            effect,
            if_true,
        );
        load_elimination.reduce(etrue);
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let efalse = effect;
        control = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
        effect = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue, efalse, control);
        load_elimination.reduce(effect);
        let load = self.graph().new_node_with_4_nodes(
            self.simplified().load_element(access.p()),
            object,
            index,
            effect,
            control,
        );
        let r = load_elimination.reduce(load);
        assert_true!(r.changed(), c"../../test/unittests/compiler/load-elimination-unittest.cc", c"r.Changed()", 280);
        expect_eq_5!(
            load.p(),
            Ptr::to(&mut r.replacement()),
            c"load",
            c"r.replacement()",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            281
        );
    }
}

pub static LOAD_ELIMINATION_TEST_LOAD_ELEMENT_ON_TRUE_BRANCH_OF_DIAMOND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_load_element_on_true_branch_of_diamond_test_test_info() {
    *LOAD_ELIMINATION_TEST_LOAD_ELEMENT_ON_TRUE_BRANCH_OF_DIAMOND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoadElementOnTrueBranchOfDiamond".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 249)).0), get_type_id_load_elimination_test(), SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 249), SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 249), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationTestLoadElementOnTrueBranchOfDiamondTest>(TestFactoryImpl::<LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest>::new_load_elimination_test_load_element_on_true_branch_of_diamond_test())).0).release().cast())
    };
}

impl LoadEliminationTestLoadElementOnTrueBranchOfDiamondTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_TEST_LOAD_ELEMENT_ON_TRUE_BRANCH_OF_DIAMOND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoadEliminationTestLoadElementOnTrueBranchOfDiamondTestVtable {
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
pub struct LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest {
    pub base: LoadEliminationTest,
}

rt::derives!(LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest, base: LoadEliminationTest);

impl LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let index = self.parameter_type(Type::unsigned_small(), 1);
        let check = self.parameter_type(Type::boolean(), 2);
        let mut effect = self.graph().start();
        let mut control = self.graph().start();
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
            load_elimination = LoadElimination::new(editor.cast(), self.broker(), self.jsgraph(), self.zone())
        );
        load_elimination.reduce(self.graph().start());
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let etrue = effect;
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let efalse = self.graph().new_node_with_4_nodes(
            self.simplified().load_element(access.p()),
            object,
            index,
            effect,
            if_false,
        );
        load_elimination.reduce(efalse);
        control = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
        effect = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue, efalse, control);
        load_elimination.reduce(effect);
        let load = self.graph().new_node_with_4_nodes(
            self.simplified().load_element(access.p()),
            object,
            index,
            effect,
            control,
        );
        let r = load_elimination.reduce(load);
        assert_true!(r.changed(), c"../../test/unittests/compiler/load-elimination-unittest.cc", c"r.Changed()", 315);
        expect_eq_5!(
            load.p(),
            Ptr::to(&mut r.replacement()),
            c"load",
            c"r.replacement()",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            316
        );
    }
}

pub static LOAD_ELIMINATION_TEST_LOAD_ELEMENT_ON_FALSE_BRANCH_OF_DIAMOND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_load_element_on_false_branch_of_diamond_test_test_info() {
    *LOAD_ELIMINATION_TEST_LOAD_ELEMENT_ON_FALSE_BRANCH_OF_DIAMOND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoadElementOnFalseBranchOfDiamond".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 284)).0), get_type_id_load_elimination_test(), SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 284), SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 284), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationTestLoadElementOnFalseBranchOfDiamondTest>(TestFactoryImpl::<LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest>::new_load_elimination_test_load_element_on_false_branch_of_diamond_test())).0).release().cast())
    };
}

impl LoadEliminationTestLoadElementOnFalseBranchOfDiamondTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_TEST_LOAD_ELEMENT_ON_FALSE_BRANCH_OF_DIAMOND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoadEliminationTestLoadElementOnFalseBranchOfDiamondTestVtable {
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
pub struct LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest {
    pub base: LoadEliminationTest,
}

rt::derives!(LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest, base: LoadEliminationTest);

impl LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let check = self.parameter_type(Type::boolean(), 1);
        let mut effect = self.graph().start();
        let mut control = self.graph().start();
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::new(),
                OptionalMapRef::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                Ptr::null(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                SharedFlag::new(false)
            )
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(editor.cast(), self.broker(), self.jsgraph(), self.zone())
        );
        load_elimination.reduce(self.graph().start());
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let etrue = effect;
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let efalse = self.graph().new_node_with_3_nodes(self.simplified().load_field(access), object, effect, if_false);
        load_elimination.reduce(efalse);
        control = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
        effect = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue, efalse, control);
        load_elimination.reduce(effect);
        let load = self.graph().new_node_with_3_nodes(self.simplified().load_field(access), object, effect, control);
        let r = load_elimination.reduce(load);
        assert_true!(r.changed(), c"../../test/unittests/compiler/load-elimination-unittest.cc", c"r.Changed()", 351);
        expect_eq_5!(
            load.p(),
            Ptr::to(&mut r.replacement()),
            c"load",
            c"r.replacement()",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            352
        );
    }
}

pub static LOAD_ELIMINATION_TEST_LOAD_FIELD_ON_FALSE_BRANCH_OF_DIAMOND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_load_field_on_false_branch_of_diamond_test_test_info() {
    *LOAD_ELIMINATION_TEST_LOAD_FIELD_ON_FALSE_BRANCH_OF_DIAMOND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoadFieldOnFalseBranchOfDiamond".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 319)).0), get_type_id_load_elimination_test(), SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 319), SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 319), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest>(TestFactoryImpl::<LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest>::new_load_elimination_test_load_field_on_false_branch_of_diamond_test())).0).release().cast())
    };
}

impl LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_TEST_LOAD_FIELD_ON_FALSE_BRANCH_OF_DIAMOND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoadEliminationTestLoadFieldOnFalseBranchOfDiamondTestVtable {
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
pub struct LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest {
    pub base: LoadEliminationTest,
}

rt::derives!(LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest, base: LoadEliminationTest);

impl LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let check = self.parameter_type(Type::boolean(), 1);
        let mut effect = self.graph().start();
        let mut control = self.graph().start();
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::new(),
                OptionalMapRef::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                Ptr::null(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                SharedFlag::new(false)
            )
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(editor.cast(), self.broker(), self.jsgraph(), self.zone())
        );
        load_elimination.reduce(self.graph().start());
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let etrue = self.graph().new_node_with_3_nodes(self.simplified().load_field(access), object, effect, if_true);
        load_elimination.reduce(etrue);
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let efalse = effect;
        control = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
        effect = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue, efalse, control);
        load_elimination.reduce(effect);
        let load = self.graph().new_node_with_3_nodes(self.simplified().load_field(access), object, effect, control);
        let r = load_elimination.reduce(load);
        assert_true!(r.changed(), c"../../test/unittests/compiler/load-elimination-unittest.cc", c"r.Changed()", 387);
        expect_eq_5!(
            load.p(),
            Ptr::to(&mut r.replacement()),
            c"load",
            c"r.replacement()",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            388
        );
    }
}

pub static LOAD_ELIMINATION_TEST_LOAD_FIELD_ON_TRUE_BRANCH_OF_DIAMOND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_load_field_on_true_branch_of_diamond_test_test_info() {
    *LOAD_ELIMINATION_TEST_LOAD_FIELD_ON_TRUE_BRANCH_OF_DIAMOND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoadFieldOnTrueBranchOfDiamond".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 355)).0), get_type_id_load_elimination_test(), SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 355), SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 355), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest>(TestFactoryImpl::<LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest>::new_load_elimination_test_load_field_on_true_branch_of_diamond_test())).0).release().cast())
    };
}

impl LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_TEST_LOAD_FIELD_ON_TRUE_BRANCH_OF_DIAMOND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoadEliminationTestLoadFieldOnTrueBranchOfDiamondTestVtable {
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
pub struct LoadEliminationTestLoadFieldWithTypeMismatchTest {
    pub base: LoadEliminationTest,
}

rt::derives!(LoadEliminationTestLoadFieldWithTypeMismatchTest, base: LoadEliminationTest);

impl LoadEliminationTestLoadFieldWithTypeMismatchTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let value = self.parameter_type(Type::signed32(), 1);
        let mut effect = self.graph().start();
        let control = self.graph().start();
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::new(),
                OptionalMapRef::new(),
                Type::unsigned31(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                Ptr::null(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                SharedFlag::new(false)
            )
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(editor.cast(), self.broker(), self.jsgraph(), self.zone())
        );
        load_elimination.reduce(self.graph().start());
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(access, true),
            object,
            value,
            effect,
            control,
        );
        load_elimination.reduce(effect);
        let load = self.graph().new_node_with_3_nodes(self.simplified().load_field(access), object, effect, control);
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(load);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(value);
            let a_2 = t_2.live();
            rt::temp!(t_4, Matcher<Ptr<Node>>);
            t_4.p().construct_from_value_void::<AnythingMatcher>(N__STATIC.p());
            rt::temp!(t_3, Matcher<Ptr<Node>>);
            is_type_guard(t_3.p(), a_2, t_4.live());
            let a_3 = t_3.live();
            rt::temp!(t_5, Matcher<Ptr<Node>>);
            t_5.p().construct_from_value_void::<AnythingMatcher>(N__STATIC.p());
            let a_4 = t_5.live();
            rt::temp!(t_6, Matcher<Ptr<Node>>);
            t_6.p().construct_from_value_void::<AnythingMatcher>(N__STATIC.p());
            rt::temp!(t_7, MockSpec<TupleNodeMatcherNode>);
            editor.gmock_replace_with_value(t_7.p(), a, a_3, a_4, t_6.live());
            t_7.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, function_9<*mut Node, *mut Node, *mut Node, *mut Node>>(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 412, c"editor".p(), c"ReplaceWithValue(load, IsTypeGuard(value, _), _, _)".p());
        }
        let r = load_elimination.reduce(load);
        assert_true!(r.changed(), c"../../test/unittests/compiler/load-elimination-unittest.cc", c"r.Changed()", 414);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(value));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_2 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_type_guard(t, t_2));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_4 = make_predicate_formatter_from_matcher(t_3)
            );
            t_4.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/load-elimination-unittest.cc".p(),
                    415,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static LOAD_ELIMINATION_TEST_LOAD_FIELD_WITH_TYPE_MISMATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_load_field_with_type_mismatch_test_test_info() {
    *LOAD_ELIMINATION_TEST_LOAD_FIELD_WITH_TYPE_MISMATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoadFieldWithTypeMismatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 391)).0), get_type_id_load_elimination_test(), SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 391), SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 391), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationTestLoadFieldWithTypeMismatchTest>(TestFactoryImpl::<LoadEliminationTestLoadFieldWithTypeMismatchTest>::new_load_elimination_test_load_field_with_type_mismatch_test())).0).release().cast())
    };
}

impl LoadEliminationTestLoadFieldWithTypeMismatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_TEST_LOAD_FIELD_WITH_TYPE_MISMATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoadEliminationTestLoadFieldWithTypeMismatchTestVtable {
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
pub struct LoadEliminationTestLoadElementWithTypeMismatchTest {
    pub base: LoadEliminationTest,
}

rt::derives!(LoadEliminationTestLoadElementWithTypeMismatchTest, base: LoadEliminationTest);

impl LoadEliminationTestLoadElementWithTypeMismatchTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let index = self.parameter_type(Type::unsigned_small(), 1);
        let value = self.parameter_type(Type::signed32(), 2);
        let mut effect = self.graph().start();
        let control = self.graph().start();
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
            load_elimination = LoadElimination::new(editor.cast(), self.broker(), self.jsgraph(), self.zone())
        );
        load_elimination.reduce(self.graph().start());
        effect = self.graph().new_node_with_5_nodes(
            self.simplified().store_element(access.p()),
            object,
            index,
            value,
            effect,
            control,
        );
        load_elimination.reduce(effect);
        let load = self.graph().new_node_with_4_nodes(
            self.simplified().load_element(access.p()),
            object,
            index,
            effect,
            control,
        );
        let r = load_elimination.reduce(load);
        assert_true!(r.changed(), c"../../test/unittests/compiler/load-elimination-unittest.cc", c"r.Changed()", 439);
        expect_eq_5!(
            load.p(),
            Ptr::to(&mut r.replacement()),
            c"load",
            c"r.replacement()",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            440
        );
    }
}

pub static LOAD_ELIMINATION_TEST_LOAD_ELEMENT_WITH_TYPE_MISMATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_load_element_with_type_mismatch_test_test_info() {
    *LOAD_ELIMINATION_TEST_LOAD_ELEMENT_WITH_TYPE_MISMATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoadElementWithTypeMismatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 418)).0), get_type_id_load_elimination_test(), SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 418), SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 418), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationTestLoadElementWithTypeMismatchTest>(TestFactoryImpl::<LoadEliminationTestLoadElementWithTypeMismatchTest>::new_load_elimination_test_load_element_with_type_mismatch_test())).0).release().cast())
    };
}

impl LoadEliminationTestLoadElementWithTypeMismatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_TEST_LOAD_ELEMENT_WITH_TYPE_MISMATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoadEliminationTestLoadElementWithTypeMismatchTestVtable {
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
pub struct LoadEliminationTestAliasAnalysisForFinishRegionTest {
    pub base: LoadEliminationTest,
}

rt::derives!(LoadEliminationTestAliasAnalysisForFinishRegionTest, base: LoadEliminationTest);

impl LoadEliminationTestAliasAnalysisForFinishRegionTest {
    pub unsafe fn test_body(&self) {
        let value0 = self.parameter_type(Type::signed32(), 0);
        let value1 = self.parameter_type(Type::signed32(), 1);
        let mut effect = self.graph().start();
        let control = self.graph().start();
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::new(),
                OptionalMapRef::new(),
                Type::signed32(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                Ptr::null(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                SharedFlag::new(false)
            )
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        rt::scoped!(
            LoadElimination,
            load_elimination = LoadElimination::new(editor.cast(), self.broker(), self.jsgraph(), self.zone())
        );
        load_elimination.reduce(effect);
        effect =
            self.graph().new_node_with_node(self.common().begin_region(RegionObservability::NotObservable), effect);
        load_elimination.reduce(effect);
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().allocate(Type::any(), AllocationType::Young),
            self.jsgraph().constant_no_hole(16.0),
            effect,
            control,
        );
        let object0 = effect;
        load_elimination.reduce(effect);
        effect = self.graph().new_node_with_2_nodes(self.common().finish_region(), object0, effect);
        let region0 = effect;
        load_elimination.reduce(effect);
        effect =
            self.graph().new_node_with_node(self.common().begin_region(RegionObservability::NotObservable), effect);
        load_elimination.reduce(effect);
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().allocate(Type::any(), AllocationType::Young),
            self.jsgraph().constant_no_hole(16.0),
            effect,
            control,
        );
        let object1 = effect;
        load_elimination.reduce(effect);
        effect = self.graph().new_node_with_2_nodes(self.common().finish_region(), object1, effect);
        let region1 = effect;
        load_elimination.reduce(effect);
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(access, true),
            region0,
            value0,
            effect,
            control,
        );
        load_elimination.reduce(effect);
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(access, true),
            region1,
            value1,
            effect,
            control,
        );
        load_elimination.reduce(effect);
        let load = self.graph().new_node_with_3_nodes(self.simplified().load_field(access), region0, effect, control);
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(load);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(value0);
            let a_2 = t_2.live();
            rt::temp!(t_3, Matcher<Ptr<Node>>);
            t_3.p().construct_from_value(effect);
            let a_3 = t_3.live();
            rt::temp!(t_4, Matcher<Ptr<Node>>);
            t_4.p().construct_from_value_void::<AnythingMatcher>(N__STATIC.p());
            rt::temp!(t_5, MockSpec<TupleNodeMatcherNode>);
            editor.gmock_replace_with_value(t_5.p(), a, a_2, a_3, t_4.live());
            t_5.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, function_9<*mut Node, *mut Node, *mut Node, *mut Node>>(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 494, c"editor".p(), c"ReplaceWithValue(load, value0, effect, _)".p());
        }
        let r = load_elimination.reduce(load);
        assert_true!(r.changed(), c"../../test/unittests/compiler/load-elimination-unittest.cc", c"r.Changed()", 496);
        expect_eq_5!(
            value0.p(),
            Ptr::to(&mut r.replacement()),
            c"value0",
            c"r.replacement()",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            497
        );
    }
}

pub static LOAD_ELIMINATION_TEST_ALIAS_ANALYSIS_FOR_FINISH_REGION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_test_alias_analysis_for_finish_region_test_test_info() {
    *LOAD_ELIMINATION_TEST_ALIAS_ANALYSIS_FOR_FINISH_REGION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AliasAnalysisForFinishRegion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 443)).0), get_type_id_load_elimination_test(), SuiteApiResolver::<LoadEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 443), SuiteApiResolver::<LoadEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 443), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationTestAliasAnalysisForFinishRegionTest>(TestFactoryImpl::<LoadEliminationTestAliasAnalysisForFinishRegionTest>::new_load_elimination_test_alias_analysis_for_finish_region_test())).0).release().cast())
    };
}

impl LoadEliminationTestAliasAnalysisForFinishRegionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_TEST_ALIAS_ANALYSIS_FOR_FINISH_REGION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoadEliminationTestAliasAnalysisForFinishRegionTestVtable {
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

/// What the maps of objects tell.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTest {
    pub base: LoadEliminationTest,
    pub editor: NiceMock,
    pub load_elimination: LoadElimination,
}

rt::derives!(LoadEliminationMapsTest, base: LoadEliminationTest);

impl LoadEliminationMapsTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOAD_ELIMINATION_MAPS_TEST_VTABLE));
        self.load_elimination.destroy();
        self.editor.destroy();
        LoadEliminationTest::destroy(self);
    }
}

/// The end of a chain of effects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestPosition {
    pub effect: Ptr<Node>,
    pub control: Ptr<Node>,
}

impl LoadEliminationMapsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOAD_ELIMINATION_MAPS_TEST_VTABLE));
        self.editor.construct();
        self.m().load_elimination =
            LoadElimination::new(self.editor.p().cast(), self.broker(), self.jsgraph(), self.zone());
        self.load_elimination.reduce(self.graph().start());
    }

    #[inline]
    pub unsafe fn start(&self) -> LoadEliminationMapsTestPosition {
        LoadEliminationMapsTestPosition { effect: self.graph().start(), control: self.graph().start() }
    }

    #[inline]
    pub unsafe fn new_map(&self) -> MapRef {
        make_ref_handle(
            self.broker(),
            self.canonical_handle_handle::<Map>(
                TestWithNativeContext::factory(self).new_contextful_map_for_current_context(
                    instance_types::JS_OBJECT_TYPE,
                    JSObject::HEADER_SIZE,
                    ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                    0,
                    AllocationType::Map,
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn maps(&self, maps: initializer_list<MapRef>) -> ZoneCompactSet<MapRef> {
        ZoneCompactSet::<MapRef>::with_handles(maps, self.zone())
    }

    #[inline]
    pub unsafe fn field() -> FieldAccess {
        rt::local!(
            v = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                TAGGED_SIZE,
                MaybeHandle::new(),
                OptionalMapRef::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::NoWriteBarrier,
                Ptr::null(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                SharedFlag::new(false)
            )
        );
        *v
    }

    /// Adds a node, which load elimination doesn't see yet.
    #[inline]
    pub unsafe fn append_with_3_inputs(
        &self,
        position: Ptr<LoadEliminationMapsTestPosition>,
        op: Ptr<Operator>,
        inputs: Ptr<Node>,
        inputs_2: Ptr<Node>,
        inputs_3: Ptr<Node>,
    ) -> Ptr<Node> {
        position.m().effect =
            self.graph().new_node_with_5_nodes(op, inputs, inputs_2, inputs_3, position.effect, position.control);
        position.effect
    }

    #[inline]
    pub unsafe fn append_with_2_inputs(
        &self,
        position: Ptr<LoadEliminationMapsTestPosition>,
        op: Ptr<Operator>,
        inputs: Ptr<Node>,
        inputs_2: Ptr<Node>,
    ) -> Ptr<Node> {
        position.m().effect =
            self.graph().new_node_with_4_nodes(op, inputs, inputs_2, position.effect, position.control);
        position.effect
    }

    #[inline]
    pub unsafe fn append_with_input(
        &self,
        position: Ptr<LoadEliminationMapsTestPosition>,
        op: Ptr<Operator>,
        inputs: Ptr<Node>,
    ) -> Ptr<Node> {
        position.m().effect = self.graph().new_node_with_3_nodes(op, inputs, position.effect, position.control);
        position.effect
    }

    /// Adds a node. Returns what load elimination replaces it by, if it does.
    #[inline]
    pub unsafe fn add_with_3_inputs(
        &self,
        position: Ptr<LoadEliminationMapsTestPosition>,
        op: Ptr<Operator>,
        inputs: Ptr<Node>,
        inputs_2: Ptr<Node>,
        inputs_3: Ptr<Node>,
    ) -> Ptr<Node> {
        let mut next = *position;
        let node = self.append_with_3_inputs(next.p(), op, inputs, inputs_2, inputs_3);
        let reduction = self.load_elimination.reduce(node);
        if reduction.changed() && reduction.replacement() != node {
            return reduction.replacement();
        }
        *position.m() = next;
        node
    }

    #[inline]
    pub unsafe fn add_with_2_inputs(
        &self,
        position: Ptr<LoadEliminationMapsTestPosition>,
        op: Ptr<Operator>,
        inputs: Ptr<Node>,
        inputs_2: Ptr<Node>,
    ) -> Ptr<Node> {
        let mut next = *position;
        let node = self.append_with_2_inputs(next.p(), op, inputs, inputs_2);
        let reduction = self.load_elimination.reduce(node);
        if reduction.changed() && reduction.replacement() != node {
            return reduction.replacement();
        }
        *position.m() = next;
        node
    }

    #[inline]
    pub unsafe fn add_with_input(
        &self,
        position: Ptr<LoadEliminationMapsTestPosition>,
        op: Ptr<Operator>,
        inputs: Ptr<Node>,
    ) -> Ptr<Node> {
        let mut next = *position;
        let node = self.append_with_input(next.p(), op, inputs);
        let reduction = self.load_elimination.reduce(node);
        if reduction.changed() && reduction.replacement() != node {
            return reduction.replacement();
        }
        *position.m() = next;
        node
    }

    /// Adds a check of maps. Returns whether load elimination removes it.
    #[inline]
    pub unsafe fn check_maps(
        &self,
        position: Ptr<LoadEliminationMapsTestPosition>,
        object: Ptr<Node>,
        maps: ZoneCompactSet<MapRef>,
    ) -> bool {
        let effect = position.effect;
        self.add_with_input(
            position,
            self.simplified().check_maps(
                CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::None),
                maps,
                Ptr::to(&mut FeedbackSource::new()),
            ),
            object,
        ) == effect
    }

    #[inline]
    pub unsafe fn compare_maps(
        &self,
        position: Ptr<LoadEliminationMapsTestPosition>,
        object: Ptr<Node>,
        maps: ZoneCompactSet<MapRef>,
    ) -> Ptr<Node> {
        self.add_with_input(position, self.simplified().compare_maps(maps), object)
    }

    #[inline]
    pub unsafe fn load_field(&self, position: Ptr<LoadEliminationMapsTestPosition>, object: Ptr<Node>) -> Ptr<Node> {
        self.add_with_input(position, self.simplified().load_field(Ptr::to(&mut Self::field())), object)
    }

    #[inline]
    pub unsafe fn store_field(
        &self,
        position: Ptr<LoadEliminationMapsTestPosition>,
        object: Ptr<Node>,
        value: Ptr<Node>,
    ) {
        self.add_with_2_inputs(
            position,
            self.simplified().store_field(Ptr::to(&mut Self::field()), true),
            object,
            value,
        );
    }

    #[inline]
    pub unsafe fn transition(
        &self,
        position: Ptr<LoadEliminationMapsTestPosition>,
        object: Ptr<Node>,
        source: MapRef,
        target: MapRef,
    ) {
        self.add_with_input(
            position,
            self.simplified().transition_elements_kind(ElementsTransition::new(
                ElementsTransitionMode::FastTransition,
                source,
                target,
            )),
            object,
        );
    }

    /// Two positions behind a branch on {condition}.
    #[inline]
    pub unsafe fn branch(
        &self,
        position: Ptr<LoadEliminationMapsTestPosition>,
        condition: Ptr<Node>,
    ) -> pair<LoadEliminationMapsTestPosition, LoadEliminationMapsTestPosition> {
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            condition,
            position.control,
        );
        pair::with_t1(
            LoadEliminationMapsTestPosition {
                effect: position.effect,
                control: self.graph().new_node_with_node(self.common().if_true(), branch),
            },
            LoadEliminationMapsTestPosition {
                effect: position.effect,
                control: self.graph().new_node_with_node(self.common().if_false(), branch),
            },
        )
    }

    #[inline]
    pub unsafe fn merge(
        &self,
        a: Ptr<LoadEliminationMapsTestPosition>,
        b: Ptr<LoadEliminationMapsTestPosition>,
    ) -> LoadEliminationMapsTestPosition {
        let control = self.graph().new_node_with_2_nodes(self.common().merge(2), a.control, b.control);
        LoadEliminationMapsTestPosition {
            effect: self.graph().new_node_with_3_nodes(self.common().effect_phi(2), a.effect, b.effect, control),
            control,
        }
    }

    /// The head of a loop, whose end is its entry until {close_loop}.
    #[inline]
    pub unsafe fn loop_(&self, entry: Ptr<LoadEliminationMapsTestPosition>) -> LoadEliminationMapsTestPosition {
        let control = self.graph().new_node_with_2_nodes(
            self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
            entry.control,
            entry.control,
        );
        LoadEliminationMapsTestPosition {
            effect: self.graph().new_node_with_3_nodes(
                self.common().effect_phi(2),
                entry.effect,
                entry.effect,
                control,
            ),
            control,
        }
    }

    #[inline]
    pub unsafe fn close_loop(
        &self,
        head: Ptr<LoadEliminationMapsTestPosition>,
        end: Ptr<LoadEliminationMapsTestPosition>,
    ) {
        head.control.replace_input(1, end.control);
        head.effect.replace_input(1, end.effect);
        self.load_elimination.reduce(head.effect);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationMapsTest),
    pub delete: unsafe fn(*mut LoadEliminationMapsTest),
    pub set_up: unsafe fn(*mut LoadEliminationMapsTest),
    pub tear_down: unsafe fn(*mut LoadEliminationMapsTest),
    pub test_body: unsafe fn(*mut LoadEliminationMapsTest),
    pub setup: unsafe fn(*mut LoadEliminationMapsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_MAPS_TEST_VTABLE: rt::Const<(rt::VTable<LoadEliminationMapsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoadEliminationMapsTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestMergeKeepsTheMapsOfBothSidesTest {
    pub base: LoadEliminationMapsTest,
}

rt::derives!(LoadEliminationMapsTestMergeKeepsTheMapsOfBothSidesTest, base: LoadEliminationMapsTest);

impl LoadEliminationMapsTestMergeKeepsTheMapsOfBothSidesTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let a = self.new_map();
        let b = self.new_map();
        let pair { first: mut left, second: mut right } =
            self.branch(Ptr::to(&mut self.start()), self.parameter_type(Type::boolean(), 1));
        expect_false!(
            self.check_maps(left.p(), object, self.maps(initializer_list::of(&[a]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&left, object, Maps({a}))",
            622
        );
        expect_false!(
            self.check_maps(right.p(), object, self.maps(initializer_list::of(&[b]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&right, object, Maps({b}))",
            623
        );
        let mut position = self.merge(left.p(), right.p());
        self.load_elimination.reduce(position.effect);
        expect_true!(
            self.check_maps(position.p(), object, self.maps(initializer_list::of(&[a, b]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object, Maps({a, b}))",
            627
        );
        expect_true!(
            self.check_maps(position.p(), object, self.maps(initializer_list::of(&[a, b, self.new_map()]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object, Maps({a, b, NewMap()}))",
            628
        );
        expect_false!(
            self.check_maps(position.p(), object, self.maps(initializer_list::of(&[b]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object, Maps({b}))",
            629
        );
        expect_true_2!(
            self.check_maps(position.p(), object, self.maps(initializer_list::of(&[b]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object, Maps({b}))",
            630
        );
    }
}

pub static LOAD_ELIMINATION_MAPS_TEST_MERGE_KEEPS_THE_MAPS_OF_BOTH_SIDES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_maps_test_merge_keeps_the_maps_of_both_sides_test_test_info() {
    *LOAD_ELIMINATION_MAPS_TEST_MERGE_KEEPS_THE_MAPS_OF_BOTH_SIDES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationMapsTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeKeepsTheMapsOfBothSides".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 617)).0), get_type_id_load_elimination_maps_test(), SuiteApiResolver::<LoadEliminationMapsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 617), SuiteApiResolver::<LoadEliminationMapsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 617), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationMapsTestMergeKeepsTheMapsOfBothSidesTest>(TestFactoryImpl::<LoadEliminationMapsTestMergeKeepsTheMapsOfBothSidesTest>::new_load_elimination_maps_test_merge_keeps_the_maps_of_both_sides_test())).0).release().cast())
    };
}

impl LoadEliminationMapsTestMergeKeepsTheMapsOfBothSidesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_MAPS_TEST_MERGE_KEEPS_THE_MAPS_OF_BOTH_SIDES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationMapsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestMergeKeepsTheMapsOfBothSidesTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationMapsTestMergeKeepsTheMapsOfBothSidesTest),
    pub delete: unsafe fn(*mut LoadEliminationMapsTestMergeKeepsTheMapsOfBothSidesTest),
    pub set_up: unsafe fn(*mut LoadEliminationMapsTestMergeKeepsTheMapsOfBothSidesTest),
    pub tear_down: unsafe fn(*mut LoadEliminationMapsTestMergeKeepsTheMapsOfBothSidesTest),
    pub test_body: unsafe fn(*mut LoadEliminationMapsTestMergeKeepsTheMapsOfBothSidesTest),
    pub setup:
        unsafe fn(*mut LoadEliminationMapsTestMergeKeepsTheMapsOfBothSidesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_MAPS_TEST_MERGE_KEEPS_THE_MAPS_OF_BOTH_SIDES_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationMapsTestMergeKeepsTheMapsOfBothSidesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadEliminationMapsTestMergeKeepsTheMapsOfBothSidesTestVtable {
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
pub struct LoadEliminationMapsTestMergeWithASideThatKnowsNoMapsTest {
    pub base: LoadEliminationMapsTest,
}

rt::derives!(LoadEliminationMapsTestMergeWithASideThatKnowsNoMapsTest, base: LoadEliminationMapsTest);

impl LoadEliminationMapsTestMergeWithASideThatKnowsNoMapsTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let a = self.new_map();
        let pair { first: mut left, second: right } =
            self.branch(Ptr::to(&mut self.start()), self.parameter_type(Type::boolean(), 1));
        expect_false!(
            self.check_maps(left.p(), object, self.maps(initializer_list::of(&[a]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&left, object, Maps({a}))",
            638
        );
        let mut position = self.merge(left.p(), right.p());
        self.load_elimination.reduce(position.effect);
        expect_false_2!(
            self.check_maps(position.p(), object, self.maps(initializer_list::of(&[a]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object, Maps({a}))",
            642
        );
    }
}

pub static LOAD_ELIMINATION_MAPS_TEST_MERGE_WITH_A_SIDE_THAT_KNOWS_NO_MAPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_maps_test_merge_with_a_side_that_knows_no_maps_test_test_info() {
    *LOAD_ELIMINATION_MAPS_TEST_MERGE_WITH_A_SIDE_THAT_KNOWS_NO_MAPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationMapsTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeWithASideThatKnowsNoMaps".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 633)).0), get_type_id_load_elimination_maps_test(), SuiteApiResolver::<LoadEliminationMapsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 633), SuiteApiResolver::<LoadEliminationMapsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 633), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationMapsTestMergeWithASideThatKnowsNoMapsTest>(TestFactoryImpl::<LoadEliminationMapsTestMergeWithASideThatKnowsNoMapsTest>::new_load_elimination_maps_test_merge_with_a_side_that_knows_no_maps_test())).0).release().cast())
    };
}

impl LoadEliminationMapsTestMergeWithASideThatKnowsNoMapsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_MAPS_TEST_MERGE_WITH_A_SIDE_THAT_KNOWS_NO_MAPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationMapsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestMergeWithASideThatKnowsNoMapsTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationMapsTestMergeWithASideThatKnowsNoMapsTest),
    pub delete: unsafe fn(*mut LoadEliminationMapsTestMergeWithASideThatKnowsNoMapsTest),
    pub set_up: unsafe fn(*mut LoadEliminationMapsTestMergeWithASideThatKnowsNoMapsTest),
    pub tear_down: unsafe fn(*mut LoadEliminationMapsTestMergeWithASideThatKnowsNoMapsTest),
    pub test_body: unsafe fn(*mut LoadEliminationMapsTestMergeWithASideThatKnowsNoMapsTest),
    pub setup:
        unsafe fn(*mut LoadEliminationMapsTestMergeWithASideThatKnowsNoMapsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_MAPS_TEST_MERGE_WITH_A_SIDE_THAT_KNOWS_NO_MAPS_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationMapsTestMergeWithASideThatKnowsNoMapsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadEliminationMapsTestMergeWithASideThatKnowsNoMapsTestVtable {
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
pub struct LoadEliminationMapsTestMergeOfTooManyMapsTest {
    pub base: LoadEliminationMapsTest,
}

rt::derives!(LoadEliminationMapsTestMergeOfTooManyMapsTest, base: LoadEliminationMapsTest);

impl LoadEliminationMapsTestMergeOfTooManyMapsTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let mut position = self.start();
        let all = ZoneCompactSet::<MapRef>::new();
        for i in 0..9i32 {
            let maps = self.maps(initializer_list::of(&[self.new_map()]));
            all.union_(maps.p(), self.zone());
            if i == 0 {
                expect_false!(
                    self.check_maps(position.p(), object, maps),
                    c"../../test/unittests/compiler/load-elimination-unittest.cc",
                    c"CheckMaps(&position, object, maps)",
                    653
                );
                continue;
            }
            let pair { first: left, second: mut right } =
                self.branch(position.p(), self.parameter_type(Type::boolean(), 1));
            expect_false!(
                self.check_maps(right.p(), object, maps),
                c"../../test/unittests/compiler/load-elimination-unittest.cc",
                c"CheckMaps(&right, object, maps)",
                657
            );
            position = self.merge(left.p(), right.p());
            self.load_elimination.reduce(position.effect);
            // Eight maps are the most that a merge keeps.
            let mut copy = position;
            expect_eq_2!(
                Ptr::to(&mut (i < 8)),
                Ptr::to(&mut self.check_maps(copy.p(), object, all)),
                bool,
                bool,
                c"i < 8",
                c"CheckMaps(&copy, object, all)",
                c"../../test/unittests/compiler/load-elimination-unittest.cc",
                662
            );
        }
    }
}

pub static LOAD_ELIMINATION_MAPS_TEST_MERGE_OF_TOO_MANY_MAPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_maps_test_merge_of_too_many_maps_test_test_info() {
    *LOAD_ELIMINATION_MAPS_TEST_MERGE_OF_TOO_MANY_MAPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationMapsTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeOfTooManyMaps".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 645)).0), get_type_id_load_elimination_maps_test(), SuiteApiResolver::<LoadEliminationMapsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 645), SuiteApiResolver::<LoadEliminationMapsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 645), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationMapsTestMergeOfTooManyMapsTest>(TestFactoryImpl::<LoadEliminationMapsTestMergeOfTooManyMapsTest>::new_load_elimination_maps_test_merge_of_too_many_maps_test())).0).release().cast())
    };
}

impl LoadEliminationMapsTestMergeOfTooManyMapsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_MAPS_TEST_MERGE_OF_TOO_MANY_MAPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationMapsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestMergeOfTooManyMapsTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationMapsTestMergeOfTooManyMapsTest),
    pub delete: unsafe fn(*mut LoadEliminationMapsTestMergeOfTooManyMapsTest),
    pub set_up: unsafe fn(*mut LoadEliminationMapsTestMergeOfTooManyMapsTest),
    pub tear_down: unsafe fn(*mut LoadEliminationMapsTestMergeOfTooManyMapsTest),
    pub test_body: unsafe fn(*mut LoadEliminationMapsTestMergeOfTooManyMapsTest),
    pub setup: unsafe fn(*mut LoadEliminationMapsTestMergeOfTooManyMapsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_MAPS_TEST_MERGE_OF_TOO_MANY_MAPS_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationMapsTestMergeOfTooManyMapsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadEliminationMapsTestMergeOfTooManyMapsTestVtable {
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
pub struct LoadEliminationMapsTestPhiHasTheMapsOfItsInputsTest {
    pub base: LoadEliminationMapsTest,
}

rt::derives!(LoadEliminationMapsTestPhiHasTheMapsOfItsInputsTest, base: LoadEliminationMapsTest);

impl LoadEliminationMapsTestPhiHasTheMapsOfItsInputsTest {
    pub unsafe fn test_body(&self) {
        let object0 = self.parameter_type(Type::any(), 0);
        let object1 = self.parameter_type(Type::any(), 1);
        let a = self.new_map();
        let b = self.new_map();
        let mut position = self.start();
        expect_false!(
            self.check_maps(position.p(), object0, self.maps(initializer_list::of(&[a]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object0, Maps({a}))",
            672
        );
        expect_false!(
            self.check_maps(position.p(), object1, self.maps(initializer_list::of(&[b]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object1, Maps({b}))",
            673
        );
        let pair { first: left, second: right } = self.branch(position.p(), self.parameter_type(Type::boolean(), 2));
        position = self.merge(left.p(), right.p());
        let phi = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Tagged, 2),
            object0,
            object1,
            position.control,
        );
        self.load_elimination.reduce(position.effect);
        expect_true!(
            self.check_maps(position.p(), phi, self.maps(initializer_list::of(&[a, b]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, phi, Maps({a, b}))",
            681
        );
        expect_false_2!(
            self.check_maps(position.p(), phi, self.maps(initializer_list::of(&[a]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, phi, Maps({a}))",
            682
        );
    }
}

pub static LOAD_ELIMINATION_MAPS_TEST_PHI_HAS_THE_MAPS_OF_ITS_INPUTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_maps_test_phi_has_the_maps_of_its_inputs_test_test_info() {
    *LOAD_ELIMINATION_MAPS_TEST_PHI_HAS_THE_MAPS_OF_ITS_INPUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationMapsTest".p(), rt::zeroed!(allocator<i8>))).0), c"PhiHasTheMapsOfItsInputs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 666)).0), get_type_id_load_elimination_maps_test(), SuiteApiResolver::<LoadEliminationMapsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 666), SuiteApiResolver::<LoadEliminationMapsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 666), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationMapsTestPhiHasTheMapsOfItsInputsTest>(TestFactoryImpl::<LoadEliminationMapsTestPhiHasTheMapsOfItsInputsTest>::new_load_elimination_maps_test_phi_has_the_maps_of_its_inputs_test())).0).release().cast())
    };
}

impl LoadEliminationMapsTestPhiHasTheMapsOfItsInputsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_MAPS_TEST_PHI_HAS_THE_MAPS_OF_ITS_INPUTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationMapsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestPhiHasTheMapsOfItsInputsTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationMapsTestPhiHasTheMapsOfItsInputsTest),
    pub delete: unsafe fn(*mut LoadEliminationMapsTestPhiHasTheMapsOfItsInputsTest),
    pub set_up: unsafe fn(*mut LoadEliminationMapsTestPhiHasTheMapsOfItsInputsTest),
    pub tear_down: unsafe fn(*mut LoadEliminationMapsTestPhiHasTheMapsOfItsInputsTest),
    pub test_body: unsafe fn(*mut LoadEliminationMapsTestPhiHasTheMapsOfItsInputsTest),
    pub setup:
        unsafe fn(*mut LoadEliminationMapsTestPhiHasTheMapsOfItsInputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_MAPS_TEST_PHI_HAS_THE_MAPS_OF_ITS_INPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationMapsTestPhiHasTheMapsOfItsInputsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadEliminationMapsTestPhiHasTheMapsOfItsInputsTestVtable {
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
pub struct LoadEliminationMapsTestCompareMapsWithMapsThatTheObjectHasNotTest {
    pub base: LoadEliminationMapsTest,
}

rt::derives!(LoadEliminationMapsTestCompareMapsWithMapsThatTheObjectHasNotTest, base: LoadEliminationMapsTest);

impl LoadEliminationMapsTestCompareMapsWithMapsThatTheObjectHasNotTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let a = self.new_map();
        let b = self.new_map();
        let c = self.new_map();
        let mut position = self.start();
        expect_false!(
            self.check_maps(position.p(), object, self.maps(initializer_list::of(&[a, b]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object, Maps({a, b}))",
            690
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = self.is_false_constant());
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_2 = make_predicate_formatter_from_matcher(t)
                );
                t_2.call(
                    gtest_ar.p(),
                    c"CompareMaps(&position, object, Maps({c}))".p(),
                    Ptr::to(&mut self.compare_maps(position.p(), object, self.maps(initializer_list::of(&[c])))),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".p(),
                        692,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = self.is_true_constant());
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_2 = make_predicate_formatter_from_matcher(t)
                );
                t_2.call(
                    gtest_ar.p(),
                    c"CompareMaps(&position, object, Maps({a, b}))".p(),
                    Ptr::to(&mut self.compare_maps(position.p(), object, self.maps(initializer_list::of(&[a, b])))),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/load-elimination-unittest.cc".p(),
                        693,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let compare = self.compare_maps(position.p(), object, self.maps(initializer_list::of(&[a, c])));
        expect_eq_2!(
            Ptr::to(&mut IrOpcodeValue::CompareMaps),
            Ptr::to(&mut compare.opcode()),
            IrOpcodeValue,
            IrOpcodeValue,
            c"IrOpcode::kCompareMaps",
            c"compare->opcode()",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            695
        );
    }
}

pub static LOAD_ELIMINATION_MAPS_TEST_COMPARE_MAPS_WITH_MAPS_THAT_THE_OBJECT_HAS_NOT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_load_elimination_maps_test_compare_maps_with_maps_that_the_object_has_not_test_test_info() {
    *LOAD_ELIMINATION_MAPS_TEST_COMPARE_MAPS_WITH_MAPS_THAT_THE_OBJECT_HAS_NOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationMapsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompareMapsWithMapsThatTheObjectHasNot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 685)).0), get_type_id_load_elimination_maps_test(), SuiteApiResolver::<LoadEliminationMapsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 685), SuiteApiResolver::<LoadEliminationMapsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 685), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationMapsTestCompareMapsWithMapsThatTheObjectHasNotTest>(TestFactoryImpl::<LoadEliminationMapsTestCompareMapsWithMapsThatTheObjectHasNotTest>::new_load_elimination_maps_test_compare_maps_with_maps_that_the_object_has_not_test())).0).release().cast())
    };
}

impl LoadEliminationMapsTestCompareMapsWithMapsThatTheObjectHasNotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_MAPS_TEST_COMPARE_MAPS_WITH_MAPS_THAT_THE_OBJECT_HAS_NOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationMapsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestCompareMapsWithMapsThatTheObjectHasNotTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationMapsTestCompareMapsWithMapsThatTheObjectHasNotTest),
    pub delete: unsafe fn(*mut LoadEliminationMapsTestCompareMapsWithMapsThatTheObjectHasNotTest),
    pub set_up: unsafe fn(*mut LoadEliminationMapsTestCompareMapsWithMapsThatTheObjectHasNotTest),
    pub tear_down: unsafe fn(*mut LoadEliminationMapsTestCompareMapsWithMapsThatTheObjectHasNotTest),
    pub test_body: unsafe fn(*mut LoadEliminationMapsTestCompareMapsWithMapsThatTheObjectHasNotTest),
    pub setup: unsafe fn(
        *mut LoadEliminationMapsTestCompareMapsWithMapsThatTheObjectHasNotTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_MAPS_TEST_COMPARE_MAPS_WITH_MAPS_THAT_THE_OBJECT_HAS_NOT_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationMapsTestCompareMapsWithMapsThatTheObjectHasNotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadEliminationMapsTestCompareMapsWithMapsThatTheObjectHasNotTestVtable {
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
pub struct LoadEliminationMapsTestStoreFieldOfAnObjectWithAnotherMapTest {
    pub base: LoadEliminationMapsTest,
}

rt::derives!(LoadEliminationMapsTestStoreFieldOfAnObjectWithAnotherMapTest, base: LoadEliminationMapsTest);

impl LoadEliminationMapsTestStoreFieldOfAnObjectWithAnotherMapTest {
    pub unsafe fn test_body(&self) {
        let object0 = self.parameter_type(Type::any(), 0);
        let object1 = self.parameter_type(Type::any(), 1);
        let value = self.parameter_type(Type::any(), 2);
        let a = self.new_map();
        let b = self.new_map();
        let c = self.new_map();
        let mut position = self.start();
        expect_false!(
            self.check_maps(position.p(), object0, self.maps(initializer_list::of(&[a]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object0, Maps({a}))",
            705
        );
        expect_false!(
            self.check_maps(position.p(), object1, self.maps(initializer_list::of(&[b, c]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object1, Maps({b, c}))",
            706
        );
        let load = self.load_field(position.p(), object0);
        self.store_field(position.p(), object1, value);
        expect_eq_4!(
            load.p(),
            Ptr::to(&mut self.load_field(position.p(), object0)),
            c"load",
            c"LoadField(&position, object0)",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            709
        );
        // They stay different objects if their maps become the same.
        self.transition(position.p(), object0, a, b);
        expect_eq_4!(
            load.p(),
            Ptr::to(&mut self.load_field(position.p(), object0)),
            c"load",
            c"LoadField(&position, object0)",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            713
        );
        expect_eq_5!(
            value.p(),
            Ptr::to(&mut self.load_field(position.p(), object1)),
            c"value",
            c"LoadField(&position, object1)",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            714
        );
    }
}

pub static LOAD_ELIMINATION_MAPS_TEST_STORE_FIELD_OF_AN_OBJECT_WITH_ANOTHER_MAP_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_load_elimination_maps_test_store_field_of_an_object_with_another_map_test_test_info() {
    *LOAD_ELIMINATION_MAPS_TEST_STORE_FIELD_OF_AN_OBJECT_WITH_ANOTHER_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationMapsTest".p(), rt::zeroed!(allocator<i8>))).0), c"StoreFieldOfAnObjectWithAnotherMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 698)).0), get_type_id_load_elimination_maps_test(), SuiteApiResolver::<LoadEliminationMapsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 698), SuiteApiResolver::<LoadEliminationMapsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 698), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationMapsTestStoreFieldOfAnObjectWithAnotherMapTest>(TestFactoryImpl::<LoadEliminationMapsTestStoreFieldOfAnObjectWithAnotherMapTest>::new_load_elimination_maps_test_store_field_of_an_object_with_another_map_test())).0).release().cast())
    };
}

impl LoadEliminationMapsTestStoreFieldOfAnObjectWithAnotherMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_MAPS_TEST_STORE_FIELD_OF_AN_OBJECT_WITH_ANOTHER_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationMapsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestStoreFieldOfAnObjectWithAnotherMapTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationMapsTestStoreFieldOfAnObjectWithAnotherMapTest),
    pub delete: unsafe fn(*mut LoadEliminationMapsTestStoreFieldOfAnObjectWithAnotherMapTest),
    pub set_up: unsafe fn(*mut LoadEliminationMapsTestStoreFieldOfAnObjectWithAnotherMapTest),
    pub tear_down: unsafe fn(*mut LoadEliminationMapsTestStoreFieldOfAnObjectWithAnotherMapTest),
    pub test_body: unsafe fn(*mut LoadEliminationMapsTestStoreFieldOfAnObjectWithAnotherMapTest),
    pub setup: unsafe fn(
        *mut LoadEliminationMapsTestStoreFieldOfAnObjectWithAnotherMapTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_MAPS_TEST_STORE_FIELD_OF_AN_OBJECT_WITH_ANOTHER_MAP_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationMapsTestStoreFieldOfAnObjectWithAnotherMapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadEliminationMapsTestStoreFieldOfAnObjectWithAnotherMapTestVtable {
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
pub struct LoadEliminationMapsTestStoreFieldOfAnObjectThatCanHaveTheSameMapTest {
    pub base: LoadEliminationMapsTest,
}

rt::derives!(LoadEliminationMapsTestStoreFieldOfAnObjectThatCanHaveTheSameMapTest, base: LoadEliminationMapsTest);

impl LoadEliminationMapsTestStoreFieldOfAnObjectThatCanHaveTheSameMapTest {
    pub unsafe fn test_body(&self) {
        let object0 = self.parameter_type(Type::any(), 0);
        let object1 = self.parameter_type(Type::any(), 1);
        let value = self.parameter_type(Type::any(), 2);
        let a = self.new_map();
        let b = self.new_map();
        let mut position = self.start();
        expect_false!(
            self.check_maps(position.p(), object0, self.maps(initializer_list::of(&[a, b]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object0, Maps({a, b}))",
            724
        );
        expect_false!(
            self.check_maps(position.p(), object1, self.maps(initializer_list::of(&[b]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object1, Maps({b}))",
            725
        );
        let load = self.load_field(position.p(), object0);
        self.store_field(position.p(), object1, value);
        expect_ne_2!(
            load.p(),
            Ptr::to(&mut self.load_field(position.p(), object0)),
            Node,
            c"load",
            c"LoadField(&position, object0)",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            728
        );
    }
}

pub static LOAD_ELIMINATION_MAPS_TEST_STORE_FIELD_OF_AN_OBJECT_THAT_CAN_HAVE_THE_SAME_MAP_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_load_elimination_maps_test_store_field_of_an_object_that_can_have_the_same_map_test_test_info() {
    *LOAD_ELIMINATION_MAPS_TEST_STORE_FIELD_OF_AN_OBJECT_THAT_CAN_HAVE_THE_SAME_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationMapsTest".p(), rt::zeroed!(allocator<i8>))).0), c"StoreFieldOfAnObjectThatCanHaveTheSameMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 717)).0), get_type_id_load_elimination_maps_test(), SuiteApiResolver::<LoadEliminationMapsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 717), SuiteApiResolver::<LoadEliminationMapsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 717), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationMapsTestStoreFieldOfAnObjectThatCanHaveTheSameMapTest>(TestFactoryImpl::<LoadEliminationMapsTestStoreFieldOfAnObjectThatCanHaveTheSameMapTest>::new_load_elimination_maps_test_store_field_of_an_object_that_can_have_the_same_map_test())).0).release().cast())
    };
}

impl LoadEliminationMapsTestStoreFieldOfAnObjectThatCanHaveTheSameMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            LOAD_ELIMINATION_MAPS_TEST_STORE_FIELD_OF_AN_OBJECT_THAT_CAN_HAVE_THE_SAME_MAP_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationMapsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestStoreFieldOfAnObjectThatCanHaveTheSameMapTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationMapsTestStoreFieldOfAnObjectThatCanHaveTheSameMapTest),
    pub delete: unsafe fn(*mut LoadEliminationMapsTestStoreFieldOfAnObjectThatCanHaveTheSameMapTest),
    pub set_up: unsafe fn(*mut LoadEliminationMapsTestStoreFieldOfAnObjectThatCanHaveTheSameMapTest),
    pub tear_down: unsafe fn(*mut LoadEliminationMapsTestStoreFieldOfAnObjectThatCanHaveTheSameMapTest),
    pub test_body: unsafe fn(*mut LoadEliminationMapsTestStoreFieldOfAnObjectThatCanHaveTheSameMapTest),
    pub setup: unsafe fn(
        *mut LoadEliminationMapsTestStoreFieldOfAnObjectThatCanHaveTheSameMapTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_MAPS_TEST_STORE_FIELD_OF_AN_OBJECT_THAT_CAN_HAVE_THE_SAME_MAP_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationMapsTestStoreFieldOfAnObjectThatCanHaveTheSameMapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadEliminationMapsTestStoreFieldOfAnObjectThatCanHaveTheSameMapTestVtable {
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
pub struct LoadEliminationMapsTestStoreFieldOfAnObjectWhoseMapsAreUnknownTest {
    pub base: LoadEliminationMapsTest,
}

rt::derives!(LoadEliminationMapsTestStoreFieldOfAnObjectWhoseMapsAreUnknownTest, base: LoadEliminationMapsTest);

impl LoadEliminationMapsTestStoreFieldOfAnObjectWhoseMapsAreUnknownTest {
    pub unsafe fn test_body(&self) {
        let object0 = self.parameter_type(Type::any(), 0);
        let object1 = self.parameter_type(Type::any(), 1);
        let value = self.parameter_type(Type::any(), 2);
        let mut position = self.start();
        expect_false!(
            self.check_maps(position.p(), object0, self.maps(initializer_list::of(&[self.new_map()]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object0, Maps({NewMap()}))",
            737
        );
        let load = self.load_field(position.p(), object0);
        self.store_field(position.p(), object1, value);
        expect_ne_2!(
            load.p(),
            Ptr::to(&mut self.load_field(position.p(), object0)),
            Node,
            c"load",
            c"LoadField(&position, object0)",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            740
        );
    }
}

pub static LOAD_ELIMINATION_MAPS_TEST_STORE_FIELD_OF_AN_OBJECT_WHOSE_MAPS_ARE_UNKNOWN_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_load_elimination_maps_test_store_field_of_an_object_whose_maps_are_unknown_test_test_info() {
    *LOAD_ELIMINATION_MAPS_TEST_STORE_FIELD_OF_AN_OBJECT_WHOSE_MAPS_ARE_UNKNOWN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationMapsTest".p(), rt::zeroed!(allocator<i8>))).0), c"StoreFieldOfAnObjectWhoseMapsAreUnknown".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 731)).0), get_type_id_load_elimination_maps_test(), SuiteApiResolver::<LoadEliminationMapsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 731), SuiteApiResolver::<LoadEliminationMapsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 731), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationMapsTestStoreFieldOfAnObjectWhoseMapsAreUnknownTest>(TestFactoryImpl::<LoadEliminationMapsTestStoreFieldOfAnObjectWhoseMapsAreUnknownTest>::new_load_elimination_maps_test_store_field_of_an_object_whose_maps_are_unknown_test())).0).release().cast())
    };
}

impl LoadEliminationMapsTestStoreFieldOfAnObjectWhoseMapsAreUnknownTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            LOAD_ELIMINATION_MAPS_TEST_STORE_FIELD_OF_AN_OBJECT_WHOSE_MAPS_ARE_UNKNOWN_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationMapsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestStoreFieldOfAnObjectWhoseMapsAreUnknownTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationMapsTestStoreFieldOfAnObjectWhoseMapsAreUnknownTest),
    pub delete: unsafe fn(*mut LoadEliminationMapsTestStoreFieldOfAnObjectWhoseMapsAreUnknownTest),
    pub set_up: unsafe fn(*mut LoadEliminationMapsTestStoreFieldOfAnObjectWhoseMapsAreUnknownTest),
    pub tear_down: unsafe fn(*mut LoadEliminationMapsTestStoreFieldOfAnObjectWhoseMapsAreUnknownTest),
    pub test_body: unsafe fn(*mut LoadEliminationMapsTestStoreFieldOfAnObjectWhoseMapsAreUnknownTest),
    pub setup: unsafe fn(
        *mut LoadEliminationMapsTestStoreFieldOfAnObjectWhoseMapsAreUnknownTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_MAPS_TEST_STORE_FIELD_OF_AN_OBJECT_WHOSE_MAPS_ARE_UNKNOWN_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationMapsTestStoreFieldOfAnObjectWhoseMapsAreUnknownTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadEliminationMapsTestStoreFieldOfAnObjectWhoseMapsAreUnknownTestVtable {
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
pub struct LoadEliminationMapsTestObjectWithADeprecatedMapTest {
    pub base: LoadEliminationMapsTest,
}

rt::derives!(LoadEliminationMapsTestObjectWithADeprecatedMapTest, base: LoadEliminationMapsTest);

impl LoadEliminationMapsTestObjectWithADeprecatedMapTest {
    pub unsafe fn test_body(&self) {
        let object0 = self.parameter_type(Type::any(), 0);
        let object1 = self.parameter_type(Type::any(), 1);
        let value = self.parameter_type(Type::any(), 2);
        let a = self.new_map();
        let b = self.new_map();
        let mut position = self.start();
        expect_false!(
            self.check_maps(position.p(), object0, self.maps(initializer_list::of(&[a]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object0, Maps({a}))",
            750
        );
        let load0 = self.load_field(position.p(), object0);
        // The map is deprecated while the compiler runs, and the next check migrates
        // the object, which has two names, to the map that took its place.
        a.object().set_is_deprecated(true);
        expect_false!(
            self.check_maps(position.p(), object1, self.maps(initializer_list::of(&[b]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object1, Maps({b}))",
            755
        );
        expect_eq!(
            Ptr::to(&mut IrOpcodeValue::CompareMaps),
            Ptr::to(&mut self.compare_maps(position.p(), object0, self.maps(initializer_list::of(&[b]))).opcode()),
            IrOpcodeValue,
            IrOpcodeValue,
            c"IrOpcode::kCompareMaps",
            c"CompareMaps(&position, object0, Maps({b}))->opcode()",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            757
        );
        let load1 = self.load_field(position.p(), object1);
        self.store_field(position.p(), object1, value);
        expect_ne!(
            load0.p(),
            Ptr::to(&mut self.load_field(position.p(), object0)),
            Node,
            c"load0",
            c"LoadField(&position, object0)",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            760
        );
        self.store_field(position.p(), object0, value);
        expect_ne_2!(
            load1.p(),
            Ptr::to(&mut self.load_field(position.p(), object1)),
            Node,
            c"load1",
            c"LoadField(&position, object1)",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            762
        );
    }
}

pub static LOAD_ELIMINATION_MAPS_TEST_OBJECT_WITH_A_DEPRECATED_MAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_maps_test_object_with_a_deprecated_map_test_test_info() {
    *LOAD_ELIMINATION_MAPS_TEST_OBJECT_WITH_A_DEPRECATED_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationMapsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectWithADeprecatedMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 743)).0), get_type_id_load_elimination_maps_test(), SuiteApiResolver::<LoadEliminationMapsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 743), SuiteApiResolver::<LoadEliminationMapsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 743), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationMapsTestObjectWithADeprecatedMapTest>(TestFactoryImpl::<LoadEliminationMapsTestObjectWithADeprecatedMapTest>::new_load_elimination_maps_test_object_with_a_deprecated_map_test())).0).release().cast())
    };
}

impl LoadEliminationMapsTestObjectWithADeprecatedMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_MAPS_TEST_OBJECT_WITH_A_DEPRECATED_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationMapsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestObjectWithADeprecatedMapTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationMapsTestObjectWithADeprecatedMapTest),
    pub delete: unsafe fn(*mut LoadEliminationMapsTestObjectWithADeprecatedMapTest),
    pub set_up: unsafe fn(*mut LoadEliminationMapsTestObjectWithADeprecatedMapTest),
    pub tear_down: unsafe fn(*mut LoadEliminationMapsTestObjectWithADeprecatedMapTest),
    pub test_body: unsafe fn(*mut LoadEliminationMapsTestObjectWithADeprecatedMapTest),
    pub setup:
        unsafe fn(*mut LoadEliminationMapsTestObjectWithADeprecatedMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_MAPS_TEST_OBJECT_WITH_A_DEPRECATED_MAP_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationMapsTestObjectWithADeprecatedMapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadEliminationMapsTestObjectWithADeprecatedMapTestVtable {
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
pub struct LoadEliminationMapsTestStringsChangeTheirMapsTest {
    pub base: LoadEliminationMapsTest,
}

rt::derives!(LoadEliminationMapsTestStringsChangeTheirMapsTest, base: LoadEliminationMapsTest);

impl LoadEliminationMapsTestStringsChangeTheirMapsTest {
    pub unsafe fn test_body(&self) {
        let object = self.parameter_type(Type::any(), 0);
        let array = self.new_map();
        let cons = make_ref_handle::<_, MapRef>(
            self.broker(),
            self.canonical_handle_handle::<Map>(TestWithNativeContext::factory(self).cons_one_byte_string_map()),
        );
        let thin = make_ref_handle::<_, MapRef>(
            self.broker(),
            self.canonical_handle_handle::<Map>(TestWithNativeContext::factory(self).thin_one_byte_string_map()),
        );
        let mut position = self.start();
        expect_false!(
            self.check_maps(position.p(), object, self.maps(initializer_list::of(&[array, cons]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object, Maps({array, cons}))",
            774
        );
        // Something that isn't in the graph can have made it a thin string.
        expect_eq_2!(
            Ptr::to(&mut IrOpcodeValue::CompareMaps),
            Ptr::to(&mut self.compare_maps(position.p(), object, self.maps(initializer_list::of(&[thin]))).opcode()),
            IrOpcodeValue,
            IrOpcodeValue,
            c"IrOpcode::kCompareMaps",
            c"CompareMaps(&position, object, Maps({thin}))->opcode()",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            777
        );
    }
}

pub static LOAD_ELIMINATION_MAPS_TEST_STRINGS_CHANGE_THEIR_MAPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_maps_test_strings_change_their_maps_test_test_info() {
    *LOAD_ELIMINATION_MAPS_TEST_STRINGS_CHANGE_THEIR_MAPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationMapsTest".p(), rt::zeroed!(allocator<i8>))).0), c"StringsChangeTheirMaps".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 765)).0), get_type_id_load_elimination_maps_test(), SuiteApiResolver::<LoadEliminationMapsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 765), SuiteApiResolver::<LoadEliminationMapsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 765), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationMapsTestStringsChangeTheirMapsTest>(TestFactoryImpl::<LoadEliminationMapsTestStringsChangeTheirMapsTest>::new_load_elimination_maps_test_strings_change_their_maps_test())).0).release().cast())
    };
}

impl LoadEliminationMapsTestStringsChangeTheirMapsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_MAPS_TEST_STRINGS_CHANGE_THEIR_MAPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationMapsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestStringsChangeTheirMapsTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationMapsTestStringsChangeTheirMapsTest),
    pub delete: unsafe fn(*mut LoadEliminationMapsTestStringsChangeTheirMapsTest),
    pub set_up: unsafe fn(*mut LoadEliminationMapsTestStringsChangeTheirMapsTest),
    pub tear_down: unsafe fn(*mut LoadEliminationMapsTestStringsChangeTheirMapsTest),
    pub test_body: unsafe fn(*mut LoadEliminationMapsTestStringsChangeTheirMapsTest),
    pub setup: unsafe fn(*mut LoadEliminationMapsTestStringsChangeTheirMapsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_MAPS_TEST_STRINGS_CHANGE_THEIR_MAPS_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationMapsTestStringsChangeTheirMapsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadEliminationMapsTestStringsChangeTheirMapsTestVtable {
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
pub struct LoadEliminationMapsTestTransitionOfAnObjectThatCanBeTheSameTest {
    pub base: LoadEliminationMapsTest,
}

rt::derives!(LoadEliminationMapsTestTransitionOfAnObjectThatCanBeTheSameTest, base: LoadEliminationMapsTest);

impl LoadEliminationMapsTestTransitionOfAnObjectThatCanBeTheSameTest {
    pub unsafe fn test_body(&self) {
        let object0 = self.parameter_type(Type::any(), 0);
        let object1 = self.parameter_type(Type::any(), 1);
        let object2 = self.parameter_type(Type::any(), 2);
        let a = self.new_map();
        let b = self.new_map();
        let c = self.new_map();
        let d = self.new_map();
        let mut position = self.start();
        expect_false!(
            self.check_maps(position.p(), object0, self.maps(initializer_list::of(&[a, b]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object0, Maps({a, b}))",
            787
        );
        expect_false!(
            self.check_maps(position.p(), object1, self.maps(initializer_list::of(&[b, c]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object1, Maps({b, c}))",
            788
        );
        // This can be a transition of the first object, not of the second.
        self.transition(position.p(), object2, a, d);
        expect_true!(
            self.check_maps(position.p(), object1, self.maps(initializer_list::of(&[b, c]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object1, Maps({b, c}))",
            791
        );
        expect_false_2!(
            self.check_maps(position.p(), object0, self.maps(initializer_list::of(&[a, b]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object0, Maps({a, b}))",
            792
        );
    }
}

pub static LOAD_ELIMINATION_MAPS_TEST_TRANSITION_OF_AN_OBJECT_THAT_CAN_BE_THE_SAME_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_load_elimination_maps_test_transition_of_an_object_that_can_be_the_same_test_test_info() {
    *LOAD_ELIMINATION_MAPS_TEST_TRANSITION_OF_AN_OBJECT_THAT_CAN_BE_THE_SAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationMapsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionOfAnObjectThatCanBeTheSame".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 780)).0), get_type_id_load_elimination_maps_test(), SuiteApiResolver::<LoadEliminationMapsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 780), SuiteApiResolver::<LoadEliminationMapsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 780), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationMapsTestTransitionOfAnObjectThatCanBeTheSameTest>(TestFactoryImpl::<LoadEliminationMapsTestTransitionOfAnObjectThatCanBeTheSameTest>::new_load_elimination_maps_test_transition_of_an_object_that_can_be_the_same_test())).0).release().cast())
    };
}

impl LoadEliminationMapsTestTransitionOfAnObjectThatCanBeTheSameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_MAPS_TEST_TRANSITION_OF_AN_OBJECT_THAT_CAN_BE_THE_SAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationMapsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestTransitionOfAnObjectThatCanBeTheSameTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationMapsTestTransitionOfAnObjectThatCanBeTheSameTest),
    pub delete: unsafe fn(*mut LoadEliminationMapsTestTransitionOfAnObjectThatCanBeTheSameTest),
    pub set_up: unsafe fn(*mut LoadEliminationMapsTestTransitionOfAnObjectThatCanBeTheSameTest),
    pub tear_down: unsafe fn(*mut LoadEliminationMapsTestTransitionOfAnObjectThatCanBeTheSameTest),
    pub test_body: unsafe fn(*mut LoadEliminationMapsTestTransitionOfAnObjectThatCanBeTheSameTest),
    pub setup: unsafe fn(
        *mut LoadEliminationMapsTestTransitionOfAnObjectThatCanBeTheSameTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_MAPS_TEST_TRANSITION_OF_AN_OBJECT_THAT_CAN_BE_THE_SAME_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationMapsTestTransitionOfAnObjectThatCanBeTheSameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadEliminationMapsTestTransitionOfAnObjectThatCanBeTheSameTestVtable {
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
pub struct LoadEliminationMapsTestStoreElementOfAnotherRepresentationTest {
    pub base: LoadEliminationMapsTest,
}

rt::derives!(LoadEliminationMapsTestStoreElementOfAnotherRepresentationTest, base: LoadEliminationMapsTest);

impl LoadEliminationMapsTestStoreElementOfAnotherRepresentationTest {
    pub unsafe fn test_body(&self) {
        let elements0 = self.parameter_type(Type::any(), 0);
        let elements1 = self.parameter_type(Type::any(), 1);
        let index = self.parameter_type(Type::unsigned_small(), 2);
        let tagged = AccessBuilder::for_fixed_array_element();
        let doubles = AccessBuilder::for_fixed_double_array_element();
        let mut position = self.start();
        let load = self.add_with_2_inputs(position.p(), self.simplified().load_element(tagged.p()), elements0, index);
        self.add_with_3_inputs(
            position.p(),
            self.simplified().store_element(doubles.p()),
            elements1,
            index,
            self.parameter_type(Type::number(), 2),
        );
        expect_eq_4!(
            load.p(),
            Ptr::to(&mut self.add_with_2_inputs(
                position.p(),
                self.simplified().load_element(tagged.p()),
                elements0,
                index
            )),
            c"load",
            c"Add(&position, simplified()->LoadElement(tagged), elements0, index)",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            808
        );
        self.add_with_3_inputs(
            position.p(),
            self.simplified().store_element(tagged.p()),
            elements1,
            index,
            self.parameter_type(Type::any(), 2),
        );
        expect_ne_2!(
            load.p(),
            Ptr::to(&mut self.add_with_2_inputs(
                position.p(),
                self.simplified().load_element(tagged.p()),
                elements0,
                index
            )),
            Node,
            c"load",
            c"Add(&position, simplified()->LoadElement(tagged), elements0, index)",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            813
        );
    }
}

pub static LOAD_ELIMINATION_MAPS_TEST_STORE_ELEMENT_OF_ANOTHER_REPRESENTATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_maps_test_store_element_of_another_representation_test_test_info() {
    *LOAD_ELIMINATION_MAPS_TEST_STORE_ELEMENT_OF_ANOTHER_REPRESENTATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationMapsTest".p(), rt::zeroed!(allocator<i8>))).0), c"StoreElementOfAnotherRepresentation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 795)).0), get_type_id_load_elimination_maps_test(), SuiteApiResolver::<LoadEliminationMapsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 795), SuiteApiResolver::<LoadEliminationMapsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 795), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationMapsTestStoreElementOfAnotherRepresentationTest>(TestFactoryImpl::<LoadEliminationMapsTestStoreElementOfAnotherRepresentationTest>::new_load_elimination_maps_test_store_element_of_another_representation_test())).0).release().cast())
    };
}

impl LoadEliminationMapsTestStoreElementOfAnotherRepresentationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_MAPS_TEST_STORE_ELEMENT_OF_ANOTHER_REPRESENTATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationMapsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestStoreElementOfAnotherRepresentationTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationMapsTestStoreElementOfAnotherRepresentationTest),
    pub delete: unsafe fn(*mut LoadEliminationMapsTestStoreElementOfAnotherRepresentationTest),
    pub set_up: unsafe fn(*mut LoadEliminationMapsTestStoreElementOfAnotherRepresentationTest),
    pub tear_down: unsafe fn(*mut LoadEliminationMapsTestStoreElementOfAnotherRepresentationTest),
    pub test_body: unsafe fn(*mut LoadEliminationMapsTestStoreElementOfAnotherRepresentationTest),
    pub setup: unsafe fn(
        *mut LoadEliminationMapsTestStoreElementOfAnotherRepresentationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_MAPS_TEST_STORE_ELEMENT_OF_ANOTHER_REPRESENTATION_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationMapsTestStoreElementOfAnotherRepresentationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadEliminationMapsTestStoreElementOfAnotherRepresentationTestVtable {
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
pub struct LoadEliminationMapsTestLoopThatStoresToAnObjectWithAnotherMapTest {
    pub base: LoadEliminationMapsTest,
}

rt::derives!(LoadEliminationMapsTestLoopThatStoresToAnObjectWithAnotherMapTest, base: LoadEliminationMapsTest);

impl LoadEliminationMapsTestLoopThatStoresToAnObjectWithAnotherMapTest {
    pub unsafe fn test_body(&self) {
        let object0 = self.parameter_type(Type::any(), 0);
        let object1 = self.parameter_type(Type::any(), 1);
        let value = self.parameter_type(Type::any(), 2);
        let a = self.new_map();
        let b = self.new_map();
        let mut position = self.start();
        expect_false!(
            self.check_maps(position.p(), object0, self.maps(initializer_list::of(&[a]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object0, Maps({a}))",
            823
        );
        expect_false!(
            self.check_maps(position.p(), object1, self.maps(initializer_list::of(&[b]))),
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            c"CheckMaps(&position, object1, Maps({b}))",
            824
        );
        let load0 = self.load_field(position.p(), object0);
        let load1 = self.load_field(position.p(), object1);
        let mut head = self.loop_(position.p());
        position = head;
        self.append_with_2_inputs(
            position.p(),
            self.simplified().store_field(Ptr::to(&mut LoadEliminationMapsTest::field()), true),
            object1,
            value,
        );
        self.close_loop(head.p(), position.p());
        expect_eq_4!(
            load0.p(),
            Ptr::to(&mut self.load_field(head.p(), object0)),
            c"load0",
            c"LoadField(&head, object0)",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            832
        );
        expect_ne_2!(
            load1.p(),
            Ptr::to(&mut self.load_field(head.p(), object1)),
            Node,
            c"load1",
            c"LoadField(&head, object1)",
            c"../../test/unittests/compiler/load-elimination-unittest.cc",
            833
        );
    }
}

pub static LOAD_ELIMINATION_MAPS_TEST_LOOP_THAT_STORES_TO_AN_OBJECT_WITH_ANOTHER_MAP_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_load_elimination_maps_test_loop_that_stores_to_an_object_with_another_map_test_test_info() {
    *LOAD_ELIMINATION_MAPS_TEST_LOOP_THAT_STORES_TO_AN_OBJECT_WITH_ANOTHER_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationMapsTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoopThatStoresToAnObjectWithAnotherMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 816)).0), get_type_id_load_elimination_maps_test(), SuiteApiResolver::<LoadEliminationMapsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 816), SuiteApiResolver::<LoadEliminationMapsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 816), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationMapsTestLoopThatStoresToAnObjectWithAnotherMapTest>(TestFactoryImpl::<LoadEliminationMapsTestLoopThatStoresToAnObjectWithAnotherMapTest>::new_load_elimination_maps_test_loop_that_stores_to_an_object_with_another_map_test())).0).release().cast())
    };
}

impl LoadEliminationMapsTestLoopThatStoresToAnObjectWithAnotherMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_MAPS_TEST_LOOP_THAT_STORES_TO_AN_OBJECT_WITH_ANOTHER_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationMapsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestLoopThatStoresToAnObjectWithAnotherMapTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationMapsTestLoopThatStoresToAnObjectWithAnotherMapTest),
    pub delete: unsafe fn(*mut LoadEliminationMapsTestLoopThatStoresToAnObjectWithAnotherMapTest),
    pub set_up: unsafe fn(*mut LoadEliminationMapsTestLoopThatStoresToAnObjectWithAnotherMapTest),
    pub tear_down: unsafe fn(*mut LoadEliminationMapsTestLoopThatStoresToAnObjectWithAnotherMapTest),
    pub test_body: unsafe fn(*mut LoadEliminationMapsTestLoopThatStoresToAnObjectWithAnotherMapTest),
    pub setup: unsafe fn(
        *mut LoadEliminationMapsTestLoopThatStoresToAnObjectWithAnotherMapTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_MAPS_TEST_LOOP_THAT_STORES_TO_AN_OBJECT_WITH_ANOTHER_MAP_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationMapsTestLoopThatStoresToAnObjectWithAnotherMapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadEliminationMapsTestLoopThatStoresToAnObjectWithAnotherMapTestVtable {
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
pub struct LoadEliminationMapsTestLoopThatChangesTheMapFirstTest {
    pub base: LoadEliminationMapsTest,
}

rt::derives!(LoadEliminationMapsTestLoopThatChangesTheMapFirstTest, base: LoadEliminationMapsTest);

impl LoadEliminationMapsTestLoopThatChangesTheMapFirstTest {
    pub unsafe fn test_body(&self) {
        let object0 = self.parameter_type(Type::any(), 0);
        let object1 = self.parameter_type(Type::any(), 1);
        let a = self.new_map();
        let b = self.new_map();
        let c = self.new_map();
        let load_elements = self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_object_elements()));
        // The first transition gives the object the map from which the second goes
        // on and replaces the elements.
        let mut t = rt::room!([Ptr<Node>; 2]);
        *t.p().cast::<Ptr<Node>>().m() = object0;
        *t.p().cast::<Ptr<Node>>().add(1).m() = object1;
        let range = initializer_list::<Ptr<Node>>::of(t.p().raw());
        for second in rt::values(range.begin(), range.end()) {
            let mut position = self.start();
            expect_false!(
                self.check_maps(position.p(), object0, self.maps(initializer_list::of(&[a]))),
                c"../../test/unittests/compiler/load-elimination-unittest.cc",
                c"CheckMaps(&position, object0, Maps({a}))",
                847
            );
            let elements = self.add_with_input(position.p(), load_elements, object0);
            let mut head = self.loop_(position.p());
            position = head;
            self.append_with_input(
                position.p(),
                self.simplified().transition_elements_kind(ElementsTransition::new(
                    ElementsTransitionMode::FastTransition,
                    a,
                    b,
                )),
                object1,
            );
            self.append_with_input(
                position.p(),
                self.simplified().transition_elements_kind(ElementsTransition::new(
                    ElementsTransitionMode::SlowTransition,
                    b,
                    c,
                )),
                second,
            );
            self.close_loop(head.p(), position.p());
            expect_ne!(
                elements.p(),
                Ptr::to(&mut self.add_with_input(head.p(), load_elements, object0)),
                Node,
                c"elements",
                c"Add(&head, load_elements, object0)",
                c"../../test/unittests/compiler/load-elimination-unittest.cc",
                861
            );
            expect_false_2!(
                self.check_maps(head.p(), object0, self.maps(initializer_list::of(&[a]))),
                c"../../test/unittests/compiler/load-elimination-unittest.cc",
                c"CheckMaps(&head, object0, Maps({a}))",
                862
            );
        }
    }
}

pub static LOAD_ELIMINATION_MAPS_TEST_LOOP_THAT_CHANGES_THE_MAP_FIRST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_load_elimination_maps_test_loop_that_changes_the_map_first_test_test_info() {
    *LOAD_ELIMINATION_MAPS_TEST_LOOP_THAT_CHANGES_THE_MAP_FIRST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoadEliminationMapsTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoopThatChangesTheMapFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 836)).0), get_type_id_load_elimination_maps_test(), SuiteApiResolver::<LoadEliminationMapsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 836), SuiteApiResolver::<LoadEliminationMapsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/load-elimination-unittest.cc".p(), 836), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoadEliminationMapsTestLoopThatChangesTheMapFirstTest>(TestFactoryImpl::<LoadEliminationMapsTestLoopThatChangesTheMapFirstTest>::new_load_elimination_maps_test_loop_that_changes_the_map_first_test())).0).release().cast())
    };
}

impl LoadEliminationMapsTestLoopThatChangesTheMapFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadEliminationMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOAD_ELIMINATION_MAPS_TEST_LOOP_THAT_CHANGES_THE_MAP_FIRST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadEliminationMapsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationMapsTestLoopThatChangesTheMapFirstTestVtable {
    pub destroy: unsafe fn(*mut LoadEliminationMapsTestLoopThatChangesTheMapFirstTest),
    pub delete: unsafe fn(*mut LoadEliminationMapsTestLoopThatChangesTheMapFirstTest),
    pub set_up: unsafe fn(*mut LoadEliminationMapsTestLoopThatChangesTheMapFirstTest),
    pub tear_down: unsafe fn(*mut LoadEliminationMapsTestLoopThatChangesTheMapFirstTest),
    pub test_body: unsafe fn(*mut LoadEliminationMapsTestLoopThatChangesTheMapFirstTest),
    pub setup:
        unsafe fn(*mut LoadEliminationMapsTestLoopThatChangesTheMapFirstTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOAD_ELIMINATION_MAPS_TEST_LOOP_THAT_CHANGES_THE_MAP_FIRST_TEST_VTABLE: rt::Const<(
    rt::VTable<LoadEliminationMapsTestLoopThatChangesTheMapFirstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadEliminationMapsTestLoopThatChangesTheMapFirstTestVtable {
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
