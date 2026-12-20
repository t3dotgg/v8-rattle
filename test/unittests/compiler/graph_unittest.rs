// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/graph-unittest.cc, test/unittests/compiler/graph-unittest.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Data_acd81, make_unique_T_712, unique_ptr_3bc1, unique_ptr_PersistentHandles,
};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_PersistentHandlesScope_0};
use crate::lib::string::basic_string;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, SparseInputMask};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame_states::{OutputFrameStateCombine, frame_state_type};
use crate::src::compiler::js_heap_broker::{CurrentHeapBrokerScope, JSHeapBroker, JSHeapBrokerScopeForTesting};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_typer::Typer;
use crate::src::compiler::turbofan_types::Type;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{False, Null, True, Undefined};
use crate::src::objects::oddball_predicates::IsAnyHole_Tagged_HeapObject;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::internal_Tagged_c3d49;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::compiler::node_test_utils::IsHeapConstant;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_Data_0;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperLT_u32_u32, internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_54916,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_GraphTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, TestWithNativeContextAndZone, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_3c793,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

impl GraphTest {
    pub unsafe fn ctor(this: *mut Self, num_parameters: i32) {
        TestWithNativeContextAndZone::internal_ctor_68185(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = &raw const GraphTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).data_ = make_unique_Data_0(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            num_parameters,
        );
    }

    pub unsafe fn Reset(this: *mut Self) {
        let num_parameters = (*(*this).data_.op_arrow()).num_parameters_;
        __Cr_unique_ptr_Data_acd81::__Cr_op_assign_mutrtcvoid_753a5(
            &raw mut (*this).data_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        Zone::Reset(TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        __Cr_unique_ptr_Data_acd81::__Cr_op_assign_unique_ptr_Data_ref_5dc91(
            &raw mut (*this).data_,
            &mut rt::scoped(make_unique_Data_0(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                num_parameters,
            ))
            .0,
        );
    }
}

impl GraphTest_Data {
    pub unsafe fn ctor(this: *mut Self, mut isolate: *mut Isolate, zone: *mut Zone, num_parameters: i32) {
        CommonOperatorBuilder::ctor(&raw mut (*this).common_, zone);
        TFGraph::ctor(&raw mut (*this).graph_, zone);
        JSHeapBroker::ctor(&raw mut (*this).broker_, isolate, zone);
        (*this).broker_scope_ = JSHeapBrokerScopeForTesting::new_Isolate_ptr(&raw mut (*this).broker_, isolate, zone);
        (*this).persistent_scope_ = __Cr_optional_695cf::<
            PersistentHandlesScope,
            __optional_move_base_PersistentHandlesScope_0,
        >::__Cr_new_5e35f();
        _ = CurrentHeapBrokerScope::new(&raw mut (*this).broker_);
        SourcePositionTable::ctor(&raw mut (*this).source_positions_, &raw mut (*this).graph_);
        NodeOriginTable::ctor_TFGraph_ptr(&raw mut (*this).node_origins_, &raw mut (*this).graph_);
        (*this).tick_counter_ = TickCounter::new();
        (*this).num_parameters_ = num_parameters;
        if !PersistentHandlesScope::IsActive(isolate) {
            __Cr_optional_695cf::<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>::__Cr_emplace_Isolate_ptr_ref_467_c744d(&raw mut (*this).persistent_scope_, &raw mut isolate);
        }
        TFGraph::SetStart(
            &raw mut (*this).graph_,
            TFGraph::NewNode(
                &raw mut (*this).graph_,
                CommonOperatorBuilder::Start(&raw mut (*this).common_, num_parameters),
            ),
        );
        TFGraph::SetEnd(
            &raw mut (*this).graph_,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                &raw mut (*this).graph_,
                CommonOperatorBuilder::End(&raw mut (*this).common_, 1),
                TFGraph::start(&raw const (*this).graph_),
            ),
        );
        JSHeapBroker::SetTargetNativeContextRef(
            &raw mut (*this).broker_,
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        if __Cr_optional_695cf::<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>::__Cr_to_bool_const_a5a8d(&raw const (*this).persistent_scope_) {
            &mut rt::scoped(PersistentHandlesScope::Detach(__Cr_optional_695cf::<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>::__Cr_op_arrow_85e75(&raw mut (*this).persistent_scope_))).0 as *mut unique_ptr_PersistentHandles;
        }
        __Cr_optional_695cf::<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>::__Cr_dtor_36724(
            &raw mut (*this).persistent_scope_,
        );
        JSHeapBrokerScopeForTesting::dtor(&raw mut (*this).broker_scope_);
        JSHeapBroker::dtor(&raw mut (*this).broker_);
    }
}

impl GraphTest {
    pub unsafe fn Parameter(this: *mut Self, index: i32) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::Parameter(Self::common(this), index, std::ptr::null::<i8>()),
            TFGraph::start(Self::graph(this)),
        )
    }

