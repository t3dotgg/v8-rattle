// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-call-reducer-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_09b4_283bee58df1209b4, __Cr_unique_ptr_9a3d_19a3d, __Cr_unique_ptr_f0ef_7f0ef, make_unique_T_712,
    unique_ptr_0739, unique_ptr_1f63, unique_ptr_22e8, unique_ptr_2fe4, unique_ptr_3c89, unique_ptr_4a1e,
    unique_ptr_5220, unique_ptr_5b55, unique_ptr_6dd0, unique_ptr_7a8c, unique_ptr_7ecf, unique_ptr_82a0,
    unique_ptr_8e24, unique_ptr_91d1, unique_ptr_a3de, unique_ptr_b961, unique_ptr_bb1b, unique_ptr_bc16,
    unique_ptr_d061, unique_ptr_e69f, unique_ptr_f41d, unique_ptr_fe68,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::ctype::toupper;
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734};
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::common::globals::{allocation_type, convert_receiver_mode, speculation_mode};
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{OutputFrameStateCombine, frame_state_type};
use crate::src::compiler::globals::call_feedback_relation;
use crate::src::compiler::graph_reducer::{AdvancedReducer_Editor, GraphReducer, Reduction};
use crate::src::compiler::js_call_reducer::JSCallReducer;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::{CallFrequency, JSCallOrConstructNode, JSOperatorBuilder};
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::lib::string::op_add_i8_char_traits_i8_allocator_i8_3759;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::{FeedbackVector, FeedbackVectorSpec};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSReceiver};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::objects::union::JSAny;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot};
use crate::test_::unittests::compiler::graph_unittest::{GraphTest, TypedGraphTest};
use crate::test_::unittests::compiler::node_test_utils::{
    IsJSParseInt, IsNumberClz32, IsNumberConstant, IsNumberIsFinite, IsNumberIsNaN, IsNumberMax, IsNumberMin,
    IsNumberToUint32, IsObjectIsFiniteNumber, IsObjectIsInteger, IsObjectIsNaN, IsObjectIsSafeInteger,
    IsSpeculativeToNumber, IsStringFromSingleCharCode,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MakePredicateFormatterFromMatcher_Matcher_Node_ptr, MakePredicateFormatterFromMatcher_string,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_JSCallReducerTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, TestWithNativeContextAndZone, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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
pub struct JSCallReducerTest {
    pub base: TypedGraphTest,
    pub javascript_: JSOperatorBuilder,
    pub deps_: CompilationDependencies,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest),
    pub delete: unsafe fn(*mut JSCallReducerTest),
    pub SetUp: unsafe fn(*mut JSCallReducerTest),
    pub TearDown: unsafe fn(*mut JSCallReducerTest),
    pub TestBody: unsafe fn(*mut JSCallReducerTest),
    pub Setup: unsafe fn(*mut JSCallReducerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_VTABLE: rt::Const<(rt::VTable<JSCallReducerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSCallReducerTest_vtable {
            destroy: JSCallReducerTest::dtor,
            delete: |p0| unsafe {
                JSCallReducerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JSCallReducerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedGraphTest::ctor(this as *mut TypedGraphTest, 3);
        *(this as *mut *const rt::Table) = &raw const JSCallReducerTest_VTABLE.0.0.slots as *const rt::Table;
        JSOperatorBuilder::ctor(
            &raw mut (*this).javascript_,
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
        *(this as *mut *const rt::Table) = &raw const JSCallReducerTest_VTABLE.0.0.slots as *const rt::Table;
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
        rt::local!(simplified, SimplifiedOperatorBuilder);
        SimplifiedOperatorBuilder::ctor(
            simplified,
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
            Self::javascript(this),
            simplified,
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
        rt::local!(reducer, JSCallReducer);
        JSCallReducer::ctor(
            reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            jsgraph,
            GraphTest::broker(this as *mut GraphTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            <Flags<u32>>::base_new_T_a7beb(JSCallReducer::kNoFlags),
        );
        let _reducer = rt::guard(reducer);
        JSCallReducer::Reduce(reducer, node)
    }

    #[inline]
    pub unsafe fn javascript(this: *mut Self) -> *mut JSOperatorBuilder { &raw mut (*this).javascript_ }

    #[inline]
    pub unsafe fn GlobalFunction(this: *mut Self, name: *const i8) -> *mut Node {
        let f = internal_Cast_T_SourceLocation_520_d4b93::<Object, JSFunction>(
            Object::GetProperty_Isolate_ptr(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSGlobalObject>(Isolate::global_object(
                    WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                )),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                            WithDefaultPlatformMixin<Test>,
                            0,
                        >(
                            this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
                        )) as *mut FactoryBase<Factory>,
                        name,
                        allocation_type::kYoung,
                    ),
                ),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        );
        GraphTest::HeapConstantNoHole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::new_T_172::<JSFunction>(GraphTest::CanonicalHandle_83::<JSFunction>(
                this as *mut GraphTest,
                f,
            )),
        )
    }

    #[inline]
    pub unsafe fn MathFunction(this: *mut Self, name: *const basic_string<i8>) -> *mut Node {
        let m = DirectHandle::<JSAny>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            JSAny,
        >(
            JSReceiver::GetProperty_DirectHandle_Name(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSGlobalObject>(Isolate::global_object(
                    WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                )),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                            WithDefaultPlatformMixin<Test>,
                            0,
                        >(
                            this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
                        )) as *mut FactoryBase<Factory>,
                        c"Math".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        let f = internal_Cast_T_SourceLocation_520_d4b93::<Object, JSFunction>(
            Object::GetProperty_Isolate_ptr(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                m,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                            WithDefaultPlatformMixin<Test>,
                            0,
                        >(
                            this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
                        )) as *mut FactoryBase<Factory>,
                        <basic_string<i8>>::__Cr_c_str_const_e0295(name),
                        allocation_type::kYoung,
                    ),
                ),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        );
        GraphTest::HeapConstantNoHole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::new_T_172::<JSFunction>(GraphTest::CanonicalHandle_83::<JSFunction>(
                this as *mut GraphTest,
                f,
            )),
        )
    }

    #[inline]
    pub unsafe fn StringFunction(this: *mut Self, name: *const i8) -> *mut Node {
        let m = DirectHandle::<JSAny>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            JSAny,
        >(
            JSReceiver::GetProperty_DirectHandle_Name(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSGlobalObject>(Isolate::global_object(
                    WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                )),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                            WithDefaultPlatformMixin<Test>,
                            0,
                        >(
                            this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
                        )) as *mut FactoryBase<Factory>,
                        c"String".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        let f = internal_Cast_T_SourceLocation_520_d4b93::<Object, JSFunction>(
            Object::GetProperty_Isolate_ptr(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                m,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                            WithDefaultPlatformMixin<Test>,
                            0,
                        >(
                            this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
                        )) as *mut FactoryBase<Factory>,
                        name,
                        allocation_type::kYoung,
                    ),
                ),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        );
        GraphTest::HeapConstantNoHole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::new_T_172::<JSFunction>(GraphTest::CanonicalHandle_83::<JSFunction>(
                this as *mut GraphTest,
                f,
            )),
        )
    }

    #[inline]
    pub unsafe fn NumberFunction(this: *mut Self, name: *const i8) -> *mut Node {
        let m = DirectHandle::<JSAny>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            JSAny,
        >(
            JSReceiver::GetProperty_DirectHandle_Name(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSGlobalObject>(Isolate::global_object(
                    WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                )),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                            WithDefaultPlatformMixin<Test>,
                            0,
                        >(
                            this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
                        )) as *mut FactoryBase<Factory>,
                        c"Number".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        let f = internal_Cast_T_SourceLocation_520_d4b93::<Object, JSFunction>(
            Object::GetProperty_Isolate_ptr(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                m,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                            WithDefaultPlatformMixin<Test>,
                            0,
                        >(
                            this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
                        )) as *mut FactoryBase<Factory>,
                        name,
                        allocation_type::kYoung,
                    ),
                ),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        );
        GraphTest::HeapConstantNoHole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::new_T_172::<JSFunction>(GraphTest::CanonicalHandle_83::<JSFunction>(
                this as *mut GraphTest,
                f,
            )),
        )
    }

    #[inline]
    pub unsafe fn op_name_for(ret: *mut basic_string<i8>, this: *mut Self, fnc: *const i8) {
        rt::local!(string_fnc, basic_string<i8>);
        <basic_string<i8>>::ctor_0(string_fnc, fnc, rt::zeroed!(allocator<i8>));
        let _string_fnc = rt::guard(string_fnc);
        let initial = toupper(*fnc.add(0) as i32) as i8;
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_3759(
                t_1.p(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"Number".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                initial,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(ret, t_1.live(), {
                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_3.p(), string_fnc, 1, usize::MAX);
                t_3.live()
            });
        }
    }

    #[inline]
    pub unsafe fn Call(this: *mut Self, arity: i32) -> *const Operator {
        rt::local!(spec_, FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(spec_, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        FeedbackVectorSpec::AddCallICSlot(spec_);
        let vector = FeedbackVector::NewForTesting(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            spec_,
        );
        rt::local!(feedback, FeedbackSource);
        FeedbackSource::ctor_Handle_FeedbackVector(feedback, vector, FeedbackSlot::new_i32(0));
        JSOperatorBuilder::Call(
            Self::javascript(this),
            JSCallOrConstructNode::ArityForArgc(arity) as usize,
            &CallFrequency::new(),
            feedback,
            convert_receiver_mode::kAny,
            speculation_mode::kAllowSpeculation,
            call_feedback_relation::kTarget,
        )
    }

    #[inline]
    pub unsafe fn DummyFrameState(this: *mut Self) -> *mut Node {
        let function_info = CommonOperatorBuilder::CreateFrameStateFunctionInfo(
            GraphTest::common(this as *mut GraphTest),
            frame_state_type::kUnoptimizedFunction,
            0,
            0,
            0,
            Handle::<SharedFunctionInfo>::new(),
            Handle::<BytecodeArray>::new(),
        );
        TFGraph::NewNode_Node_ptr_8d33(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::FrameState(
                GraphTest::common(this as *mut GraphTest),
                BytecodeOffset::new(42),
                OutputFrameStateCombine::Ignore(),
                function_info,
            ),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_PromiseConstructorNoArgs_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_PromiseConstructorNoArgs_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_PromiseConstructorNoArgs_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_PromiseConstructorNoArgs_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_PromiseConstructorNoArgs_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_PromiseConstructorNoArgs_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_PromiseConstructorNoArgs_Test),
    pub Setup:
        unsafe fn(*mut JSCallReducerTest_PromiseConstructorNoArgs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_PromiseConstructorNoArgs_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_PromiseConstructorNoArgs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_PromiseConstructorNoArgs_Test_vtable {
        destroy: JSCallReducerTest_PromiseConstructorNoArgs_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_PromiseConstructorNoArgs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_PromiseConstructorNoArgs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_PromiseConstructorNoArgs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_PromiseConstructorNoArgs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let promise = GraphTest::HeapConstantNoHole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::new_T_172::<JSFunction>(GraphTest::CanonicalHandle::<JSFunction>(
                this as *mut GraphTest,
                Context::promise_function(
                    WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                        WithDefaultPlatformMixin<Test>,
                    >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>)
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *const Context,
                ),
            )),
        );
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let construct = TFGraph::NewNode_Node_ptr_c434(
            GraphTest::graph(this as *mut GraphTest),
            JSOperatorBuilder::Construct(
                JSCallReducerTest::javascript(this as *mut JSCallReducerTest),
                JSCallOrConstructNode::ArityForArgc(0) as u32,
                &CallFrequency::new(),
                &FeedbackSource::new(),
            ),
            promise,
            promise,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, construct);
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
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        144,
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
}

pub static JSCallReducerTest_PromiseConstructorNoArgs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_PromiseConstructorNoArgs_Test_test_info_() {
    *JSCallReducerTest_PromiseConstructorNoArgs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bb1b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PromiseConstructorNoArgs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                129,
            ),
            unique_ptr_bb1b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_PromiseConstructorNoArgs_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_PromiseConstructorNoArgs_Test>::internal_new_29e1b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_PromiseConstructorNoArgs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_PromiseConstructorSubclass_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_PromiseConstructorSubclass_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_PromiseConstructorSubclass_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_PromiseConstructorSubclass_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_PromiseConstructorSubclass_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_PromiseConstructorSubclass_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_PromiseConstructorSubclass_Test),
    pub Setup:
        unsafe fn(*mut JSCallReducerTest_PromiseConstructorSubclass_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_PromiseConstructorSubclass_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_PromiseConstructorSubclass_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_PromiseConstructorSubclass_Test_vtable {
        destroy: JSCallReducerTest_PromiseConstructorSubclass_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_PromiseConstructorSubclass_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_PromiseConstructorSubclass_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_PromiseConstructorSubclass_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_PromiseConstructorSubclass_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let promise = GraphTest::HeapConstantNoHole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::new_T_172::<JSFunction>(GraphTest::CanonicalHandle::<JSFunction>(
                this as *mut GraphTest,
                Context::promise_function(
                    WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                        WithDefaultPlatformMixin<Test>,
                    >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>)
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *const Context,
                ),
            )),
        );
        let new_target = GraphTest::HeapConstantNoHole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::new_T_172::<JSFunction>(GraphTest::CanonicalHandle::<JSFunction>(
                this as *mut GraphTest,
                Context::array_function(
                    WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                        WithDefaultPlatformMixin<Test>,
                    >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>)
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *const Context,
                ),
            )),
        );
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let executor = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let construct = TFGraph::NewNode_Node_ptr_25e6(
            GraphTest::graph(this as *mut GraphTest),
            JSOperatorBuilder::Construct(
                JSCallReducerTest::javascript(this as *mut JSCallReducerTest),
                JSCallOrConstructNode::ArityForArgc(1) as u32,
                &CallFrequency::new(),
                &FeedbackSource::new(),
            ),
            promise,
            new_target,
            executor,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, construct);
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
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        165,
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
}

pub static JSCallReducerTest_PromiseConstructorSubclass_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_PromiseConstructorSubclass_Test_test_info_() {
    *JSCallReducerTest_PromiseConstructorSubclass_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_22e8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PromiseConstructorSubclass".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                147,
            ),
            unique_ptr_22e8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_PromiseConstructorSubclass_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_PromiseConstructorSubclass_Test>::internal_new_d4d3f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_PromiseConstructorSubclass_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_PromiseConstructorBasic_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_PromiseConstructorBasic_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_PromiseConstructorBasic_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_PromiseConstructorBasic_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_PromiseConstructorBasic_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_PromiseConstructorBasic_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_PromiseConstructorBasic_Test),
    pub Setup:
        unsafe fn(*mut JSCallReducerTest_PromiseConstructorBasic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_PromiseConstructorBasic_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_PromiseConstructorBasic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_PromiseConstructorBasic_Test_vtable {
        destroy: JSCallReducerTest_PromiseConstructorBasic_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_PromiseConstructorBasic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_PromiseConstructorBasic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_PromiseConstructorBasic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_PromiseConstructorBasic_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let promise = GraphTest::HeapConstantNoHole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::new_T_172::<JSFunction>(GraphTest::CanonicalHandle::<JSFunction>(
                this as *mut GraphTest,
                Context::promise_function(
                    WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                        WithDefaultPlatformMixin<Test>,
                    >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>)
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *const Context,
                ),
            )),
        );
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let executor = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let construct = TFGraph::NewNode_Node_ptr_25e6(
            GraphTest::graph(this as *mut GraphTest),
            JSOperatorBuilder::Construct(
                JSCallReducerTest::javascript(this as *mut JSCallReducerTest),
                JSCallOrConstructNode::ArityForArgc(1) as u32,
                &CallFrequency::new(),
                &FeedbackSource::new(),
            ),
            promise,
            promise,
            executor,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, construct);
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
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        183,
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
    }
}