    pub unsafe fn Parameter_Type(this: *mut Self, type_: Type, index: i32) -> *mut Node {
        let node = Self::Parameter(this, index);
        NodeProperties::SetType(node, type_);
        node
    }

    pub unsafe fn Float32Constant(this: *mut Self, value: f32) -> *mut Node {
        TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::Float32Constant(Self::common(this), value))
    }

    pub unsafe fn Float64Constant(this: *mut Self, value: f64) -> *mut Node {
        TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::Float64Constant(Self::common(this), value))
    }

    pub unsafe fn Int32Constant(this: *mut Self, value: i32) -> *mut Node {
        TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::Int32Constant(Self::common(this), value))
    }

    pub unsafe fn Int64Constant(this: *mut Self, value: isize) -> *mut Node {
        TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::Int64Constant(Self::common(this), value))
    }

    pub unsafe fn NumberConstant(this: *mut Self, value: f64) -> *mut Node {
        TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::NumberConstant(Self::common(this), value))
    }

    pub unsafe fn HeapConstantNoHole(this: *mut Self, value: *const Handle<HeapObject>) -> *mut Node {
        rt::check!(
            !IsAnyHole_Tagged_HeapObject((*value).internal_op_deref_const_34859()),
            V8_Fatal,
            c"!IsAnyHole(*value)"
        );
        let node = TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::HeapConstant(Self::common(this), value));
        let type_ = Type::Constant_JSHeapBroker_ptr_Handle_Object_Zone_ptr(
            Self::broker(this),
            Handle::<Object>::new_T_172::<HeapObject>(*value),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        NodeProperties::SetType(node, type_);
        node
    }

    pub unsafe fn HeapConstantHole(this: *mut Self, value: *const Handle<HeapObject>) -> *mut Node {
        rt::check!(
            IsAnyHole_Tagged_HeapObject((*value).internal_op_deref_const_34859()),
            V8_Fatal,
            c"IsAnyHole(*value)"
        );
        let node = TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::HeapConstant(Self::common(this), value));
        let type_ = Type::Constant_JSHeapBroker_ptr_Handle_Object_Zone_ptr(
            Self::broker(this),
            Handle::<Object>::new_T_172::<HeapObject>(*value),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        NodeProperties::SetType(node, type_);
        node
    }

    pub unsafe fn FalseConstant(this: *mut Self) -> *mut Node {
        Self::HeapConstantNoHole(
            this,
            &Handle::<HeapObject>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ) as *mut FactoryBase<Factory>,
            )),
        )
    }

    pub unsafe fn TrueConstant(this: *mut Self) -> *mut Node {
        Self::HeapConstantNoHole(
            this,
            &Handle::<HeapObject>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ) as *mut FactoryBase<Factory>,
            )),
        )
    }

    pub unsafe fn UndefinedConstant(this: *mut Self) -> *mut Node {
        Self::HeapConstantNoHole(
            this,
            &Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ) as *mut FactoryBase<Factory>,
            )),
        )
    }

    pub unsafe fn EmptyFrameState(this: *mut Self) -> *mut Node {
        let state_values = TFGraph::NewNode(
            Self::graph(this),
            CommonOperatorBuilder::StateValues(Self::common(this), 0, SparseInputMask::Dense()),
        );
        let function_info = CommonOperatorBuilder::CreateFrameStateFunctionInfo(
            Self::common(this),
            frame_state_type::kUnoptimizedFunction,
            0,
            0,
            0,
            Handle::<SharedFunctionInfo>::new(),
            Handle::<BytecodeArray>::new(),
        );
        TFGraph::NewNode_Node_ptr_8d33(
            Self::graph(this),
            CommonOperatorBuilder::FrameState(
                Self::common(this),
                BytecodeOffset::None_(),
                OutputFrameStateCombine::Ignore(),
                function_info,
            ),
            state_values,
            state_values,
            state_values,
            Self::NumberConstant(this, 0.0),
            Self::UndefinedConstant(this),
            TFGraph::start(Self::graph(this)),
        )
    }

    pub unsafe fn IsFalseConstant(ret: *mut Matcher<*mut Node>, this: *mut Self) {
        IsHeapConstant(
            ret,
            Handle::<HeapObject>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ) as *mut FactoryBase<Factory>,
            )),
        );
    }

    pub unsafe fn IsTrueConstant(ret: *mut Matcher<*mut Node>, this: *mut Self) {
        IsHeapConstant(
            ret,
            Handle::<HeapObject>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ) as *mut FactoryBase<Factory>,
            )),
        );
    }

    pub unsafe fn IsNullConstant(ret: *mut Matcher<*mut Node>, this: *mut Self) {
        IsHeapConstant(
            ret,
            Handle::<HeapObject>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ) as *mut FactoryBase<Factory>,
            )),
        );
    }

    pub unsafe fn IsUndefinedConstant(ret: *mut Matcher<*mut Node>, this: *mut Self) {
        IsHeapConstant(
            ret,
            Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ) as *mut FactoryBase<Factory>,
            )),
        );
    }
}