pub static JSCallReducerTest_PromiseConstructorBasic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_PromiseConstructorBasic_Test_test_info_() {
    *JSCallReducerTest_PromiseConstructorBasic_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4a1e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PromiseConstructorBasic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                168,
            ),
            unique_ptr_4a1e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_PromiseConstructorBasic_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_PromiseConstructorBasic_Test>::internal_new_52ffa(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_PromiseConstructorBasic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

/// Exactly the same as PromiseConstructorBasic which expects a reduction,
/// except that we invalidate the protector cell.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_PromiseConstructorWithHook_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_PromiseConstructorWithHook_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_PromiseConstructorWithHook_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_PromiseConstructorWithHook_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_PromiseConstructorWithHook_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_PromiseConstructorWithHook_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_PromiseConstructorWithHook_Test),
    pub Setup:
        unsafe fn(*mut JSCallReducerTest_PromiseConstructorWithHook_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_PromiseConstructorWithHook_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_PromiseConstructorWithHook_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_PromiseConstructorWithHook_Test_vtable {
        destroy: JSCallReducerTest_PromiseConstructorWithHook_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_PromiseConstructorWithHook_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_PromiseConstructorWithHook_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_PromiseConstructorWithHook_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_PromiseConstructorWithHook_Test_VTABLE.0.0.slots as *const rt::Table;
        // Exactly the same as PromiseConstructorBasic which expects a reduction,
        // except that we invalidate the protector cell.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let promise = GraphTest::HeapConstantNoHole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::new_T_172::<JSFunction>(GraphTest::CanonicalHandle::<JSFunction>(
                this as *mut GraphTest,
                Context::promise_function(
                    WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                        WithDefaultPlatformMixin<Test>,
                    >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>)
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *const Context,
                ),
            )),
        );
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let executor = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let construct = TFGraph::NewNode_Node_ptr_25e6(
            GraphTest::graph(this as *mut GraphTest),
            JSOperatorBuilder::Construct(
                JSCallReducerTest::javascript(this as *mut JSCallReducerTest),
                JSCallOrConstructNode::ArityForArgc(1) as u32,
                &CallFrequency::new(),
                &FeedbackSource::new(),
            ),
            promise,
            promise,
            executor,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        Protectors::InvalidatePromiseHook(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
            WithDefaultPlatformMixin<Test>,
            0,
        >(
            this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
        ));
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, construct);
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
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        206,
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
}

pub static JSCallReducerTest_PromiseConstructorWithHook_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_PromiseConstructorWithHook_Test_test_info_() {
    *JSCallReducerTest_PromiseConstructorWithHook_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f41d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PromiseConstructorWithHook".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                188,
            ),
            unique_ptr_f41d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_PromiseConstructorWithHook_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_PromiseConstructorWithHook_Test>::internal_new_5cf4c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_PromiseConstructorWithHook_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

// -----------------------------------------------------------------------------
// Math unaries

pub static kMathUnaries: rt::Global<[*const i8; 26]> = rt::Global::new([
    c"abs".as_ptr(),
    c"acos".as_ptr(),
    c"acosh".as_ptr(),
    c"asin".as_ptr(),
    c"asinh".as_ptr(),
    c"atan".as_ptr(),
    c"cbrt".as_ptr(),
    c"ceil".as_ptr(),
    c"cos".as_ptr(),
    c"cosh".as_ptr(),
    c"exp".as_ptr(),
    c"expm1".as_ptr(),
    c"floor".as_ptr(),
    c"fround".as_ptr(),
    c"log".as_ptr(),
    c"log1p".as_ptr(),
    c"log10".as_ptr(),
    c"log2".as_ptr(),
    c"round".as_ptr(),
    c"sign".as_ptr(),
    c"sin".as_ptr(),
    c"sinh".as_ptr(),
    c"sqrt".as_ptr(),
    c"tan".as_ptr(),
    c"tanh".as_ptr(),
    c"trunc".as_ptr(),
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathUnaryWithNumber_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathUnaryWithNumber_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_MathUnaryWithNumber_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_MathUnaryWithNumber_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_MathUnaryWithNumber_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_MathUnaryWithNumber_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_MathUnaryWithNumber_Test),
    pub Setup: unsafe fn(*mut JSCallReducerTest_MathUnaryWithNumber_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_MathUnaryWithNumber_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_MathUnaryWithNumber_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_MathUnaryWithNumber_Test_vtable {
        destroy: JSCallReducerTest_MathUnaryWithNumber_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_MathUnaryWithNumber_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_MathUnaryWithNumber_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_MathUnaryWithNumber_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_MathUnaryWithNumber_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for fnc in rt::values_in(kMathUnaries.p()) {
            let mut fnc_done = false;
            while !fnc_done {
                {
                    rt::local!(gtest_trace_223, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_223,
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            223,
                            Message::op_shl_const_i8(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<4>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"fnc".as_ptr() as *const [i8; 4],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                fnc,
                            ),
                        );
                    }
                    let _gtest_trace_223 = rt::guard(gtest_trace_223);
                    while !fnc_done {
                        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
                        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
                        let jsfunction: *mut Node = {
                            rt::temp!(t_2, basic_string<i8>);
                            <basic_string<i8>>::ctor_0(t_2.p(), fnc, rt::zeroed!(allocator<i8>));
                            JSCallReducerTest::MathFunction(this as *mut JSCallReducerTest, t_2.live())
                        };
                        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
                        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
                        let call = TFGraph::NewNode_Node_ptr_25e6(
                            GraphTest::graph(this as *mut GraphTest),
                            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 1),
                            jsfunction,
                            GraphTest::UndefinedConstant(this as *mut GraphTest),
                            p0,
                            feedback,
                            context,
                            frame_state,
                            effect,
                            control,
                        );
                        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_3, Message);
                                    rt::temp!(t_6, basic_string<i8>);
                                    rt::temp!(t_5, AssertHelper);
                                    Message::ctor(t_3.p());
                                    let a_4 = t_3.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_5.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc"
                                                .as_ptr(),
                                            __size_: 57,
                                            _of: std::marker::PhantomData,
                                        },
                                        235,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_6.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"r.Changed()".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_6.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_5.live(), a_4);
                                }
                                return;
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::temp!(t_8, basic_string<i8>);
                                rt::temp!(t_7, PredicateFormatterFromMatcher<basic_string<i8>>);
                                rt::temp!(t_9, basic_string<i8>);
                                MakePredicateFormatterFromMatcher_string(t_7.p(), {
                                    JSCallReducerTest::op_name_for(t_8.p(), this as *mut JSCallReducerTest, fnc);
                                    t_8.live()
                                });
                                PredicateFormatterFromMatcher::<basic_string<i8>>::internal_call_string_i8_ptr_string_ref_const_1693_75e63(&raw mut gtest_ar, t_7.live(), c"std::string(IrOpcode::Mnemonic(r.replacement()->opcode()))".as_ptr(), {
                                    <basic_string<i8>>::ctor_0(t_9.p(), IrOpcode::Mnemonic(Node::opcode(r.replacement())), rt::zeroed!(allocator<i8>));
                                    t_9.live()
                                });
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
                                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                                        237,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_12.live(), a_11);
                                }
                            }
                        }
                        fnc_done = true;
                    }
                }
            }
        }
    }
}