impl TypedGraphTest {
    pub unsafe fn ctor(this: *mut Self, num_parameters: i32) {
        GraphTest::ctor(this as *mut GraphTest, num_parameters);
        *(this as *mut *const rt::Table) = &raw const TypedGraphTest_VTABLE.0.0.slots as *const rt::Table;
        Typer::ctor(
            &raw mut (*this).typer_,
            GraphTest::broker(this as *mut GraphTest),
            <Flags<u8>>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TypedGraphTest_VTABLE.0.0.slots as *const rt::Table;
        Typer::dtor(&raw mut (*this).typer_);
        GraphTest::dtor(this as *mut GraphTest);
    }
}

pub static kDummyOperator: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kDummyOperator() {
    Operator::ctor(
        kDummyOperator.start(),
        0,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        c"Dummy".as_ptr(),
        0,
        0,
        0,
        1,
        0,
        0,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTest_NewNode_Test {
    pub base: GraphTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTest_NewNode_Test_vtable {
    pub destroy: unsafe fn(*mut GraphTest_NewNode_Test),
    pub delete: unsafe fn(*mut GraphTest_NewNode_Test),
    pub SetUp: unsafe fn(*mut GraphTest_NewNode_Test),
    pub TearDown: unsafe fn(*mut GraphTest_NewNode_Test),
    pub TestBody: unsafe fn(*mut GraphTest_NewNode_Test),
    pub Setup: unsafe fn(*mut GraphTest_NewNode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphTest_NewNode_Test_VTABLE: rt::Const<(rt::VTable<GraphTest_NewNode_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphTest_NewNode_Test_vtable {
            destroy: GraphTest_NewNode_Test::dtor,
            delete: |p0| unsafe {
                GraphTest_NewNode_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: GraphTest_NewNode_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GraphTest_NewNode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTest::ctor(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = &raw const GraphTest_NewNode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n0 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), kDummyOperator.p());
        let n1 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), kDummyOperator.p());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_3c793::<Node>(
                &raw mut gtest_ar,
                c"n0".as_ptr(),
                c"n1".as_ptr(),
                &raw const n0,
                &raw const n1,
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
                        c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_u32_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"n0->id()".as_ptr(), &0, &Node::id(n0));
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
                        c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_u32_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"n1->id()".as_ptr(), &0, &Node::id(n1));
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
                        c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_54916(
                &raw mut gtest_ar,
                c"n0->id()".as_ptr(),
                c"n1->id()".as_ptr(),
                &Node::id(n0),
                &Node::id(n1),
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
                        c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"&kDummyOperator".as_ptr(),
                c"n0->op()".as_ptr(),
                &kDummyOperator.p(),
                &Node::op(n0),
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
                        c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"&kDummyOperator".as_ptr(),
                c"n1->op()".as_ptr(),
                &kDummyOperator.p(),
                &Node::op(n1),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static GraphTest_NewNode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphTest_NewNode_Test_test_info_() {
    *GraphTest_NewNode_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3bc1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GraphTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NewNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            GetTypeId_GraphTest(),
            SuiteApiResolver::<GraphTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<GraphTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                157,
            ),
            unique_ptr_3bc1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GraphTest_NewNode_Test>>(TestFactoryImpl::<
                    GraphTest_NewNode_Test,
                >::internal_new_ad239(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphTest_NewNode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTest {
    pub base: TestWithNativeContextAndZone,
    pub data_: __Cr_unique_ptr_Data_acd81,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTest_vtable {
    pub destroy: unsafe fn(*mut GraphTest),
    pub delete: unsafe fn(*mut GraphTest),
    pub SetUp: unsafe fn(*mut GraphTest),
    pub TearDown: unsafe fn(*mut GraphTest),
    pub TestBody: unsafe fn(*mut GraphTest),
    pub Setup: unsafe fn(*mut GraphTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphTest_VTABLE: rt::Const<(rt::VTable<GraphTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphTest_vtable {
        destroy: GraphTest::dtor,
        delete: |p0| unsafe {
            GraphTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const GraphTest_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_Data_acd81::__Cr_dtor_445f9(&raw mut (*this).data_);
        TestWithNativeContextAndZone::internal_dtor_28ead(this as *mut TestWithNativeContextAndZone);
    }

    #[inline]
    pub unsafe fn start(this: *mut Self) -> *mut Node { TFGraph::start(Self::graph(this)) }

    #[inline]
    pub unsafe fn Uint32Constant(this: *mut Self, value: u32) -> *mut Node {
        Self::Int32Constant(this, base_bit_cast_T_144_2b5b3::<u32, i32>(&raw const value))
    }

    #[inline]
    pub unsafe fn Uint64Constant(this: *mut Self, value: usize) -> *mut Node {
        Self::Int64Constant(this, base_bit_cast_T_144_2b5b3::<usize, isize>(&raw const value))
    }

    #[inline]
    pub unsafe fn IsBooleanConstant(ret: *mut Matcher<*mut Node>, this: *mut Self, value: bool) {
        if value {
            Self::IsTrueConstant(ret, this);
        } else {
            Self::IsFalseConstant(ret, this);
        }
    }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder { &raw mut (*(*this).data_.op_arrow()).common_ }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { &raw mut (*(*this).data_.op_arrow()).graph_ }

    #[inline]
    pub unsafe fn source_positions(this: *mut Self) -> *mut SourcePositionTable {
        &raw mut (*(*this).data_.op_arrow()).source_positions_
    }

    #[inline]
    pub unsafe fn node_origins(this: *mut Self) -> *mut NodeOriginTable {
        &raw mut (*(*this).data_.op_arrow()).node_origins_
    }

    #[inline]
    pub unsafe fn broker(this: *mut Self) -> *mut JSHeapBroker { &raw mut (*(*this).data_.op_arrow()).broker_ }

    #[inline]
    pub unsafe fn CanonicalHandle<T: Copy>(this: *mut Self, object: internal_Tagged_c3d49<T>) -> Handle<T> {
        JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_084a3::<T>(Self::broker(this), object)
    }

    #[inline]
    pub unsafe fn CanonicalHandle_83<T: Copy>(this: *mut Self, handle: Handle<T>) -> Handle<T> {
        Self::CanonicalHandle::<T>(this, handle.internal_op_deref_const_a21ff())
    }

    #[inline]
    pub unsafe fn tick_counter(this: *mut Self) -> *mut TickCounter {
        &raw mut (*(*this).data_.op_arrow()).tick_counter_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTest_Data {
    pub common_: CommonOperatorBuilder,
    pub graph_: TFGraph,
    pub broker_: JSHeapBroker,
    pub broker_scope_: JSHeapBrokerScopeForTesting,
    pub persistent_scope_: __Cr_optional_695cf<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>,
    pub current_broker_: CurrentHeapBrokerScope,
    pub source_positions_: SourcePositionTable,
    pub node_origins_: NodeOriginTable,
    pub tick_counter_: TickCounter,
    pub num_parameters_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedGraphTest {
    pub base: GraphTest,
    pub typer_: Typer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedGraphTest_vtable {
    pub destroy: unsafe fn(*mut TypedGraphTest),
    pub delete: unsafe fn(*mut TypedGraphTest),
    pub SetUp: unsafe fn(*mut TypedGraphTest),
    pub TearDown: unsafe fn(*mut TypedGraphTest),
    pub TestBody: unsafe fn(*mut TypedGraphTest),
    pub Setup: unsafe fn(*mut TypedGraphTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedGraphTest_VTABLE: rt::Const<(rt::VTable<TypedGraphTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedGraphTest_vtable {
        destroy: TypedGraphTest::dtor,
        delete: |p0| unsafe {
            TypedGraphTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));