pub static JSCallReducerTest_MathUnaryWithNumber_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_MathUnaryWithNumber_Test_test_info_() {
    *JSCallReducerTest_MathUnaryWithNumber_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a3de);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MathUnaryWithNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    222,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                222,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                222,
            ),
            unique_ptr_a3de::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_MathUnaryWithNumber_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_MathUnaryWithNumber_Test>::internal_new_00395(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_MathUnaryWithNumber_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

// -----------------------------------------------------------------------------
// Math binaries

pub static kMathBinaries: rt::Global<[*const i8; 2]> = rt::Global::new([c"atan2".as_ptr(), c"pow".as_ptr()]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathBinaryWithNumber_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathBinaryWithNumber_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_MathBinaryWithNumber_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_MathBinaryWithNumber_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_MathBinaryWithNumber_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_MathBinaryWithNumber_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_MathBinaryWithNumber_Test),
    pub Setup: unsafe fn(*mut JSCallReducerTest_MathBinaryWithNumber_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_MathBinaryWithNumber_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_MathBinaryWithNumber_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_MathBinaryWithNumber_Test_vtable {
        destroy: JSCallReducerTest_MathBinaryWithNumber_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_MathBinaryWithNumber_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_MathBinaryWithNumber_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_MathBinaryWithNumber_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_MathBinaryWithNumber_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for fnc in rt::values_in(kMathBinaries.p()) {
            let mut fnc_done = false;
            while !fnc_done {
                {
                    rt::local!(gtest_trace_251, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_251,
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            251,
                            Message::op_shl_const_i8(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<4>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"fnc".as_ptr() as *const [i8; 4],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                fnc,
                            ),
                        );
                    }
                    let _gtest_trace_251 = rt::guard(gtest_trace_251);
                    while !fnc_done {
                        let jsfunction: *mut Node = {
                            rt::temp!(t_2, basic_string<i8>);
                            <basic_string<i8>>::ctor_0(t_2.p(), fnc, rt::zeroed!(allocator<i8>));
                            JSCallReducerTest::MathFunction(this as *mut JSCallReducerTest, t_2.live())
                        };
                        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
                        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
                        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
                        let p1 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
                        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
                        let call = TFGraph::NewNode_Node_ptr_f492(
                            GraphTest::graph(this as *mut GraphTest),
                            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 2),
                            jsfunction,
                            GraphTest::UndefinedConstant(this as *mut GraphTest),
                            p0,
                            p1,
                            feedback,
                            context,
                            frame_state,
                            effect,
                            control,
                        );
                        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_3, Message);
                                    rt::temp!(t_6, basic_string<i8>);
                                    rt::temp!(t_5, AssertHelper);
                                    Message::ctor(t_3.p());
                                    let a_4 = t_3.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_5.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc"
                                                .as_ptr(),
                                            __size_: 57,
                                            _of: std::marker::PhantomData,
                                        },
                                        266,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_6.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"r.Changed()".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_6.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_5.live(), a_4);
                                }
                                return;
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::temp!(t_8, basic_string<i8>);
                                rt::temp!(t_7, PredicateFormatterFromMatcher<basic_string<i8>>);
                                rt::temp!(t_9, basic_string<i8>);
                                MakePredicateFormatterFromMatcher_string(t_7.p(), {
                                    JSCallReducerTest::op_name_for(t_8.p(), this as *mut JSCallReducerTest, fnc);
                                    t_8.live()
                                });
                                PredicateFormatterFromMatcher::<basic_string<i8>>::internal_call_string_i8_ptr_string_ref_const_1693_75e63(&raw mut gtest_ar, t_7.live(), c"std::string(IrOpcode::Mnemonic(r.replacement()->opcode()))".as_ptr(), {
                                    <basic_string<i8>>::ctor_0(t_9.p(), IrOpcode::Mnemonic(Node::opcode(r.replacement())), rt::zeroed!(allocator<i8>));
                                    t_9.live()
                                });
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
                                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                                        268,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_12.live(), a_11);
                                }
                            }
                        }
                        fnc_done = true;
                    }
                }
            }
        }
    }
}

pub static JSCallReducerTest_MathBinaryWithNumber_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_MathBinaryWithNumber_Test_test_info_() {
    *JSCallReducerTest_MathBinaryWithNumber_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f0ef_7f0ef);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MathBinaryWithNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    250,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                250,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                250,
            ),
            __Cr_unique_ptr_f0ef_7f0ef::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_MathBinaryWithNumber_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_MathBinaryWithNumber_Test>::internal_new_f5f1d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_MathBinaryWithNumber_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

// -----------------------------------------------------------------------------
// Math.clz32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathClz32WithUnsigned32_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathClz32WithUnsigned32_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_MathClz32WithUnsigned32_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_MathClz32WithUnsigned32_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_MathClz32WithUnsigned32_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_MathClz32WithUnsigned32_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_MathClz32WithUnsigned32_Test),
    pub Setup:
        unsafe fn(*mut JSCallReducerTest_MathClz32WithUnsigned32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_MathClz32WithUnsigned32_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_MathClz32WithUnsigned32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_MathClz32WithUnsigned32_Test_vtable {
        destroy: JSCallReducerTest_MathClz32WithUnsigned32_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_MathClz32WithUnsigned32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_MathClz32WithUnsigned32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_MathClz32WithUnsigned32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_MathClz32WithUnsigned32_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Math.clz32
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"clz32".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::MathFunction(this as *mut JSCallReducerTest, t_1.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned32(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_25e6(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 1),
            jsfunction,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        289,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                    IsNumberClz32(t_7.p(), {
                        IsNumberToUint32(t_8.p(), {
                            IsSpeculativeToNumber(t_9.p(), {
                                <Matcher<*mut Node>>::ctor_Node_ptr(t_10.p(), p0);
                                t_10.live()
                            });
                            t_9.live()
                        });
                        t_8.live()
                    });
                    t_7.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static JSCallReducerTest_MathClz32WithUnsigned32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_MathClz32WithUnsigned32_Test_test_info_() {
    *JSCallReducerTest_MathClz32WithUnsigned32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bc16);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MathClz32WithUnsigned32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    275,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                275,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                275,
            ),
            unique_ptr_bc16::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_MathClz32WithUnsigned32_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_MathClz32WithUnsigned32_Test>::internal_new_bad18(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_MathClz32WithUnsigned32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test),
    pub Setup:
        unsafe fn(*mut JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test_vtable {
        destroy: JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"clz32".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::MathFunction(this as *mut JSCallReducerTest, t_1.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_c434(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 0),
            jsfunction,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        307,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, Matcher<f64>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                    IsNumberConstant(t_7.p(), {
                        <Matcher<f64>>::ctor_f64(t_8.p(), 32.0);
                        t_8.live()
                    });
                    t_7.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        308,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test_test_info_() {
    *JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2fe4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MathClz32WithUnsigned32NoArg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    294,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                294,
            ),
            unique_ptr_2fe4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test>::internal_new_77047(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_MathClz32WithUnsigned32NoArg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

// -----------------------------------------------------------------------------
// Math.imul

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathImulWithUnsigned32_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathImulWithUnsigned32_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_MathImulWithUnsigned32_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_MathImulWithUnsigned32_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_MathImulWithUnsigned32_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_MathImulWithUnsigned32_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_MathImulWithUnsigned32_Test),
    pub Setup: unsafe fn(*mut JSCallReducerTest_MathImulWithUnsigned32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_MathImulWithUnsigned32_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_MathImulWithUnsigned32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_MathImulWithUnsigned32_Test_vtable {
        destroy: JSCallReducerTest_MathImulWithUnsigned32_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_MathImulWithUnsigned32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_MathImulWithUnsigned32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_MathImulWithUnsigned32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_MathImulWithUnsigned32_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Math.imul
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"imul".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::MathFunction(this as *mut JSCallReducerTest, t_1.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned32(), 0);
        let p1 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned32(), 1);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_f492(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 2),
            jsfunction,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            p0,
            p1,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        329,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<basic_string<i8>>);
                rt::temp!(t_8, basic_string<i8>);
                MakePredicateFormatterFromMatcher_string(t_6.p(), {
                    JSCallReducerTest::op_name_for(t_7.p(), this as *mut JSCallReducerTest, c"imul".as_ptr());
                    t_7.live()
                });
                PredicateFormatterFromMatcher::<basic_string<i8>>::internal_call_string_i8_ptr_string_ref_const_1693_75e63(&raw mut gtest_ar, t_6.live(), c"std::string(IrOpcode::Mnemonic(r.replacement()->opcode()))".as_ptr(), {
                    <basic_string<i8>>::ctor_0(t_8.p(), IrOpcode::Mnemonic(Node::opcode(r.replacement())), rt::zeroed!(allocator<i8>));
                    t_8.live()
                });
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        331,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static JSCallReducerTest_MathImulWithUnsigned32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_MathImulWithUnsigned32_Test_test_info_() {
    *JSCallReducerTest_MathImulWithUnsigned32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e69f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MathImulWithUnsigned32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    314,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                314,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                314,
            ),
            unique_ptr_e69f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_MathImulWithUnsigned32_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_MathImulWithUnsigned32_Test>::internal_new_79fa8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_MathImulWithUnsigned32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

// -----------------------------------------------------------------------------
// Math.min

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathMinWithNoArguments_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathMinWithNoArguments_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_MathMinWithNoArguments_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_MathMinWithNoArguments_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_MathMinWithNoArguments_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_MathMinWithNoArguments_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_MathMinWithNoArguments_Test),
    pub Setup: unsafe fn(*mut JSCallReducerTest_MathMinWithNoArguments_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_MathMinWithNoArguments_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_MathMinWithNoArguments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_MathMinWithNoArguments_Test_vtable {
        destroy: JSCallReducerTest_MathMinWithNoArguments_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_MathMinWithNoArguments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_MathMinWithNoArguments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_MathMinWithNoArguments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_MathMinWithNoArguments_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Math.min
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"min".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::MathFunction(this as *mut JSCallReducerTest, t_1.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_c434(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 0),
            jsfunction,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        349,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, Matcher<f64>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                    IsNumberConstant(t_7.p(), {
                        <Matcher<f64>>::ctor_f64(t_8.p(), f64::INFINITY);
                        t_8.live()
                    });
                    t_7.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        350,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static JSCallReducerTest_MathMinWithNoArguments_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_MathMinWithNoArguments_Test_test_info_() {
    *JSCallReducerTest_MathMinWithNoArguments_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fe68);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MathMinWithNoArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    337,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                337,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                337,
            ),
            unique_ptr_fe68::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_MathMinWithNoArguments_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_MathMinWithNoArguments_Test>::internal_new_3c294(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_MathMinWithNoArguments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathMinWithNumber_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathMinWithNumber_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_MathMinWithNumber_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_MathMinWithNumber_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_MathMinWithNumber_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_MathMinWithNumber_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_MathMinWithNumber_Test),
    pub Setup: unsafe fn(*mut JSCallReducerTest_MathMinWithNumber_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_MathMinWithNumber_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_MathMinWithNumber_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_MathMinWithNumber_Test_vtable {
        destroy: JSCallReducerTest_MathMinWithNumber_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_MathMinWithNumber_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_MathMinWithNumber_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_MathMinWithNumber_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_MathMinWithNumber_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"min".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::MathFunction(this as *mut JSCallReducerTest, t_1.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_25e6(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 1),
            jsfunction,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        366,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                    IsSpeculativeToNumber(t_7.p(), {
                        <Matcher<*mut Node>>::ctor_Node_ptr(t_8.p(), p0);
                        t_8.live()
                    });
                    t_7.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        367,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static JSCallReducerTest_MathMinWithNumber_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_MathMinWithNumber_Test_test_info_() {
    *JSCallReducerTest_MathMinWithNumber_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_d061);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"MathMinWithNumber".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        353,
                    );
                    t_2.live()
                },
                GetTypeId_JSCallReducerTest(),
                SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                    353,
                ),
                SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                    353,
                ),
                unique_ptr_d061::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_MathMinWithNumber_Test>>(
                        TestFactoryImpl::<JSCallReducerTest_MathMinWithNumber_Test>::internal_new_ea861(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JSCallReducerTest_MathMinWithNumber_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathMinWithTwoArguments_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathMinWithTwoArguments_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_MathMinWithTwoArguments_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_MathMinWithTwoArguments_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_MathMinWithTwoArguments_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_MathMinWithTwoArguments_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_MathMinWithTwoArguments_Test),
    pub Setup:
        unsafe fn(*mut JSCallReducerTest_MathMinWithTwoArguments_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_MathMinWithTwoArguments_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_MathMinWithTwoArguments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_MathMinWithTwoArguments_Test_vtable {
        destroy: JSCallReducerTest_MathMinWithTwoArguments_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_MathMinWithTwoArguments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_MathMinWithTwoArguments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_MathMinWithTwoArguments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_MathMinWithTwoArguments_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"min".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::MathFunction(this as *mut JSCallReducerTest, t_1.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let p1 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_f492(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 2),
            jsfunction,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            p0,
            p1,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        384,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_11, Matcher<*mut Node>);
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                    IsNumberMin(
                        t_7.p(),
                        {
                            IsSpeculativeToNumber(t_8.p(), {
                                <Matcher<*mut Node>>::ctor_Node_ptr(t_9.p(), p0);
                                t_9.live()
                            });
                            t_8.live()
                        },
                        {
                            IsSpeculativeToNumber(t_10.p(), {
                                <Matcher<*mut Node>>::ctor_Node_ptr(t_11.p(), p1);
                                t_11.live()
                            });
                            t_10.live()
                        },
                    );
                    t_7.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        386,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static JSCallReducerTest_MathMinWithTwoArguments_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_MathMinWithTwoArguments_Test_test_info_() {
    *JSCallReducerTest_MathMinWithTwoArguments_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_09b4_283bee58df1209b4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MathMinWithTwoArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    370,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                370,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                370,
            ),
            __Cr_unique_ptr_09b4_283bee58df1209b4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_MathMinWithTwoArguments_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_MathMinWithTwoArguments_Test>::internal_new_bf087(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_MathMinWithTwoArguments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

// -----------------------------------------------------------------------------
// Math.max

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathMaxWithNoArguments_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathMaxWithNoArguments_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_MathMaxWithNoArguments_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_MathMaxWithNoArguments_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_MathMaxWithNoArguments_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_MathMaxWithNoArguments_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_MathMaxWithNoArguments_Test),
    pub Setup: unsafe fn(*mut JSCallReducerTest_MathMaxWithNoArguments_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_MathMaxWithNoArguments_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_MathMaxWithNoArguments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_MathMaxWithNoArguments_Test_vtable {
        destroy: JSCallReducerTest_MathMaxWithNoArguments_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_MathMaxWithNoArguments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_MathMaxWithNoArguments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_MathMaxWithNoArguments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_MathMaxWithNoArguments_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Math.max
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"max".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::MathFunction(this as *mut JSCallReducerTest, t_1.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_c434(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 0),
            jsfunction,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        405,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, Matcher<f64>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                    IsNumberConstant(t_7.p(), {
                        <Matcher<f64>>::ctor_f64(t_8.p(), -f64::INFINITY);
                        t_8.live()
                    });
                    t_7.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        406,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static JSCallReducerTest_MathMaxWithNoArguments_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_MathMaxWithNoArguments_Test_test_info_() {
    *JSCallReducerTest_MathMaxWithNoArguments_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5220);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MathMaxWithNoArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    392,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                392,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                392,
            ),
            unique_ptr_5220::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_MathMaxWithNoArguments_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_MathMaxWithNoArguments_Test>::internal_new_3a654(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_MathMaxWithNoArguments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathMaxWithNumber_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathMaxWithNumber_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_MathMaxWithNumber_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_MathMaxWithNumber_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_MathMaxWithNumber_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_MathMaxWithNumber_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_MathMaxWithNumber_Test),
    pub Setup: unsafe fn(*mut JSCallReducerTest_MathMaxWithNumber_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_MathMaxWithNumber_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_MathMaxWithNumber_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_MathMaxWithNumber_Test_vtable {
        destroy: JSCallReducerTest_MathMaxWithNumber_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_MathMaxWithNumber_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_MathMaxWithNumber_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_MathMaxWithNumber_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_MathMaxWithNumber_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"max".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::MathFunction(this as *mut JSCallReducerTest, t_1.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_25e6(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 1),
            jsfunction,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        422,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                    IsSpeculativeToNumber(t_7.p(), {
                        <Matcher<*mut Node>>::ctor_Node_ptr(t_8.p(), p0);
                        t_8.live()
                    });
                    t_7.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        423,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static JSCallReducerTest_MathMaxWithNumber_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_MathMaxWithNumber_Test_test_info_() {
    *JSCallReducerTest_MathMaxWithNumber_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_3c89);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"MathMaxWithNumber".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        409,
                    );
                    t_2.live()
                },
                GetTypeId_JSCallReducerTest(),
                SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                    409,
                ),
                SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                    409,
                ),
                unique_ptr_3c89::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_MathMaxWithNumber_Test>>(
                        TestFactoryImpl::<JSCallReducerTest_MathMaxWithNumber_Test>::internal_new_994c6(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JSCallReducerTest_MathMaxWithNumber_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathMaxWithTwoArguments_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_MathMaxWithTwoArguments_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_MathMaxWithTwoArguments_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_MathMaxWithTwoArguments_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_MathMaxWithTwoArguments_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_MathMaxWithTwoArguments_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_MathMaxWithTwoArguments_Test),
    pub Setup:
        unsafe fn(*mut JSCallReducerTest_MathMaxWithTwoArguments_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_MathMaxWithTwoArguments_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_MathMaxWithTwoArguments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_MathMaxWithTwoArguments_Test_vtable {
        destroy: JSCallReducerTest_MathMaxWithTwoArguments_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_MathMaxWithTwoArguments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_MathMaxWithTwoArguments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_MathMaxWithTwoArguments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_MathMaxWithTwoArguments_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"max".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::MathFunction(this as *mut JSCallReducerTest, t_1.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let p1 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_f492(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 2),
            jsfunction,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            p0,
            p1,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        441,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_11, Matcher<*mut Node>);
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                    IsNumberMax(
                        t_7.p(),
                        {
                            IsSpeculativeToNumber(t_8.p(), {
                                <Matcher<*mut Node>>::ctor_Node_ptr(t_9.p(), p0);
                                t_9.live()
                            });
                            t_8.live()
                        },
                        {
                            IsSpeculativeToNumber(t_10.p(), {
                                <Matcher<*mut Node>>::ctor_Node_ptr(t_11.p(), p1);
                                t_11.live()
                            });
                            t_10.live()
                        },
                    );
                    t_7.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        443,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static JSCallReducerTest_MathMaxWithTwoArguments_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_MathMaxWithTwoArguments_Test_test_info_() {
    *JSCallReducerTest_MathMaxWithTwoArguments_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b961);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MathMaxWithTwoArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    426,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                426,
            ),
            unique_ptr_b961::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_MathMaxWithTwoArguments_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_MathMaxWithTwoArguments_Test>::internal_new_73e3b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_MathMaxWithTwoArguments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

// -----------------------------------------------------------------------------
// String.fromCharCode

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test),
    pub Setup: unsafe fn(
        *mut JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test_vtable {
        destroy: JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // String.fromCharCode
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let function = JSCallReducerTest::StringFunction(this as *mut JSCallReducerTest, c"fromCharCode".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_25e6(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 1),
            function,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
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
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        463,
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
                    IsStringFromSingleCharCode(t_6.p(), {
                        IsSpeculativeToNumber(t_7.p(), {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_8.p(), p0);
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        465,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test_test_info_() {
    *JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9a3d_19a3d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StringFromSingleCharCodeWithNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    449,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                449,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                449,
            ),
            __Cr_unique_ptr_9a3d_19a3d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test>,
                >(TestFactoryImpl::<
                    JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test,
                >::internal_new_9c450());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_StringFromSingleCharCodeWithNumber_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test),
    pub Setup: unsafe fn(
        *mut JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test_vtable {
        destroy: JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let function = JSCallReducerTest::StringFunction(this as *mut JSCallReducerTest, c"fromCharCode".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::PlainPrimitive(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_25e6(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 1),
            function,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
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
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        482,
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
                    IsStringFromSingleCharCode(t_6.p(), {
                        IsSpeculativeToNumber(t_7.p(), {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_8.p(), p0);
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        484,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test_test_info_() {
    *JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0739);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StringFromSingleCharCodeWithPlainPrimitive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    468,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                468,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                468,
            ),
            unique_ptr_0739::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test>,
                >(TestFactoryImpl::<
                    JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test,
                >::internal_new_255da());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_StringFromSingleCharCodeWithPlainPrimitive_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

// -----------------------------------------------------------------------------
// Number.isFinite

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_NumberIsFinite_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_NumberIsFinite_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_NumberIsFinite_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_NumberIsFinite_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_NumberIsFinite_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_NumberIsFinite_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_NumberIsFinite_Test),
    pub Setup: unsafe fn(*mut JSCallReducerTest_NumberIsFinite_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_NumberIsFinite_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_NumberIsFinite_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_NumberIsFinite_Test_vtable {
        destroy: JSCallReducerTest_NumberIsFinite_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_NumberIsFinite_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_NumberIsFinite_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_NumberIsFinite_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_NumberIsFinite_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Number.isFinite
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let function = JSCallReducerTest::NumberFunction(this as *mut JSCallReducerTest, c"isFinite".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_25e6(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 1),
            function,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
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
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        504,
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
                    IsObjectIsFiniteNumber(t_6.p(), {
                        <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), p0);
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        505,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static JSCallReducerTest_NumberIsFinite_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_NumberIsFinite_Test_test_info_() {
    *JSCallReducerTest_NumberIsFinite_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_82a0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NumberIsFinite".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                490,
            ),
            unique_ptr_82a0::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_NumberIsFinite_Test>>(TestFactoryImpl::<
                        JSCallReducerTest_NumberIsFinite_Test,
                    >::internal_new_02303(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_NumberIsFinite_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

// -----------------------------------------------------------------------------
// Number.isInteger

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_NumberIsIntegerWithNumber_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_NumberIsIntegerWithNumber_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_NumberIsIntegerWithNumber_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_NumberIsIntegerWithNumber_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_NumberIsIntegerWithNumber_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_NumberIsIntegerWithNumber_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_NumberIsIntegerWithNumber_Test),
    pub Setup:
        unsafe fn(*mut JSCallReducerTest_NumberIsIntegerWithNumber_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_NumberIsIntegerWithNumber_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_NumberIsIntegerWithNumber_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_NumberIsIntegerWithNumber_Test_vtable {
        destroy: JSCallReducerTest_NumberIsIntegerWithNumber_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_NumberIsIntegerWithNumber_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_NumberIsIntegerWithNumber_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_NumberIsIntegerWithNumber_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_NumberIsIntegerWithNumber_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Number.isInteger
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let function = JSCallReducerTest::NumberFunction(this as *mut JSCallReducerTest, c"isInteger".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_25e6(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 1),
            function,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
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
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        525,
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
                    IsObjectIsInteger(t_6.p(), {
                        <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), p0);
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        526,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static JSCallReducerTest_NumberIsIntegerWithNumber_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_NumberIsIntegerWithNumber_Test_test_info_() {
    *JSCallReducerTest_NumberIsIntegerWithNumber_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6dd0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NumberIsIntegerWithNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    511,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                511,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                511,
            ),
            unique_ptr_6dd0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_NumberIsIntegerWithNumber_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_NumberIsIntegerWithNumber_Test>::internal_new_c9c32(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_NumberIsIntegerWithNumber_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

// -----------------------------------------------------------------------------
// Number.isNaN

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_NumberIsNaNWithNumber_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_NumberIsNaNWithNumber_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_NumberIsNaNWithNumber_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_NumberIsNaNWithNumber_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_NumberIsNaNWithNumber_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_NumberIsNaNWithNumber_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_NumberIsNaNWithNumber_Test),
    pub Setup: unsafe fn(*mut JSCallReducerTest_NumberIsNaNWithNumber_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_NumberIsNaNWithNumber_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_NumberIsNaNWithNumber_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_NumberIsNaNWithNumber_Test_vtable {
        destroy: JSCallReducerTest_NumberIsNaNWithNumber_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_NumberIsNaNWithNumber_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_NumberIsNaNWithNumber_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_NumberIsNaNWithNumber_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_NumberIsNaNWithNumber_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Number.isNaN
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let function = JSCallReducerTest::NumberFunction(this as *mut JSCallReducerTest, c"isNaN".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_25e6(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 1),
            function,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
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
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        546,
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
                    IsObjectIsNaN(t_6.p(), {
                        <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), p0);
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        547,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static JSCallReducerTest_NumberIsNaNWithNumber_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_NumberIsNaNWithNumber_Test_test_info_() {
    *JSCallReducerTest_NumberIsNaNWithNumber_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1f63);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NumberIsNaNWithNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    532,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                532,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                532,
            ),
            unique_ptr_1f63::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_NumberIsNaNWithNumber_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_NumberIsNaNWithNumber_Test>::internal_new_a0cde(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_NumberIsNaNWithNumber_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

// -----------------------------------------------------------------------------
// Number.isSafeInteger

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test),
    pub Setup: unsafe fn(
        *mut JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test_vtable {
        destroy: JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Number.isSafeInteger
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let function = JSCallReducerTest::NumberFunction(this as *mut JSCallReducerTest, c"isSafeInteger".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_25e6(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 1),
            function,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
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
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        567,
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
                    IsObjectIsSafeInteger(t_6.p(), {
                        <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), p0);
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        568,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test_test_info_() {
    *JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ecf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NumberIsSafeIntegerWithIntegral32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    553,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                553,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                553,
            ),
            unique_ptr_7ecf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test>::internal_new_de213(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_NumberIsSafeIntegerWithIntegral32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

// -----------------------------------------------------------------------------
// isFinite

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_GlobalIsFiniteWithNumber_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_GlobalIsFiniteWithNumber_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_GlobalIsFiniteWithNumber_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_GlobalIsFiniteWithNumber_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_GlobalIsFiniteWithNumber_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_GlobalIsFiniteWithNumber_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_GlobalIsFiniteWithNumber_Test),
    pub Setup:
        unsafe fn(*mut JSCallReducerTest_GlobalIsFiniteWithNumber_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_GlobalIsFiniteWithNumber_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_GlobalIsFiniteWithNumber_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_GlobalIsFiniteWithNumber_Test_vtable {
        destroy: JSCallReducerTest_GlobalIsFiniteWithNumber_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_GlobalIsFiniteWithNumber_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_GlobalIsFiniteWithNumber_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_GlobalIsFiniteWithNumber_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_GlobalIsFiniteWithNumber_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // isFinite
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let function = JSCallReducerTest::GlobalFunction(this as *mut JSCallReducerTest, c"isFinite".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_25e6(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 1),
            function,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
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
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        588,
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
                    IsNumberIsFinite(t_6.p(), {
                        IsSpeculativeToNumber(t_7.p(), {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_8.p(), p0);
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        589,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static JSCallReducerTest_GlobalIsFiniteWithNumber_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_GlobalIsFiniteWithNumber_Test_test_info_() {
    *JSCallReducerTest_GlobalIsFiniteWithNumber_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5b55);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GlobalIsFiniteWithNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    574,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                574,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                574,
            ),
            unique_ptr_5b55::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_GlobalIsFiniteWithNumber_Test>>(
                    TestFactoryImpl::<JSCallReducerTest_GlobalIsFiniteWithNumber_Test>::internal_new_0fd2b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_GlobalIsFiniteWithNumber_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

// -----------------------------------------------------------------------------
// isNaN

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_GlobalIsNaN_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_GlobalIsNaN_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_GlobalIsNaN_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_GlobalIsNaN_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_GlobalIsNaN_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_GlobalIsNaN_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_GlobalIsNaN_Test),
    pub Setup: unsafe fn(*mut JSCallReducerTest_GlobalIsNaN_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_GlobalIsNaN_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_GlobalIsNaN_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_GlobalIsNaN_Test_vtable {
        destroy: JSCallReducerTest_GlobalIsNaN_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_GlobalIsNaN_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_GlobalIsNaN_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_GlobalIsNaN_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_GlobalIsNaN_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // isNaN
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let function = JSCallReducerTest::GlobalFunction(this as *mut JSCallReducerTest, c"isNaN".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_25e6(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 1),
            function,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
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
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        609,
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
                    IsNumberIsNaN(t_6.p(), {
                        IsSpeculativeToNumber(t_7.p(), {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_8.p(), p0);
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        610,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static JSCallReducerTest_GlobalIsNaN_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_GlobalIsNaN_Test_test_info_() {
    *JSCallReducerTest_GlobalIsNaN_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8e24);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GlobalIsNaN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    595,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                595,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                595,
            ),
            unique_ptr_8e24::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_GlobalIsNaN_Test>>(TestFactoryImpl::<
                    JSCallReducerTest_GlobalIsNaN_Test,
                >::internal_new_3d91d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_GlobalIsNaN_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

// -----------------------------------------------------------------------------
// Number.parseInt

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_NumberParseInt_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_NumberParseInt_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_NumberParseInt_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_NumberParseInt_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_NumberParseInt_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_NumberParseInt_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_NumberParseInt_Test),
    pub Setup: unsafe fn(*mut JSCallReducerTest_NumberParseInt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_NumberParseInt_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_NumberParseInt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_NumberParseInt_Test_vtable {
        destroy: JSCallReducerTest_NumberParseInt_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_NumberParseInt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_NumberParseInt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_NumberParseInt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_NumberParseInt_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Number.parseInt
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let function = JSCallReducerTest::NumberFunction(this as *mut JSCallReducerTest, c"parseInt".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let p0 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let p1 = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let call = TFGraph::NewNode_Node_ptr_f492(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::Call(this as *mut JSCallReducerTest, 2),
            function,
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            p0,
            p1,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, call);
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
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        631,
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
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsJSParseInt(
                        t_6.p(),
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), p0);
                            t_7.live()
                        },
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_8.p(), p1);
                            t_8.live()
                        },
                    );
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        632,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static JSCallReducerTest_NumberParseInt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_NumberParseInt_Test_test_info_() {
    *JSCallReducerTest_NumberParseInt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7a8c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NumberParseInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    616,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                616,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                616,
            ),
            unique_ptr_7a8c::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<JSCallReducerTest_NumberParseInt_Test>>(TestFactoryImpl::<
                        JSCallReducerTest_NumberParseInt_Test,
                    >::internal_new_e3778(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_NumberParseInt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}

// -----------------------------------------------------------------------------
// JSConstructForwardAllArgs

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test {
    pub base: JSCallReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test),
    pub delete: unsafe fn(*mut JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test),
    pub SetUp: unsafe fn(*mut JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test),
    pub TearDown: unsafe fn(*mut JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test),
    pub TestBody: unsafe fn(*mut JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test),
    pub Setup: unsafe fn(
        *mut JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test_vtable {
        destroy: JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test::dtor,
        delete: |p0| unsafe {
            JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCallReducerTest::ctor(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSConstructForwardAllArgs
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let target = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let new_target = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        // A frame state whose parameters input has been replaced by a DeadValue
        // node, nested inside an outer frame state so that the reducer takes the
        // inlined path.
        let dead_value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::DeadValue(
                GraphTest::common(this as *mut GraphTest),
                machine_representation::kTagged,
                1,
            ),
            TFGraph::NewNode(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
            ),
        );
        let outer_frame_state = JSCallReducerTest::DummyFrameState(this as *mut JSCallReducerTest);
        let function_info = CommonOperatorBuilder::CreateFrameStateFunctionInfo(
            GraphTest::common(this as *mut GraphTest),
            frame_state_type::kUnoptimizedFunction,
            0,
            0,
            0,
            Handle::<SharedFunctionInfo>::new(),
            Handle::<BytecodeArray>::new(),
        );
        let frame_state = TFGraph::NewNode_Node_ptr_8d33(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::FrameState(
                GraphTest::common(this as *mut GraphTest),
                BytecodeOffset::None_(),
                OutputFrameStateCombine::Ignore(),
                function_info,
            ),
            dead_value,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            outer_frame_state,
        );
        let construct = TFGraph::NewNode_Node_ptr_c434(
            GraphTest::graph(this as *mut GraphTest),
            JSOperatorBuilder::ConstructForwardAllArgs(
                JSCallReducerTest::javascript(this as *mut JSCallReducerTest),
                &CallFrequency::new(),
                &FeedbackSource::new(),
            ),
            target,
            new_target,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::Reduce(this as *mut JSCallReducerTest, construct);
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
                            __data_: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        667,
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
}

pub static JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test_test_info_() {
    *JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_91d1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstructForwardAllArgsWithDeadParameters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    638,
                );
                t_2.live()
            },
            GetTypeId_JSCallReducerTest(),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                638,
            ),
            SuiteApiResolver::<JSCallReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                638,
            ),
            unique_ptr_91d1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test>,
                >(TestFactoryImpl::<
                    JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test,
                >::internal_new_9a296());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTest_ConstructForwardAllArgsWithDeadParameters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerTest::dtor(this as *mut JSCallReducerTest); }
}
