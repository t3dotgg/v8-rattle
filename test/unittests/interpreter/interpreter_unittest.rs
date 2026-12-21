// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/interpreter-unittest.cc

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::imports::strcmp;
use crate::include::v8_primitive;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::{NewStringType, Utf8Value};
use crate::include::v8_script::Script;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_value::Value;
use crate::lib::compare::{CmpUnspecifiedParam, ge, gt_strong_ordering_2, le_2, lt_strong_ordering_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, UniquePtrInterpreterTestInterpreterArrayLiteralsTest,
    UniquePtrInterpreterTestInterpreterAssignmentInExpressionsTest, UniquePtrInterpreterTestInterpreterBasicLoopsTest,
    UniquePtrInterpreterTestInterpreterBigIntComparisonsTest,
    UniquePtrInterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest,
    UniquePtrInterpreterTestInterpreterBinaryOpTypeFeedbackTest,
    UniquePtrInterpreterTestInterpreterBinaryOpsBigIntTest, UniquePtrInterpreterTestInterpreterBinaryOpsHeapNumberTest,
    UniquePtrInterpreterTestInterpreterBinaryOpsSmiTest, UniquePtrInterpreterTestInterpreterBitwiseTypeFeedbackTest,
    UniquePtrInterpreterTestInterpreterCallGlobalTest, UniquePtrInterpreterTestInterpreterCallLookupSlotTest,
    UniquePtrInterpreterTestInterpreterCallRuntimeTest, UniquePtrInterpreterTestInterpreterCallTest,
    UniquePtrInterpreterTestInterpreterCallWideRegistersTest,
    UniquePtrInterpreterTestInterpreterClassAndSuperClassTest, UniquePtrInterpreterTestInterpreterClassLiteralsTest,
    UniquePtrInterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest,
    UniquePtrInterpreterTestInterpreterCollectSourcePositionsStackOverflowTest,
    UniquePtrInterpreterTestInterpreterCollectSourcePositionsTest,
    UniquePtrInterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest,
    UniquePtrInterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest,
    UniquePtrInterpreterTestInterpreterCommaTest, UniquePtrInterpreterTestInterpreterCompareTypeOfTest,
    UniquePtrInterpreterTestInterpreterCompoundExpressionsTest,
    UniquePtrInterpreterTestInterpreterConditionalJumps2Test, UniquePtrInterpreterTestInterpreterConditionalJumpsTest,
    UniquePtrInterpreterTestInterpreterConditionalTest,
    UniquePtrInterpreterTestInterpreterConstDeclarationLookupSlotsTest,
    UniquePtrInterpreterTestInterpreterConstDeclarationTest,
    UniquePtrInterpreterTestInterpreterConstInLookupContextChainTest, UniquePtrInterpreterTestInterpreterConstructTest,
    UniquePtrInterpreterTestInterpreterConstructWithArgumentTest,
    UniquePtrInterpreterTestInterpreterConstructWithArgumentsTest,
    UniquePtrInterpreterTestInterpreterContextParametersTest, UniquePtrInterpreterTestInterpreterContextVariablesTest,
    UniquePtrInterpreterTestInterpreterCountOperatorsTest, UniquePtrInterpreterTestInterpreterCreateArgumentsTest,
    UniquePtrInterpreterTestInterpreterDeleteLookupSlotTest,
    UniquePtrInterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest,
    UniquePtrInterpreterTestInterpreterDeleteTest, UniquePtrInterpreterTestInterpreterEvalFunctionDeclTest,
    UniquePtrInterpreterTestInterpreterEvalGlobalTest, UniquePtrInterpreterTestInterpreterEvalParamsTest,
    UniquePtrInterpreterTestInterpreterEvalTest, UniquePtrInterpreterTestInterpreterEvalVariableDeclTest,
    UniquePtrInterpreterTestInterpreterForInTest, UniquePtrInterpreterTestInterpreterForOfTest,
    UniquePtrInterpreterTestInterpreterFunctionLiteralTest, UniquePtrInterpreterTestInterpreterGeneratorsTest,
    UniquePtrInterpreterTestInterpreterGetBytecodeHandlerTest,
    UniquePtrInterpreterTestInterpreterGlobalCompoundExpressionsTest,
    UniquePtrInterpreterTestInterpreterGlobalCountOperatorsTest, UniquePtrInterpreterTestInterpreterGlobalDeleteTest,
    UniquePtrInterpreterTestInterpreterHeapNumberComparisonsTest,
    UniquePtrInterpreterTestInterpreterIllegalConstDeclarationTest, UniquePtrInterpreterTestInterpreterInstanceOfTest,
    UniquePtrInterpreterTestInterpreterJumpConstantWith16BitOperandTest,
    UniquePtrInterpreterTestInterpreterJumpWith32BitOperandTest, UniquePtrInterpreterTestInterpreterJumpsTest,
    UniquePtrInterpreterTestInterpreterLoadFalseTest, UniquePtrInterpreterTestInterpreterLoadGlobalTest,
    UniquePtrInterpreterTestInterpreterLoadKeyedPropertyTest, UniquePtrInterpreterTestInterpreterLoadLiteralTest,
    UniquePtrInterpreterTestInterpreterLoadNamedPropertyTest, UniquePtrInterpreterTestInterpreterLoadNullTest,
    UniquePtrInterpreterTestInterpreterLoadStoreRegistersTest, UniquePtrInterpreterTestInterpreterLoadTheHoleTest,
    UniquePtrInterpreterTestInterpreterLoadTrueTest, UniquePtrInterpreterTestInterpreterLoadUnallocatedTest,
    UniquePtrInterpreterTestInterpreterLoadUndefinedTest, UniquePtrInterpreterTestInterpreterLogicalAndTest,
    UniquePtrInterpreterTestInterpreterLogicalOrTest, UniquePtrInterpreterTestInterpreterLookupContextSlotTest,
    UniquePtrInterpreterTestInterpreterLookupGlobalSlotTest,
    UniquePtrInterpreterTestInterpreterLookupNameOfBytecodeHandlerTest,
    UniquePtrInterpreterTestInterpreterLookupSlotTest, UniquePtrInterpreterTestInterpreterLookupSlotWideTest,
    UniquePtrInterpreterTestInterpreterMixedComparisonsTest, UniquePtrInterpreterTestInterpreterNewTargetTest,
    UniquePtrInterpreterTestInterpreterObjectLiteralsTest,
    UniquePtrInterpreterTestInterpreterOuterContextVariablesTest, UniquePtrInterpreterTestInterpreterParameter0Test,
    UniquePtrInterpreterTestInterpreterParameter1AssignTest, UniquePtrInterpreterTestInterpreterParameter8Test,
    UniquePtrInterpreterTestInterpreterReceiverParameterTest, UniquePtrInterpreterTestInterpreterRegExpLiteralsTest,
    UniquePtrInterpreterTestInterpreterReturnTest, UniquePtrInterpreterTestInterpreterSetKeyedPropertyTest,
    UniquePtrInterpreterTestInterpreterSetNamedPropertyTest, UniquePtrInterpreterTestInterpreterShiftOpsSmiTest,
    UniquePtrInterpreterTestInterpreterSloppyThisTest, UniquePtrInterpreterTestInterpreterSmiComparisonsTest,
    UniquePtrInterpreterTestInterpreterStoreGlobalTest, UniquePtrInterpreterTestInterpreterStoreUnallocatedTest,
    UniquePtrInterpreterTestInterpreterStrictNotEqualTest, UniquePtrInterpreterTestInterpreterStringAddTest,
    UniquePtrInterpreterTestInterpreterStringComparisonsTest, UniquePtrInterpreterTestInterpreterSwitchTest,
    UniquePtrInterpreterTestInterpreterTestInTest, UniquePtrInterpreterTestInterpreterThisFunctionTest,
    UniquePtrInterpreterTestInterpreterThrowTest, UniquePtrInterpreterTestInterpreterToNameTest,
    UniquePtrInterpreterTestInterpreterTryCatchTest, UniquePtrInterpreterTestInterpreterTryFinallyTest,
    UniquePtrInterpreterTestInterpreterTypeofTest, UniquePtrInterpreterTestInterpreterUnaryNotNonBooleanTest,
    UniquePtrInterpreterTestInterpreterUnaryNotTest, UniquePtrInterpreterTestInterpreterUnaryOpFeedbackTest,
    UniquePtrInterpreterTestInterpreterWideParametersPickOneTest,
    UniquePtrInterpreterTestInterpreterWideParametersSummationTest,
    UniquePtrInterpreterTestInterpreterWideRegisterArithmeticTest,
    UniquePtrInterpreterTestInterpreterWithNativeStackTest, UniquePtrInterpreterTestInterpreterWithStatementTest,
    UniquePtrInterpreterTestJumpWithConstantsAndWideConstantsTest,
    UniquePtrInterpreterTestTemporaryRegisterAllocationTest, UniquePtrInterpreterTestUnoptimizedFrameSlotAlignmentTest,
    allocator, make_unique,
};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{
    add_str, add_str_copy, add_string, add_string_copy, add_string_string, add_string_string_copy, cmp, eq, string,
};
use crate::lib::string_view::string_view;
use crate::lib::tuple::{get_mut_0, get_mut_1, get_mut_2_2, make_tuple_i8_smi, tuple};
use crate::lib::utility::{make_pair, make_pair_2, make_pair_i8, pair};
use crate::src::api::api::Utils;
use crate::src::ast::ast_value_factory::{AstBigInt, AstRawString, AstValueFactory};
use crate::src::base::logging::{
    check, check_eq, check_gt, check_lt, check_ne, check_not_null, cmp_eq_impl_i32_lhs, unreachable, v8_fatal,
};
use crate::src::base::macros::arraysize;
use crate::src::base::memory::memory;
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler};
use crate::src::codegen::source_position_table::RecordingMode;
use crate::src::common::globals::{
    AllocationType, BinaryOperationFeedbackType, CompareOperationFeedbackType, FEEDBACK_IS_EMBEDDED, LanguageMode,
    MAX_INT, MAX_INT8, MIN_INT, NewJSObjectType, SYSTEM_POINTER_SIZE,
};
use crate::src::copies::base::logging::cmp_eq_impl_u16;
use crate::src::copies::base::macros::round_up_value_i32;
use crate::src::copies::base::overflowing_math::{divide_f64, shl_with_wraparound_i32};
use crate::src::execution::isolate;
use crate::src::execution::execution::Execution;
use crate::src::execution::frame_constants::{ApiCallbackExitFrameConstants, UnoptimizedFrameConstants};
use crate::src::execution::frames::{JavaScriptStackFrameIterator, StackFrame, StackFrameType};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::interpreter::bytecode_array_builder::{BytecodeArrayBuilder, ToBooleanMode};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLoopHeader};
use crate::src::interpreter::bytecode_operands::operand_scale;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::numbers::conversions::{ConversionFlag, double_to_int32, double_to_uint32, string_to_double};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::{FeedbackMetadata, FeedbackVector, FeedbackVectorSpec};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_bigint, is_code_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined, is_boolean};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::union::{JSAny, Number};
use crate::src::parsing::token::{Token, TokenValue};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::utils::utils::{FeedbackSlot, get_current_stack_position, modulo};
use crate::test_::shared::copies::src::base::logging::{cmp_eq_impl_smi_smi, cmp_eq_impl_string_2};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_binary_operation_feedback_type;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_interpreter_test;
use crate::test_::unittests::interpreter::interpreter_tester::{
    FUNCTION_NAME, InterpreterCallableUndefinedReceiver, InterpreterCallableUndefinedReceiverObject,
    InterpreterCallableUndefinedReceiverObjectHandle, InterpreterCallableUndefinedReceiverObjectHandleObject,
    InterpreterCallableUndefinedReceiverObjectHandleObjectHandle,
    InterpreterCallableUndefinedReceiverObjectHandleObjectHandle_2, InterpreterCallableWithReceiver,
    InterpreterCallableWithReceiverObject, InterpreterTester, compile_run,
};
use crate::test_::unittests::test_utils::{
    FakeCodeEventLogger, InternalTestWithIsolate, TestWithIsolate, TestWithIsolateAndZone, WithContextMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTest {
    pub base: WithContextMixin<TestWithIsolateAndZone>,
}

rt::derives!(InterpreterTest, base: WithContextMixin<TestWithIsolateAndZone>);

impl InterpreterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithContextMixin::<TestWithIsolateAndZone>::construct_test_with_isolate_and_zone(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERPRETER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithContextMixin::<TestWithIsolateAndZone>::destroy_test_with_isolate_and_zone(self);
    }

    #[inline]
    pub unsafe fn run_bytecode(
        &self,
        bytecode_array: Handle_2<BytecodeArray>,
        feedback_metadata: MaybeHandle<FeedbackMetadata>,
    ) -> DirectHandle<Object, Handle<Object>> {
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(self),
                bytecode_array,
                feedback_metadata,
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
        DirectHandle::from_handle(callable.call().to_handle_checked_2())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTest),
    pub delete: unsafe fn(*mut InterpreterTest),
    pub set_up: unsafe fn(*mut InterpreterTest),
    pub tear_down: unsafe fn(*mut InterpreterTest),
    pub test_body: unsafe fn(*mut InterpreterTest),
    pub setup: unsafe fn(*mut InterpreterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_VTABLE: rt::Const<(rt::VTable<InterpreterTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestVtable {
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

pub unsafe fn get_index(slot: FeedbackSlot) -> i32 { FeedbackVector::get_index(slot) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterReturnTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterReturnTest, base: InterpreterTest);

impl InterpreterTestInterpreterReturnTest {
    pub unsafe fn test_body(&self) {
        let undefined_value =
            Handle::<Object>::from_handle(TestWithIsolate::i_isolate(self).factory().undefined_value());
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                0,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        builder.return_();
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        let return_val = self.run_bytecode(bytecode_array, MaybeHandle::new());
        check!(return_val.is_identical_to(undefined_value), c"return_val.is_identical_to(undefined_value)");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterReturn".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 49)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 49), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 49), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterReturnTest>(TestFactoryImpl::<InterpreterTestInterpreterReturnTest>::new_interpreter_test_interpreter_return_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterReturnTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_RETURN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterReturnTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterReturnTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterReturnTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterReturnTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterReturnTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterReturnTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_RETURN_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterReturnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterReturnTestVtable {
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
pub struct InterpreterTestInterpreterLoadUndefinedTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLoadUndefinedTest, base: InterpreterTest);

impl InterpreterTestInterpreterLoadUndefinedTest {
    pub unsafe fn test_body(&self) {
        let undefined_value =
            Handle::<Object>::from_handle(TestWithIsolate::i_isolate(self).factory().undefined_value());
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                0,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        builder.load_undefined().return_();
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        let return_val = self.run_bytecode(bytecode_array, MaybeHandle::new());
        check!(return_val.is_identical_to(undefined_value), c"return_val.is_identical_to(undefined_value)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_UNDEFINED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_undefined_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_UNDEFINED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLoadUndefined".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 60)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 60), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 60), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLoadUndefinedTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadUndefinedTest>::new_interpreter_test_interpreter_load_undefined_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLoadUndefinedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_UNDEFINED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadUndefinedTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLoadUndefinedTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLoadUndefinedTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLoadUndefinedTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLoadUndefinedTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLoadUndefinedTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLoadUndefinedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_UNDEFINED_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLoadUndefinedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLoadUndefinedTestVtable {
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
pub struct InterpreterTestInterpreterLoadNullTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLoadNullTest, base: InterpreterTest);

impl InterpreterTestInterpreterLoadNullTest {
    pub unsafe fn test_body(&self) {
        let null_value = Handle::<Object>::from_handle(TestWithIsolate::i_isolate(self).factory().null_value());
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                0,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        builder.load_null().return_();
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        let return_val = self.run_bytecode(bytecode_array, MaybeHandle::new());
        check!(return_val.is_identical_to(null_value), c"return_val.is_identical_to(null_value)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_NULL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_null_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_NULL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLoadNull".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 71)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 71), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 71), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLoadNullTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadNullTest>::new_interpreter_test_interpreter_load_null_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLoadNullTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_NULL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadNullTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLoadNullTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLoadNullTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLoadNullTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLoadNullTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLoadNullTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLoadNullTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_NULL_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLoadNullTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLoadNullTestVtable {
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
pub struct InterpreterTestInterpreterLoadTheHoleTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLoadTheHoleTest, base: InterpreterTest);

impl InterpreterTestInterpreterLoadTheHoleTest {
    pub unsafe fn test_body(&self) {
        let the_hole_value = Handle::<Object>::from_handle(TestWithIsolate::i_isolate(self).factory().the_hole_value());
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                0,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        builder.load_the_hole().return_();
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        let return_val = self.run_bytecode(bytecode_array, MaybeHandle::new());
        check!(return_val.is_identical_to(the_hole_value), c"return_val.is_identical_to(the_hole_value)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_THE_HOLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_the_hole_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_THE_HOLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLoadTheHole".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 82)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 82), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 82), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLoadTheHoleTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadTheHoleTest>::new_interpreter_test_interpreter_load_the_hole_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLoadTheHoleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_THE_HOLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadTheHoleTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLoadTheHoleTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLoadTheHoleTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLoadTheHoleTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLoadTheHoleTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLoadTheHoleTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLoadTheHoleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_THE_HOLE_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLoadTheHoleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLoadTheHoleTestVtable {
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
pub struct InterpreterTestInterpreterLoadTrueTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLoadTrueTest, base: InterpreterTest);

impl InterpreterTestInterpreterLoadTrueTest {
    pub unsafe fn test_body(&self) {
        let true_value = Handle::<Object>::from_handle(TestWithIsolate::i_isolate(self).factory().true_value());
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                0,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        builder.load_true().return_();
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        let return_val = self.run_bytecode(bytecode_array, MaybeHandle::new());
        check!(return_val.is_identical_to(true_value), c"return_val.is_identical_to(true_value)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_TRUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_true_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_TRUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLoadTrue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 93)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 93), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 93), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLoadTrueTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadTrueTest>::new_interpreter_test_interpreter_load_true_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLoadTrueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_TRUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadTrueTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLoadTrueTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLoadTrueTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLoadTrueTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLoadTrueTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLoadTrueTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLoadTrueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_TRUE_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLoadTrueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLoadTrueTestVtable {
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
pub struct InterpreterTestInterpreterLoadFalseTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLoadFalseTest, base: InterpreterTest);

impl InterpreterTestInterpreterLoadFalseTest {
    pub unsafe fn test_body(&self) {
        let false_value = Handle::<Object>::from_handle(TestWithIsolate::i_isolate(self).factory().false_value());
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                0,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        builder.load_false().return_();
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        let return_val = self.run_bytecode(bytecode_array, MaybeHandle::new());
        check!(return_val.is_identical_to(false_value), c"return_val.is_identical_to(false_value)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_FALSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_false_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_FALSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLoadFalse".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 104)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 104), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 104), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLoadFalseTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadFalseTest>::new_interpreter_test_interpreter_load_false_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLoadFalseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_FALSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadFalseTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLoadFalseTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLoadFalseTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLoadFalseTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLoadFalseTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLoadFalseTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLoadFalseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_FALSE_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLoadFalseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLoadFalseTestVtable {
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
pub struct InterpreterTestInterpreterLoadLiteralTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLoadLiteralTest, base: InterpreterTest);

impl InterpreterTestInterpreterLoadLiteralTest {
    pub unsafe fn test_body(&self) {
        // Small Smis.
        for i in -128..128i32 {
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    self.zone(),
                    1,
                    0,
                    Ptr::null(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            builder.load_literal(Smi::from_int(i)).return_();
            let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
            let return_val = self.run_bytecode(bytecode_array, MaybeHandle::new());
            let _cmp =
                cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(i));
            rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(i)");
        }
        // Large Smis.
        {
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    self.zone(),
                    1,
                    0,
                    Ptr::null(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            builder.load_literal(Smi::from_int(0x12345678)).return_();
            let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
            let return_val = self.run_bytecode(bytecode_array, MaybeHandle::new());
            let _cmp = cmp_eq_impl_smi_smi(
                cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()),
                Smi::from_int(0x12345678),
            );
            rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(0x12345678)");
        }
        // Heap numbers.
        {
            rt::object!(
                ast_factory = AstValueFactory::construct(
                    self.zone(),
                    TestWithIsolate::i_isolate(self).ast_string_constants(),
                    HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
                )
            );
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    self.zone(),
                    1,
                    0,
                    Ptr::null(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            builder.load_literal_f64(-2.1e19).return_();
            ast_factory.internalize(TestWithIsolate::i_isolate(self));
            let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
            let return_val = self.run_bytecode(bytecode_array, MaybeHandle::new());
            check_eq!(
                cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(return_val.deref_object()).value(),
                -2.1e19,
                c"i::Cast<i::HeapNumber>(*return_val)->value() == -2.1e19"
            );
        }
        // Strings.
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                TestWithIsolate::i_isolate(self).ast_string_constants(),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
            )
        );
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                0,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let raw_string = ast_factory.get_one_byte_string_str(c"String".p());
        builder.load_literal_ast_raw_string(raw_string).return_();
        ast_factory.internalize(TestWithIsolate::i_isolate(self));
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        let return_val = self.run_bytecode(bytecode_array, MaybeHandle::new());
        check!(
            cast::<String, Object, _, Tagged<String>>(return_val.deref_object())
                .equals(Tagged::from_tagged(raw_string.string().deref())),
            c"i::Cast<i::String>(*return_val)->Equals(*raw_string->string())"
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_LITERAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_literal_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_LITERAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLoadLiteral".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 115)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 115), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 115), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLoadLiteralTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadLiteralTest>::new_interpreter_test_interpreter_load_literal_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLoadLiteralTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_LITERAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadLiteralTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLoadLiteralTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLoadLiteralTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLoadLiteralTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLoadLiteralTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLoadLiteralTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLoadLiteralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_LITERAL_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLoadLiteralTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLoadLiteralTestVtable {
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
pub struct InterpreterTestInterpreterLoadStoreRegistersTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLoadStoreRegistersTest, base: InterpreterTest);

impl InterpreterTestInterpreterLoadStoreRegistersTest {
    pub unsafe fn test_body(&self) {
        let true_value = Handle::<Object>::from_handle(TestWithIsolate::i_isolate(self).factory().true_value());
        let mut i: i32 = 0;
        while i <= MAX_INT8 {
            {
                rt::object!(
                    builder = BytecodeArrayBuilder::construct_with_zone(
                        self.zone(),
                        1,
                        i + 1,
                        Ptr::null(),
                        RecordingMode::RECORD_SOURCE_POSITIONS
                    )
                );
                let reg = Register::new(i);
                builder
                    .load_true()
                    .store_accumulator_in_register(reg)
                    .load_false()
                    .load_accumulator_with_register(reg)
                    .return_();
                let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
                let return_val = self.run_bytecode(bytecode_array, MaybeHandle::new());
                check!(return_val.is_identical_to(true_value), c"return_val.is_identical_to(true_value)");
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_STORE_REGISTERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_store_registers_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_STORE_REGISTERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLoadStoreRegisters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 171)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 171), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 171), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLoadStoreRegistersTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadStoreRegistersTest>::new_interpreter_test_interpreter_load_store_registers_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLoadStoreRegistersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_STORE_REGISTERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadStoreRegistersTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLoadStoreRegistersTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLoadStoreRegistersTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLoadStoreRegistersTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLoadStoreRegistersTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLoadStoreRegistersTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLoadStoreRegistersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_STORE_REGISTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLoadStoreRegistersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLoadStoreRegistersTestVtable {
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

pub static SHIFT_OPERATORS: rt::Const<[TokenValue; 3]> =
    rt::Const::new([TokenValue::Shl, TokenValue::Sar, TokenValue::Shr]);

pub static ARITHMETIC_OPERATORS: rt::Const<[TokenValue; 11]> = rt::Const::new([
    TokenValue::BitOr,
    TokenValue::BitXor,
    TokenValue::BitAnd,
    TokenValue::Shl,
    TokenValue::Sar,
    TokenValue::Shr,
    TokenValue::Add,
    TokenValue::Sub,
    TokenValue::Mul,
    TokenValue::Div,
    TokenValue::Mod,
]);

pub unsafe fn binary_op_c(op: TokenValue, lhs: f64, rhs: f64) -> f64 {
    match op {
        TokenValue::Add => lhs + rhs,
        TokenValue::Sub => lhs - rhs,
        TokenValue::Mul => lhs * rhs,
        TokenValue::Div => divide_f64(lhs, rhs),
        TokenValue::Mod => modulo(lhs, rhs),
        TokenValue::BitOr => (double_to_int32(lhs) | double_to_int32(rhs)) as f64,
        TokenValue::BitXor => (double_to_int32(lhs) ^ double_to_int32(rhs)) as f64,
        TokenValue::BitAnd => (double_to_int32(lhs) & double_to_int32(rhs)) as f64,
        TokenValue::Shl => shl_with_wraparound_i32(double_to_int32(lhs), double_to_int32(rhs)) as f64,
        TokenValue::Sar => {
            let val = double_to_int32(lhs);
            let count = double_to_uint32(rhs) & 0x1F;
            let result = val >> count;
            result as f64
        }
        TokenValue::Shr => {
            let val = double_to_uint32(lhs);
            let count = double_to_uint32(rhs) & 0x1F;
            let result = val >> count;
            result as f64
        }
        _ => unreachable!(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterShiftOpsSmiTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterShiftOpsSmiTest, base: InterpreterTest);

impl InterpreterTestInterpreterShiftOpsSmiTest {
    pub unsafe fn test_body(&self) {
        let mut lhs_inputs: [i32; 5] = [0, -17, -182, 1073741823, -1];
        let mut rhs_inputs: [i32; 11] = [5, 2, 1, -1, -2, 0, 31, 32, -32, 64, 37];
        let mut l: usize = 0;
        while l < arraysize!(lhs_inputs) {
            let mut r: usize = 0;
            while r < arraysize!(rhs_inputs) {
                let mut o: usize = 0;
                while o < rt::len(SHIFT_OPERATORS.p()) {
                    {
                        let factory = TestWithIsolate::i_isolate(self).factory();
                        rt::object!(
                            builder = BytecodeArrayBuilder::construct_with_zone(
                                self.zone(),
                                1,
                                1,
                                Ptr::null(),
                                RecordingMode::RECORD_SOURCE_POSITIONS
                            )
                        );
                        let reg = Register::new(0);
                        let lhs = *lhs_inputs.p().cast::<i32>().add(l);
                        let rhs = *rhs_inputs.p().cast::<i32>().add(r);
                        builder
                            .load_literal(Smi::from_int(lhs))
                            .store_accumulator_in_register(reg)
                            .load_literal(Smi::from_int(rhs))
                            .binary_operation(
                                *SHIFT_OPERATORS.p().cast::<TokenValue>().add(o),
                                reg,
                                FEEDBACK_IS_EMBEDDED,
                            )
                            .return_();
                        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
                        rt::object!(
                            tester = InterpreterTester::construct_with_bytecode(
                                TestWithIsolate::i_isolate(self),
                                bytecode_array,
                                MaybeHandle::new(),
                                FUNCTION_NAME.p().cast()
                            )
                        );
                        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                        let return_value =
                            DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                        let expected_value =
                            DirectHandle::<Object, Handle<Object>>::from_handle_number(factory.new_number_young(
                                binary_op_c(*SHIFT_OPERATORS.p().cast::<TokenValue>().add(o), lhs as f64, rhs as f64),
                            ));
                        check!(
                            Object::same_value(return_value.deref_object(), expected_value.deref_object()),
                            c"Object::SameValue(*return_value, *expected_value)"
                        );
                    }
                    o += 1;
                }
                r += 1;
            }
            l += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_SHIFT_OPS_SMI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_shift_ops_smi_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_SHIFT_OPS_SMI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterShiftOpsSmi".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 238)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 238), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 238), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterShiftOpsSmiTest>(TestFactoryImpl::<InterpreterTestInterpreterShiftOpsSmiTest>::new_interpreter_test_interpreter_shift_ops_smi_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterShiftOpsSmiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_SHIFT_OPS_SMI_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterShiftOpsSmiTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterShiftOpsSmiTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterShiftOpsSmiTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterShiftOpsSmiTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterShiftOpsSmiTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterShiftOpsSmiTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterShiftOpsSmiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_SHIFT_OPS_SMI_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterShiftOpsSmiTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterShiftOpsSmiTestVtable {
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
pub struct InterpreterTestInterpreterBinaryOpsSmiTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterBinaryOpsSmiTest, base: InterpreterTest);

impl InterpreterTestInterpreterBinaryOpsSmiTest {
    pub unsafe fn test_body(&self) {
        let mut lhs_inputs: [i32; 5] = [3266, 1024, 0, -17, -18000];
        let mut rhs_inputs: [i32; 8] = [3266, 5, 4, 3, 2, 1, -1, -2];
        let mut l: usize = 0;
        while l < arraysize!(lhs_inputs) {
            let mut r: usize = 0;
            while r < arraysize!(rhs_inputs) {
                let mut o: usize = 0;
                while o < rt::len(ARITHMETIC_OPERATORS.p()) {
                    {
                        let factory = TestWithIsolate::i_isolate(self).factory();
                        rt::object!(
                            builder = BytecodeArrayBuilder::construct_with_zone(
                                self.zone(),
                                1,
                                1,
                                Ptr::null(),
                                RecordingMode::RECORD_SOURCE_POSITIONS
                            )
                        );
                        let reg = Register::new(0);
                        let lhs = *lhs_inputs.p().cast::<i32>().add(l);
                        let rhs = *rhs_inputs.p().cast::<i32>().add(r);
                        builder
                            .load_literal(Smi::from_int(lhs))
                            .store_accumulator_in_register(reg)
                            .load_literal(Smi::from_int(rhs))
                            .binary_operation(
                                *ARITHMETIC_OPERATORS.p().cast::<TokenValue>().add(o),
                                reg,
                                FEEDBACK_IS_EMBEDDED,
                            )
                            .return_();
                        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
                        rt::object!(
                            tester = InterpreterTester::construct_with_bytecode(
                                TestWithIsolate::i_isolate(self),
                                bytecode_array,
                                MaybeHandle::new(),
                                FUNCTION_NAME.p().cast()
                            )
                        );
                        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                        let return_value =
                            DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                        let expected_value = DirectHandle::<Object, Handle<Object>>::from_handle_number(
                            factory.new_number_young(binary_op_c(
                                *ARITHMETIC_OPERATORS.p().cast::<TokenValue>().add(o),
                                lhs as f64,
                                rhs as f64,
                            )),
                        );
                        check!(
                            Object::same_value(return_value.deref_object(), expected_value.deref_object()),
                            c"Object::SameValue(*return_value, *expected_value)"
                        );
                    }
                    o += 1;
                }
                r += 1;
            }
            l += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_BINARY_OPS_SMI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_binary_ops_smi_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_BINARY_OPS_SMI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterBinaryOpsSmi".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 269)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 269), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 269), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterBinaryOpsSmiTest>(TestFactoryImpl::<InterpreterTestInterpreterBinaryOpsSmiTest>::new_interpreter_test_interpreter_binary_ops_smi_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterBinaryOpsSmiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_BINARY_OPS_SMI_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBinaryOpsSmiTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsSmiTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsSmiTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsSmiTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsSmiTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsSmiTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsSmiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_BINARY_OPS_SMI_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterBinaryOpsSmiTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterBinaryOpsSmiTestVtable {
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
pub struct InterpreterTestInterpreterBinaryOpsHeapNumberTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterBinaryOpsHeapNumberTest, base: InterpreterTest);

impl InterpreterTestInterpreterBinaryOpsHeapNumberTest {
    pub unsafe fn test_body(&self) {
        let mut lhs_inputs: [f64; 6] = [3266.101, 1024.12, 0.01, -17.99, -18000.833, 9.1e17];
        let mut rhs_inputs: [f64; 9] = [3266.101, 5.999, 4.778, 3.331, 2.643, 1.1, -1.8, -2.9, 8.3e-27];
        let mut l: usize = 0;
        while l < arraysize!(lhs_inputs) {
            let mut r: usize = 0;
            while r < arraysize!(rhs_inputs) {
                let mut o: usize = 0;
                while o < rt::len(ARITHMETIC_OPERATORS.p()) {
                    {
                        let factory = TestWithIsolate::i_isolate(self).factory();
                        rt::object!(
                            builder = BytecodeArrayBuilder::construct_with_zone(
                                self.zone(),
                                1,
                                1,
                                Ptr::null(),
                                RecordingMode::RECORD_SOURCE_POSITIONS
                            )
                        );
                        let reg = Register::new(0);
                        let lhs = *lhs_inputs.p().cast::<f64>().add(l);
                        let rhs = *rhs_inputs.p().cast::<f64>().add(r);
                        builder
                            .load_literal_f64(lhs)
                            .store_accumulator_in_register(reg)
                            .load_literal_f64(rhs)
                            .binary_operation(
                                *ARITHMETIC_OPERATORS.p().cast::<TokenValue>().add(o),
                                reg,
                                FEEDBACK_IS_EMBEDDED,
                            )
                            .return_();
                        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
                        rt::object!(
                            tester = InterpreterTester::construct_with_bytecode(
                                TestWithIsolate::i_isolate(self),
                                bytecode_array,
                                MaybeHandle::new(),
                                FUNCTION_NAME.p().cast()
                            )
                        );
                        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                        let return_value =
                            DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                        let expected_value =
                            DirectHandle::<Object, Handle<Object>>::from_handle_number(factory.new_number_young(
                                binary_op_c(*ARITHMETIC_OPERATORS.p().cast::<TokenValue>().add(o), lhs, rhs),
                            ));
                        check!(
                            Object::same_value(return_value.deref_object(), expected_value.deref_object()),
                            c"Object::SameValue(*return_value, *expected_value)"
                        );
                    }
                    o += 1;
                }
                r += 1;
            }
            l += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_BINARY_OPS_HEAP_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_binary_ops_heap_number_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_BINARY_OPS_HEAP_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterBinaryOpsHeapNumber".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 300)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 300), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 300), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterBinaryOpsHeapNumberTest>(TestFactoryImpl::<InterpreterTestInterpreterBinaryOpsHeapNumberTest>::new_interpreter_test_interpreter_binary_ops_heap_number_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterBinaryOpsHeapNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_BINARY_OPS_HEAP_NUMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBinaryOpsHeapNumberTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsHeapNumberTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsHeapNumberTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsHeapNumberTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsHeapNumberTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsHeapNumberTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsHeapNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_BINARY_OPS_HEAP_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterBinaryOpsHeapNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterBinaryOpsHeapNumberTestVtable {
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
pub struct InterpreterTestInterpreterBinaryOpsBigIntTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterBinaryOpsBigIntTest, base: InterpreterTest);

impl InterpreterTestInterpreterBinaryOpsBigIntTest {
    pub unsafe fn test_body(&self) {
        // This test only checks that the recorded type feedback is BigInt.
        let mut inputs: [AstBigInt; 3] =
            [AstBigInt::new(c"1".p()), AstBigInt::new(c"-42".p()), AstBigInt::new(c"0xFFFF".p())];
        let mut l: usize = 0;
        while l < arraysize!(inputs) {
            let mut r: usize = 0;
            while r < arraysize!(inputs) {
                let mut o: usize = 0;
                while o < rt::len(ARITHMETIC_OPERATORS.p()) {
                    'next: {
                        // Skip over unsigned right shift.
                        if matches!(*ARITHMETIC_OPERATORS.p().cast::<TokenValue>().add(o), TokenValue::Shr) {
                            break 'next;
                        }
                        rt::object!(
                            builder = BytecodeArrayBuilder::construct_with_zone(
                                self.zone(),
                                1,
                                1,
                                Ptr::null(),
                                RecordingMode::RECORD_SOURCE_POSITIONS
                            )
                        );
                        let reg = Register::new(0);
                        let lhs = *inputs.p().cast::<AstBigInt>().add(l);
                        let rhs = *inputs.p().cast::<AstBigInt>().add(r);
                        builder
                            .load_literal_ast_bigint(lhs)
                            .store_accumulator_in_register(reg)
                            .load_literal_ast_bigint(rhs);
                        let bytecode_offset = builder.current_bytecode_size();
                        builder
                            .binary_operation(
                                *ARITHMETIC_OPERATORS.p().cast::<TokenValue>().add(o),
                                reg,
                                FEEDBACK_IS_EMBEDDED,
                            )
                            .return_();
                        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
                        rt::object!(
                            tester = InterpreterTester::construct_with_bytecode(
                                TestWithIsolate::i_isolate(self),
                                bytecode_array,
                                MaybeHandle::new(),
                                FUNCTION_NAME.p().cast()
                            )
                        );
                        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                        let return_value =
                            DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                        check!(is_bigint(return_value.deref_object()), c"IsBigInt(*return_value)");
                        let embedded_feedback = tester.get_embedded_feedback_binary_operation_feedback(
                            *ARITHMETIC_OPERATORS.p().cast::<TokenValue>().add(o),
                            bytecode_offset,
                            /* feedback_value_offset= */ 2,
                        );
                        // TODO(panq): Create a standalone unit test for BigInt64.
                        check!(matches!(embedded_feedback, BinaryOperationFeedbackType::BigInt64 | BinaryOperationFeedbackType::BigInt), c"BinaryOperationFeedback::kBigInt64 == embedded_feedback || BinaryOperationFeedback::kBigInt == embedded_feedback");
                    }
                    o += 1;
                }
                r += 1;
            }
            l += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_BINARY_OPS_BIGINT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_binary_ops_bigint_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_BINARY_OPS_BIGINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterBinaryOpsBigInt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 332)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 332), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 332), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterBinaryOpsBigIntTest>(TestFactoryImpl::<InterpreterTestInterpreterBinaryOpsBigIntTest>::new_interpreter_test_interpreter_binary_ops_bigint_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterBinaryOpsBigIntTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_BINARY_OPS_BIGINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBinaryOpsBigIntTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsBigIntTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsBigIntTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsBigIntTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsBigIntTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsBigIntTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterBinaryOpsBigIntTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_BINARY_OPS_BIGINT_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterBinaryOpsBigIntTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterBinaryOpsBigIntTestVtable {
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
pub struct LiteralForTest {
    pub type_: LiteralForTestType,
    pub string: Ptr<AstRawString>,
}

impl LiteralForTest {
    #[inline(always)]
    pub unsafe fn number(&self) -> Ptr<f64> { Ptr::new(&raw const self.string as *mut f64) }

    #[inline(always)]
    pub unsafe fn smi(&self) -> Ptr<i32> { Ptr::new(&raw const self.string as *mut i32) }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LiteralForTestType {
    String,
    HeapNumber,
    Smi,
    True,
    False,
    Undefined,
    Null,
}

impl LiteralForTest {
    #[inline]
    pub unsafe fn new(string: Ptr<AstRawString>) -> Self { Self { type_: LiteralForTestType::String, string } }

    #[inline]
    pub unsafe fn from_f64(number: f64) -> Self {
        let this = Self { type_: LiteralForTestType::HeapNumber, string: Ptr::null() };
        *this.number().m() = number;
        this
    }

    #[inline]
    pub unsafe fn from_i32(smi: i32) -> Self {
        let this = Self { type_: LiteralForTestType::Smi, string: Ptr::null() };
        *this.smi().m() = smi;
        this
    }

    #[inline]
    pub unsafe fn from_literal_for_test_type(type_: LiteralForTestType) -> Self { Self { type_, string: Ptr::null() } }
}

pub unsafe fn load_literal_for_test(builder: Ptr<BytecodeArrayBuilder>, value: Ptr<LiteralForTest>) {
    match value.type_ {
        LiteralForTestType::String => {
            builder.load_literal_ast_raw_string(value.string);
        }
        LiteralForTestType::HeapNumber => {
            builder.load_literal_f64(*value.number());
        }
        LiteralForTestType::Smi => {
            builder.load_literal(Smi::from_int(*value.smi()));
        }
        LiteralForTestType::True => {
            builder.load_true();
        }
        LiteralForTestType::False => {
            builder.load_false();
        }
        LiteralForTestType::Undefined => {
            builder.load_undefined();
        }
        LiteralForTestType::Null => {
            builder.load_null();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterStringAddTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterStringAddTest, base: InterpreterTest);

impl InterpreterTestInterpreterStringAddTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                TestWithIsolate::i_isolate(self).ast_string_constants(),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
            )
        );
        let mut test_cases: [InterpreterTestInterpreterStringAddTestTestBodyTestCase; 8] = [
            InterpreterTestInterpreterStringAddTestTestBodyTestCase {
                lhs: ast_factory.get_one_byte_string_str(c"a".p()),
                rhs: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"b".p())),
                expected_value: Handle::from_handle(
                    factory.new_string_from_static_chars::<3>(Ptr::new(rt::literal(b"ab\0")), AllocationType::Young),
                ),
                expected_feedback: BinaryOperationFeedbackType::String as i32,
            },
            InterpreterTestInterpreterStringAddTestTestBodyTestCase {
                lhs: ast_factory.get_one_byte_string_str(c"aaaaaa".p()),
                rhs: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"b".p())),
                expected_value: Handle::from_handle(
                    factory
                        .new_string_from_static_chars::<8>(Ptr::new(rt::literal(b"aaaaaab\0")), AllocationType::Young),
                ),
                expected_feedback: BinaryOperationFeedbackType::String as i32,
            },
            InterpreterTestInterpreterStringAddTestTestBodyTestCase {
                lhs: ast_factory.get_one_byte_string_str(c"aaa".p()),
                rhs: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"bbbbb".p())),
                expected_value: Handle::from_handle(
                    factory
                        .new_string_from_static_chars::<9>(Ptr::new(rt::literal(b"aaabbbbb\0")), AllocationType::Young),
                ),
                expected_feedback: BinaryOperationFeedbackType::String as i32,
            },
            InterpreterTestInterpreterStringAddTestTestBodyTestCase {
                lhs: ast_factory.get_one_byte_string_str(Ptr::new(rt::EMPTY.as_ptr())),
                rhs: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"b".p())),
                expected_value: Handle::from_handle(
                    factory.new_string_from_static_chars::<2>(Ptr::new(rt::literal(b"b\0")), AllocationType::Young),
                ),
                expected_feedback: BinaryOperationFeedbackType::String as i32,
            },
            InterpreterTestInterpreterStringAddTestTestBodyTestCase {
                lhs: ast_factory.get_one_byte_string_str(c"a".p()),
                rhs: LiteralForTest::new(ast_factory.get_one_byte_string_str(Ptr::new(rt::EMPTY.as_ptr()))),
                expected_value: Handle::from_handle(
                    factory.new_string_from_static_chars::<2>(Ptr::new(rt::literal(b"a\0")), AllocationType::Young),
                ),
                expected_feedback: BinaryOperationFeedbackType::String as i32,
            },
            InterpreterTestInterpreterStringAddTestTestBodyTestCase {
                lhs: ast_factory.get_one_byte_string_str(c"1.11".p()),
                rhs: LiteralForTest::from_f64(2.5),
                expected_value: Handle::from_handle(
                    factory
                        .new_string_from_static_chars::<8>(Ptr::new(rt::literal(b"1.112.5\0")), AllocationType::Young),
                ),
                expected_feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterStringAddTestTestBodyTestCase {
                lhs: ast_factory.get_one_byte_string_str(c"-1.11".p()),
                rhs: LiteralForTest::from_f64(2.56),
                expected_value: Handle::from_handle(
                    factory.new_string_from_static_chars::<10>(
                        Ptr::new(rt::literal(b"-1.112.56\0")),
                        AllocationType::Young,
                    ),
                ),
                expected_feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterStringAddTestTestBodyTestCase {
                lhs: ast_factory.get_one_byte_string_str(Ptr::new(rt::EMPTY.as_ptr())),
                rhs: LiteralForTest::from_f64(2.5),
                expected_value: Handle::from_handle(
                    factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"2.5\0")), AllocationType::Young),
                ),
                expected_feedback: BinaryOperationFeedbackType::Any as i32,
            },
        ];
        ast_factory.internalize(TestWithIsolate::i_isolate(self));
        let mut i: usize = 0;
        while i < arraysize!(test_cases) {
            {
                rt::object!(
                    builder = BytecodeArrayBuilder::construct_with_zone(
                        self.zone(),
                        1,
                        1,
                        Ptr::null(),
                        RecordingMode::RECORD_SOURCE_POSITIONS
                    )
                );
                let reg = Register::new(0);
                builder
                    .load_literal_ast_raw_string(
                        test_cases.p().cast::<InterpreterTestInterpreterStringAddTestTestBodyTestCase>().add(i).lhs,
                    )
                    .store_accumulator_in_register(reg);
                load_literal_for_test(
                    builder,
                    test_cases.p().cast::<InterpreterTestInterpreterStringAddTestTestBodyTestCase>().add(i).rhs.p(),
                );
                let bytecode_offset = builder.current_bytecode_size();
                builder.binary_operation(TokenValue::Add, reg, FEEDBACK_IS_EMBEDDED).return_();
                let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
                rt::object!(
                    tester = InterpreterTester::construct_with_bytecode(
                        TestWithIsolate::i_isolate(self),
                        bytecode_array,
                        MaybeHandle::new(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        test_cases
                            .p()
                            .cast::<InterpreterTestInterpreterStringAddTestTestBodyTestCase>()
                            .add(i)
                            .expected_value
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *test_cases[i].expected_value)"
                );
                let embedded_feedback = tester.get_embedded_feedback_binary_operation_feedback(
                    TokenValue::Add,
                    bytecode_offset,
                    /* feedback_value_offset= */ 2,
                );
                let _cmp = cmp_eq_impl_binary_operation_feedback_type(
                    test_cases
                        .p()
                        .cast::<InterpreterTestInterpreterStringAddTestTestBodyTestCase>()
                        .add(i)
                        .expected_feedback,
                    embedded_feedback,
                );
                rt::check!(_cmp, v8_fatal, c"test_cases[i].expected_feedback == embedded_feedback");
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_STRING_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_string_add_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_STRING_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterStringAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 421)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 421), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 421), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterStringAddTest>(TestFactoryImpl::<InterpreterTestInterpreterStringAddTest>::new_interpreter_test_interpreter_string_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterStringAddTestTestBodyTestCase {
    pub lhs: Ptr<AstRawString>,
    pub rhs: LiteralForTest,
    pub expected_value: Handle<Object>,
    pub expected_feedback: i32,
}

impl InterpreterTestInterpreterStringAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_STRING_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterStringAddTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterStringAddTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterStringAddTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterStringAddTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterStringAddTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterStringAddTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterStringAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_STRING_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterStringAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterStringAddTestVtable {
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
pub struct InterpreterTestInterpreterReceiverParameterTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterReceiverParameterTest, base: InterpreterTest);

impl InterpreterTestInterpreterReceiverParameterTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                0,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        builder.load_accumulator_with_register(builder.receiver()).return_();
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        let object = InterpreterTester::new_object(c"({ val : 123 })".p());
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(self),
                bytecode_array,
                MaybeHandle::new(),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableWithReceiver, mut callable = tester.get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>());
        let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
            callable.call(DirectHandle::from_handle_js_any(object)).to_handle_checked_2(),
        );
        check!(return_val.is_identical_to_js_any(object), c"return_val.is_identical_to(object)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_RECEIVER_PARAMETER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_receiver_parameter_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_RECEIVER_PARAMETER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterReceiverParameter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 485)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 485), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 485), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterReceiverParameterTest>(TestFactoryImpl::<InterpreterTestInterpreterReceiverParameterTest>::new_interpreter_test_interpreter_receiver_parameter_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterReceiverParameterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_RECEIVER_PARAMETER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterReceiverParameterTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterReceiverParameterTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterReceiverParameterTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterReceiverParameterTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterReceiverParameterTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterReceiverParameterTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterReceiverParameterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_RECEIVER_PARAMETER_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterReceiverParameterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterReceiverParameterTestVtable {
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
pub struct InterpreterTestInterpreterParameter0Test {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterParameter0Test, base: InterpreterTest);

impl InterpreterTestInterpreterParameter0Test {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                2,
                0,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        builder.load_accumulator_with_register(builder.parameter(0)).return_();
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(self),
                bytecode_array,
                MaybeHandle::new(),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableUndefinedReceiverObject, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiverObject, 1>());
        // Check for heap objects.
        let true_value = Handle::<Object>::from_handle(TestWithIsolate::i_isolate(self).factory().true_value());
        let mut return_val =
            DirectHandle::<Object, Handle<Object>>::from_handle(callable.call(true_value).to_handle_checked_2());
        check!(return_val.is_identical_to(true_value), c"return_val.is_identical_to(true_value)");
        // Check for Smis.
        return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
            callable
                .call(Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(3),
                    TestWithIsolate::i_isolate(self),
                )))
                .to_handle_checked_2(),
        );
        let _cmp = cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(3));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(3)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_PARAMETER0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_parameter0_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_PARAMETER0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterParameter0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 500)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 500), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 500), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterParameter0Test>(TestFactoryImpl::<InterpreterTestInterpreterParameter0Test>::new_interpreter_test_interpreter_parameter0_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterParameter0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_PARAMETER0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterParameter0TestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterParameter0Test),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterParameter0Test),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterParameter0Test),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterParameter0Test),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterParameter0Test),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterParameter0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_PARAMETER0_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterParameter0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterParameter0TestVtable {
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
pub struct InterpreterTestInterpreterParameter8Test {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterParameter8Test, base: InterpreterTest);

impl InterpreterTestInterpreterParameter8Test {
    pub unsafe fn test_body(&self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                TestWithIsolate::i_isolate(self).ast_string_constants(),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
            )
        );
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                8,
                0,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        builder
            .load_accumulator_with_register(builder.receiver())
            .binary_operation(TokenValue::Add, builder.parameter(0), FEEDBACK_IS_EMBEDDED)
            .binary_operation(TokenValue::Add, builder.parameter(1), FEEDBACK_IS_EMBEDDED)
            .binary_operation(TokenValue::Add, builder.parameter(2), FEEDBACK_IS_EMBEDDED)
            .binary_operation(TokenValue::Add, builder.parameter(3), FEEDBACK_IS_EMBEDDED)
            .binary_operation(TokenValue::Add, builder.parameter(4), FEEDBACK_IS_EMBEDDED)
            .binary_operation(TokenValue::Add, builder.parameter(5), FEEDBACK_IS_EMBEDDED)
            .binary_operation(TokenValue::Add, builder.parameter(6), FEEDBACK_IS_EMBEDDED)
            .return_();
        ast_factory.internalize(TestWithIsolate::i_isolate(self));
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(self),
                bytecode_array,
                MaybeHandle::new(),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableWithReceiverObject, mut callable = tester.get_callable_with_receiver::<InterpreterCallableWithReceiverObject, 7>());
        let arg1 =
            DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), TestWithIsolate::i_isolate(self));
        let arg2 = Handle::<Smi>::with_object_smi(Smi::from_int(2), TestWithIsolate::i_isolate(self));
        let arg3 = Handle::<Smi>::with_object_smi(Smi::from_int(3), TestWithIsolate::i_isolate(self));
        let arg4 = Handle::<Smi>::with_object_smi(Smi::from_int(4), TestWithIsolate::i_isolate(self));
        let arg5 = Handle::<Smi>::with_object_smi(Smi::from_int(5), TestWithIsolate::i_isolate(self));
        let arg6 = Handle::<Smi>::with_object_smi(Smi::from_int(6), TestWithIsolate::i_isolate(self));
        let arg7 = Handle::<Smi>::with_object_smi(Smi::from_int(7), TestWithIsolate::i_isolate(self));
        let arg8 = Handle::<Smi>::with_object_smi(Smi::from_int(8), TestWithIsolate::i_isolate(self));
        // Check for Smis.
        let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
            callable
                .call(
                    DirectHandle::from_direct_handle_smi(arg1),
                    Handle::from_handle_smi(arg2),
                    Handle::from_handle_smi(arg3),
                    Handle::from_handle_smi(arg4),
                    Handle::from_handle_smi(arg5),
                    Handle::from_handle_smi(arg6),
                    Handle::from_handle_smi(arg7),
                    Handle::from_handle_smi(arg8),
                )
                .to_handle_checked_2(),
        );
        let _cmp = cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(36));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(36)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_PARAMETER8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_parameter8_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_PARAMETER8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterParameter8".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 520)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 520), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 520), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterParameter8Test>(TestFactoryImpl::<InterpreterTestInterpreterParameter8Test>::new_interpreter_test_interpreter_parameter8_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterParameter8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_PARAMETER8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterParameter8TestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterParameter8Test),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterParameter8Test),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterParameter8Test),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterParameter8Test),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterParameter8Test),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterParameter8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_PARAMETER8_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterParameter8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterParameter8TestVtable {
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
pub struct InterpreterTestInterpreterBinaryOpTypeFeedbackTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterBinaryOpTypeFeedbackTest, base: InterpreterTest);

impl InterpreterTestInterpreterBinaryOpTypeFeedbackTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                TestWithIsolate::i_isolate(self).ast_string_constants(),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
            )
        );
        // ADD
        // SUB
        // MUL
        // DIV
        // MOD
        let test_cases: [InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation; 26] = [
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::from_i32(2),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(5),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::from_i32(Smi::MAX_VALUE),
                arg2: LiteralForTest::from_i32(1),
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self).factory().new_heap_number_young(Smi::MAX_VALUE as f64 + 1.0),
                ),
                feedback: if V8_FLAGS.additive_safe_int_feedback.to_value() {
                    BinaryOperationFeedbackType::AdditiveSafeInteger
                } else {
                    BinaryOperationFeedbackType::Number
                } as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self).factory().new_heap_number_young(3.1415 + 3.0),
                ),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_f64(1.4142),
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self).factory().new_heap_number_young(3.1415 + 1.4142),
                ),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"foo".p())),
                arg2: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"bar".p())),
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self)
                        .factory()
                        .new_string_from_ascii_checked(c"foobar".p(), AllocationType::Young),
                ),
                feedback: BinaryOperationFeedbackType::String as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::from_i32(2),
                arg2: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"2".p())),
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self)
                        .factory()
                        .new_string_from_ascii_checked(c"22".p(), AllocationType::Young),
                ),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::from_i32(2),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(-1),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::from_i32(Smi::MIN_VALUE),
                arg2: LiteralForTest::from_i32(1),
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self).factory().new_heap_number_young(Smi::MIN_VALUE as f64 - 1.0),
                ),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self).factory().new_heap_number_young(3.1415 - 3.0),
                ),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_f64(1.4142),
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self).factory().new_heap_number_young(3.1415 - 1.4142),
                ),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::from_i32(2),
                arg2: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"1".p())),
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(1),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mul,
                arg1: LiteralForTest::from_i32(2),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(6),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mul,
                arg1: LiteralForTest::from_i32(Smi::MIN_VALUE),
                arg2: LiteralForTest::from_i32(2),
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self).factory().new_heap_number_young(Smi::MIN_VALUE as f64 * 2.0),
                ),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mul,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self).factory().new_heap_number_young(3.0 * 3.1415),
                ),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mul,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_f64(1.4142),
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self).factory().new_heap_number_young(3.1415 * 1.4142),
                ),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mul,
                arg1: LiteralForTest::from_i32(2),
                arg2: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"1".p())),
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(2),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Div,
                arg1: LiteralForTest::from_i32(6),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(2),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Div,
                arg1: LiteralForTest::from_i32(3),
                arg2: LiteralForTest::from_i32(2),
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self).factory().new_heap_number_young(3.0 / 2.0),
                ),
                feedback: BinaryOperationFeedbackType::SignedSmallInputs as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Div,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self).factory().new_heap_number_young(3.1415 / 3.0),
                ),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Div,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_f64(-f64::INFINITY),
                result: Handle::from_handle(TestWithIsolate::i_isolate(self).factory().new_heap_number_young(-0.0)),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Div,
                arg1: LiteralForTest::from_i32(2),
                arg2: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"1".p())),
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(2),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mod,
                arg1: LiteralForTest::from_i32(5),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(2),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mod,
                arg1: LiteralForTest::from_i32(-4),
                arg2: LiteralForTest::from_i32(2),
                result: Handle::from_handle(TestWithIsolate::i_isolate(self).factory().new_heap_number_young(-0.0)),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mod,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self).factory().new_heap_number_young(rt::math::fmod(3.1415f64, 3.0f64)),
                ),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mod,
                arg1: LiteralForTest::from_f64(-3.1415),
                arg2: LiteralForTest::from_f64(-1.4142),
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self)
                        .factory()
                        .new_heap_number_young(rt::math::fmod(-3.1415f64, -1.4142f64)),
                ),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mod,
                arg1: LiteralForTest::from_i32(3),
                arg2: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"-2".p())),
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(1),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
        ];
        ast_factory.internalize(TestWithIsolate::i_isolate(self));
        for test_case in rt::each_in(test_cases.p()) {
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    self.zone(),
                    1,
                    1,
                    Ptr::null(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            let reg = Register::new(0);
            load_literal_for_test(builder, test_case.arg1.p());
            builder.store_accumulator_in_register(reg);
            load_literal_for_test(builder, test_case.arg2.p());
            let bytecode_offset = builder.current_bytecode_size();
            builder.binary_operation(test_case.op, reg, FEEDBACK_IS_EMBEDDED).return_();
            let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
            rt::object!(
                tester = InterpreterTester::construct_with_bytecode(
                    TestWithIsolate::i_isolate(self),
                    bytecode_array,
                    MaybeHandle::new(),
                    FUNCTION_NAME.p().cast()
                )
            );
            rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
            let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
            let embedded_feedback = tester.get_embedded_feedback_binary_operation_feedback(
                test_case.op,
                bytecode_offset,
                /* feedback_value_offset= */ 2,
            );
            let _cmp = cmp_eq_impl_binary_operation_feedback_type(test_case.feedback, embedded_feedback);
            rt::check!(_cmp, v8_fatal, c"test_case.feedback == embedded_feedback");
            check!(
                Object::equals(
                    TestWithIsolate::i_isolate(self),
                    DirectHandle::from_handle(test_case.result),
                    return_val
                )
                .to_checked(),
                c"Object::Equals(i_isolate(), test_case.result, return_val).ToChecked()"
            );
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_BINARY_OP_TYPE_FEEDBACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_binary_op_type_feedback_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_BINARY_OP_TYPE_FEEDBACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterBinaryOpTypeFeedback".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 556), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterBinaryOpTypeFeedbackTest>(TestFactoryImpl::<InterpreterTestInterpreterBinaryOpTypeFeedbackTest>::new_interpreter_test_interpreter_binary_op_type_feedback_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
    pub op: TokenValue,
    pub arg1: LiteralForTest,
    pub arg2: LiteralForTest,
    pub result: Handle<Object>,
    pub feedback: i32,
}

impl InterpreterTestInterpreterBinaryOpTypeFeedbackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_BINARY_OP_TYPE_FEEDBACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBinaryOpTypeFeedbackTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterBinaryOpTypeFeedbackTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterBinaryOpTypeFeedbackTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterBinaryOpTypeFeedbackTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterBinaryOpTypeFeedbackTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterBinaryOpTypeFeedbackTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterBinaryOpTypeFeedbackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_BINARY_OP_TYPE_FEEDBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterBinaryOpTypeFeedbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterBinaryOpTypeFeedbackTestVtable {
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
pub struct InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest, base: InterpreterTest);

impl InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                TestWithIsolate::i_isolate(self).ast_string_constants(),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
            )
        );
        // ADD
        // SUB
        // BIT_OR
        // BIT_AND
        // SHL
        // SAR
        let test_cases: [InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation; 20] = [
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::from_i32(2),
                arg2: 42,
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(44),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::from_i32(2),
                arg2: Smi::MAX_VALUE,
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self).factory().new_heap_number_young(Smi::MAX_VALUE as f64 + 2.0),
                ),
                feedback: if V8_FLAGS.additive_safe_int_feedback.to_value() {
                    BinaryOperationFeedbackType::AdditiveSafeInteger
                } else {
                    BinaryOperationFeedbackType::Number
                } as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: 2,
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self).factory().new_heap_number_young(3.1415 + 2.0),
                ),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"2".p())),
                arg2: 2,
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self)
                        .factory()
                        .new_string_from_ascii_checked(c"22".p(), AllocationType::Young),
                ),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::from_i32(2),
                arg2: 42,
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(-40),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::from_i32(Smi::MIN_VALUE),
                arg2: 1,
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self).factory().new_heap_number_young(Smi::MIN_VALUE as f64 - 1.0),
                ),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: 2,
                result: Handle::from_handle(
                    TestWithIsolate::i_isolate(self).factory().new_heap_number_young(3.1415 - 2.0),
                ),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"2".p())),
                arg2: 2,
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::zero(),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::BitOr,
                arg1: LiteralForTest::from_i32(4),
                arg2: 1,
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(5),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::BitOr,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: 8,
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(11),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::BitOr,
                arg1: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"2".p())),
                arg2: 1,
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(3),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::BitAnd,
                arg1: LiteralForTest::from_i32(3),
                arg2: 1,
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(1),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::BitAnd,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: 2,
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(2),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::BitAnd,
                arg1: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"2".p())),
                arg2: 1,
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::zero(),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Shl,
                arg1: LiteralForTest::from_i32(3),
                arg2: 1,
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(6),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Shl,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: 2,
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(12),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Shl,
                arg1: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"2".p())),
                arg2: 1,
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(4),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sar,
                arg1: LiteralForTest::from_i32(3),
                arg2: 1,
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(1),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sar,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: 2,
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::zero(),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sar,
                arg1: LiteralForTest::new(ast_factory.get_one_byte_string_str(c"2".p())),
                arg2: 1,
                result: Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(1),
                    TestWithIsolate::i_isolate(self),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
        ];
        ast_factory.internalize(TestWithIsolate::i_isolate(self));
        for test_case in rt::each_in(test_cases.p()) {
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    self.zone(),
                    1,
                    1,
                    Ptr::null(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            let reg = Register::new(0);
            load_literal_for_test(builder, test_case.arg1.p());
            builder.store_accumulator_in_register(reg).load_literal(Smi::from_int(test_case.arg2));
            let bytecode_offset = builder.current_bytecode_size();
            builder.binary_operation(test_case.op, reg, FEEDBACK_IS_EMBEDDED).return_();
            let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
            rt::object!(
                tester = InterpreterTester::construct_with_bytecode(
                    TestWithIsolate::i_isolate(self),
                    bytecode_array,
                    MaybeHandle::new(),
                    FUNCTION_NAME.p().cast()
                )
            );
            rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
            let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
            let embedded_feedback = tester.get_embedded_feedback_binary_operation_feedback(
                test_case.op,
                bytecode_offset,
                /* feedback_value_offset= */ 2,
            );
            let _cmp = cmp_eq_impl_binary_operation_feedback_type(test_case.feedback, embedded_feedback);
            rt::check!(_cmp, v8_fatal, c"test_case.feedback == embedded_feedback");
            check!(
                Object::equals(
                    TestWithIsolate::i_isolate(self),
                    DirectHandle::from_handle(test_case.result),
                    return_val
                )
                .to_checked(),
                c"Object::Equals(i_isolate(), test_case.result, return_val).ToChecked()"
            );
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_BINARY_OP_SMI_TYPE_FEEDBACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_binary_op_smi_type_feedback_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_BINARY_OP_SMI_TYPE_FEEDBACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterBinaryOpSmiTypeFeedback".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 688)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 688), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 688), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest>(TestFactoryImpl::<InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest>::new_interpreter_test_interpreter_binary_op_smi_type_feedback_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
    pub op: TokenValue,
    pub arg1: LiteralForTest,
    pub arg2: i32,
    pub result: Handle<Object>,
    pub feedback: i32,
}

impl InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_BINARY_OP_SMI_TYPE_FEEDBACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest),
    pub setup:
        unsafe fn(*mut InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_BINARY_OP_SMI_TYPE_FEEDBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestVtable {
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
pub struct InterpreterTestInterpreterUnaryOpFeedbackTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterUnaryOpFeedbackTest, base: InterpreterTest);

impl InterpreterTestInterpreterUnaryOpFeedbackTest {
    pub unsafe fn test_body(&self) {
        let smi_one = Handle::<Smi>::with_object_smi(Smi::from_int(1), TestWithIsolate::i_isolate(self));
        let smi_max = Handle::<Smi>::with_object_smi(Smi::from_int(Smi::MAX_VALUE), TestWithIsolate::i_isolate(self));
        let smi_min = Handle::<Smi>::with_object_smi(Smi::from_int(Smi::MIN_VALUE), TestWithIsolate::i_isolate(self));
        let number = TestWithIsolate::i_isolate(self).factory().new_heap_number_young(2.1);
        let bigint = BigInt::from_number(TestWithIsolate::i_isolate(self), DirectHandle::from_handle_smi(smi_max))
            .to_handle_checked();
        let str_ =
            TestWithIsolate::i_isolate(self).factory().new_string_from_ascii_checked(c"42".p(), AllocationType::Young);
        // Testing ADD and BIT_NOT would require generalizing the test setup.
        let test_cases: [InterpreterTestInterpreterUnaryOpFeedbackTestTestBodyTestCase; 3] = [
            InterpreterTestInterpreterUnaryOpFeedbackTestTestBodyTestCase {
                op: TokenValue::Sub,
                smi_feedback_value: smi_one,
                smi_to_number_feedback_value: smi_min,
                number_feedback_value: number,
                bigint_feedback_value: bigint,
                any_feedback_value: Handle::from_handle(str_),
            },
            InterpreterTestInterpreterUnaryOpFeedbackTestTestBodyTestCase {
                op: TokenValue::Inc,
                smi_feedback_value: smi_one,
                smi_to_number_feedback_value: smi_max,
                number_feedback_value: number,
                bigint_feedback_value: bigint,
                any_feedback_value: Handle::from_handle(str_),
            },
            InterpreterTestInterpreterUnaryOpFeedbackTestTestBodyTestCase {
                op: TokenValue::Dec,
                smi_feedback_value: smi_one,
                smi_to_number_feedback_value: smi_min,
                number_feedback_value: number,
                bigint_feedback_value: bigint,
                any_feedback_value: Handle::from_handle(str_),
            },
        ];
        for test_case in rt::each_in(test_cases.p()) {
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    self.zone(),
                    6,
                    0,
                    Ptr::null(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            builder
                .load_accumulator_with_register(builder.parameter(0))
                .unary_operation(test_case.op, FEEDBACK_IS_EMBEDDED)
                .load_accumulator_with_register(builder.parameter(1))
                .unary_operation(test_case.op, FEEDBACK_IS_EMBEDDED)
                .load_accumulator_with_register(builder.parameter(2))
                .unary_operation(test_case.op, FEEDBACK_IS_EMBEDDED)
                .load_accumulator_with_register(builder.parameter(3))
                .unary_operation(test_case.op, FEEDBACK_IS_EMBEDDED)
                .load_accumulator_with_register(builder.parameter(4))
                .unary_operation(test_case.op, FEEDBACK_IS_EMBEDDED)
                .return_();
            let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
            // Walk the built bytecode array to recover the exact unary-op offsets;
            // the register optimizer may defer Ldar emissions so
            // `current_bytecode_size()` at build time doesn't always match the final
            // layout.
            rt::local!(unary_bytecode_offsets, [usize; 5]);
            let mut unary_bytecode_count: i32 = 0;
            {
                rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, 0));
                while !it.done() {
                    if Bytecodes::is_unary_op_with_embedded_feedback(it.current_bytecode()) {
                        check_lt!(unary_bytecode_count, 5, c"unary_bytecode_count < 5");
                        let v = unary_bytecode_count;
                        unary_bytecode_count = v.wrapping_add(1);
                        *unary_bytecode_offsets.cast::<usize>().offset(v as isize).m() = it.current_offset() as usize;
                    }
                    it.advance();
                }
            }
            check_eq!(unary_bytecode_count, 5, c"unary_bytecode_count == 5");
            rt::object!(
                tester = InterpreterTester::construct_with_bytecode(
                    TestWithIsolate::i_isolate(self),
                    bytecode_array,
                    MaybeHandle::new(),
                    FUNCTION_NAME.p().cast()
                )
            );
            rt::local!(InterpreterCallableUndefinedReceiverObjectHandleObjectHandle, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiverObjectHandleObjectHandle, 5>());
            callable
                .call(
                    Handle::from_handle_smi(test_case.smi_feedback_value),
                    Handle::from_handle_smi(test_case.smi_to_number_feedback_value),
                    Handle::from_handle(test_case.number_feedback_value),
                    Handle::from_handle(test_case.bigint_feedback_value),
                    test_case.any_feedback_value,
                )
                .to_handle_checked_2();
            let feedback0 = tester.get_embedded_feedback_binary_operation_feedback(
                test_case.op,
                unary_bytecode_offsets[0],
                /* feedback_value_offset= */ 1,
            );
            let _cmp = matches!(feedback0, BinaryOperationFeedbackType::SignedSmall);
            rt::check!(_cmp, v8_fatal, c"BinaryOperationFeedback::kSignedSmall == feedback0");
            let feedback1 = tester.get_embedded_feedback_binary_operation_feedback(
                test_case.op,
                unary_bytecode_offsets[1],
                /* feedback_value_offset= */ 1,
            );
            let _cmp = matches!(feedback1, BinaryOperationFeedbackType::Number);
            rt::check!(_cmp, v8_fatal, c"BinaryOperationFeedback::kNumber == feedback1");
            let feedback2 = tester.get_embedded_feedback_binary_operation_feedback(
                test_case.op,
                unary_bytecode_offsets[2],
                /* feedback_value_offset= */ 1,
            );
            let _cmp = matches!(feedback2, BinaryOperationFeedbackType::Number);
            rt::check!(_cmp, v8_fatal, c"BinaryOperationFeedback::kNumber == feedback2");
            let feedback3 = tester.get_embedded_feedback_binary_operation_feedback(
                test_case.op,
                unary_bytecode_offsets[3],
                /* feedback_value_offset= */ 1,
            );
            let _cmp = matches!(feedback3, BinaryOperationFeedbackType::BigInt);
            rt::check!(_cmp, v8_fatal, c"BinaryOperationFeedback::kBigInt == feedback3");
            let feedback4 = tester.get_embedded_feedback_binary_operation_feedback(
                test_case.op,
                unary_bytecode_offsets[4],
                /* feedback_value_offset= */ 1,
            );
            let _cmp = matches!(feedback4, BinaryOperationFeedbackType::Any);
            rt::check!(_cmp, v8_fatal, c"BinaryOperationFeedback::kAny == feedback4");
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_UNARY_OP_FEEDBACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_unary_op_feedback_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_UNARY_OP_FEEDBACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterUnaryOpFeedback".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 793)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 793), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 793), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterUnaryOpFeedbackTest>(TestFactoryImpl::<InterpreterTestInterpreterUnaryOpFeedbackTest>::new_interpreter_test_interpreter_unary_op_feedback_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterUnaryOpFeedbackTestTestBodyTestCase {
    pub op: TokenValue,
    pub smi_feedback_value: Handle<Smi>,
    pub smi_to_number_feedback_value: Handle<Smi>,
    pub number_feedback_value: Handle_2<HeapNumber>,
    pub bigint_feedback_value: Handle_2<BigInt>,
    pub any_feedback_value: Handle<Object>,
}

impl InterpreterTestInterpreterUnaryOpFeedbackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_UNARY_OP_FEEDBACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterUnaryOpFeedbackTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterUnaryOpFeedbackTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterUnaryOpFeedbackTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterUnaryOpFeedbackTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterUnaryOpFeedbackTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterUnaryOpFeedbackTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterUnaryOpFeedbackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_UNARY_OP_FEEDBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterUnaryOpFeedbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterUnaryOpFeedbackTestVtable {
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
pub struct InterpreterTestInterpreterBitwiseTypeFeedbackTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterBitwiseTypeFeedbackTest, base: InterpreterTest);

impl InterpreterTestInterpreterBitwiseTypeFeedbackTest {
    pub unsafe fn test_body(&self) {
        for op in rt::values_in(BITWISE_BINARY_OPERATORS.p()) {
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    self.zone(),
                    5,
                    0,
                    Ptr::null(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            builder
                .load_accumulator_with_register(builder.parameter(0))
                .binary_operation(op, builder.parameter(1), FEEDBACK_IS_EMBEDDED)
                .binary_operation(op, builder.parameter(2), FEEDBACK_IS_EMBEDDED)
                .binary_operation(op, builder.parameter(3), FEEDBACK_IS_EMBEDDED)
                .return_();
            let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
            // Walk the built bytecode array to recover the exact binop offsets; the
            // register optimizer may defer Ldar emissions so `current_bytecode_size()`
            // at build time doesn't always match the final layout.
            let mut offsets = rt::room!([usize; 3]);
            let mut found: i32 = 0;
            {
                rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, 0));
                while !it.done() {
                    if Bytecodes::is_binary_op_with_embedded_feedback(it.current_bytecode()) {
                        check_lt!(found, 3, c"found < 3");
                        let v = found;
                        found = v.wrapping_add(1);
                        *offsets.p().cast::<usize>().offset(v as isize).m() = it.current_offset() as usize;
                    }
                    it.advance();
                }
            }
            check_eq!(found, 3, c"found == 3");
            rt::object!(
                tester = InterpreterTester::construct_with_bytecode(
                    TestWithIsolate::i_isolate(self),
                    bytecode_array,
                    MaybeHandle::new(),
                    FUNCTION_NAME.p().cast()
                )
            );
            rt::local!(InterpreterCallableUndefinedReceiverObjectHandleObjectHandle_2, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiverObjectHandleObjectHandle_2, 4>());
            let arg1 = Handle::<Smi>::with_object_smi(Smi::from_int(2), TestWithIsolate::i_isolate(self));
            let arg2 = Handle::<Smi>::with_object_smi(Smi::from_int(2), TestWithIsolate::i_isolate(self));
            let arg3 = TestWithIsolate::i_isolate(self).factory().new_heap_number_young(2.2);
            let arg4 = TestWithIsolate::i_isolate(self)
                .factory()
                .new_string_from_ascii_checked(c"2".p(), AllocationType::Young);
            callable
                .call(
                    Handle::from_handle_smi(arg1),
                    Handle::from_handle_smi(arg2),
                    Handle::from_handle(arg3),
                    Handle::from_handle(arg4),
                )
                .to_handle_checked_2();
            let feedback0 = tester
                .get_embedded_feedback_binary_operation_feedback(op, offsets[0], /* feedback_value_offset= */ 2);
            let _cmp = matches!(feedback0, BinaryOperationFeedbackType::SignedSmall);
            rt::check!(_cmp, v8_fatal, c"BinaryOperationFeedback::kSignedSmall == feedback0");
            let feedback1 = tester
                .get_embedded_feedback_binary_operation_feedback(op, offsets[1], /* feedback_value_offset= */ 2);
            let _cmp = matches!(feedback1, BinaryOperationFeedbackType::Number);
            rt::check!(_cmp, v8_fatal, c"BinaryOperationFeedback::kNumber == feedback1");
            let feedback2 = tester
                .get_embedded_feedback_binary_operation_feedback(op, offsets[2], /* feedback_value_offset= */ 2);
            let _cmp = matches!(feedback2, BinaryOperationFeedbackType::Any);
            rt::check!(_cmp, v8_fatal, c"BinaryOperationFeedback::kAny == feedback2");
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_BITWISE_TYPE_FEEDBACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_bitwise_type_feedback_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_BITWISE_TYPE_FEEDBACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterBitwiseTypeFeedback".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 879)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 879), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 879), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterBitwiseTypeFeedbackTest>(TestFactoryImpl::<InterpreterTestInterpreterBitwiseTypeFeedbackTest>::new_interpreter_test_interpreter_bitwise_type_feedback_test())).0).release().cast())
    };
}

pub static BITWISE_BINARY_OPERATORS: rt::Const<[TokenValue; 6]> = rt::Const::new([
    TokenValue::BitOr,
    TokenValue::BitXor,
    TokenValue::BitAnd,
    TokenValue::Shl,
    TokenValue::Shr,
    TokenValue::Sar,
]);

impl InterpreterTestInterpreterBitwiseTypeFeedbackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_BITWISE_TYPE_FEEDBACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBitwiseTypeFeedbackTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterBitwiseTypeFeedbackTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterBitwiseTypeFeedbackTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterBitwiseTypeFeedbackTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterBitwiseTypeFeedbackTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterBitwiseTypeFeedbackTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterBitwiseTypeFeedbackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_BITWISE_TYPE_FEEDBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterBitwiseTypeFeedbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterBitwiseTypeFeedbackTestVtable {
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
pub struct InterpreterTestInterpreterParameter1AssignTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterParameter1AssignTest, base: InterpreterTest);

impl InterpreterTestInterpreterParameter1AssignTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                0,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        builder
            .load_literal(Smi::from_int(5))
            .store_accumulator_in_register(builder.receiver())
            .load_accumulator_with_register(builder.receiver())
            .return_();
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(self),
                bytecode_array,
                MaybeHandle::new(),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableWithReceiver, mut callable = tester.get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>());
        let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
            callable
                .call(DirectHandle::from_direct_handle_smi(DirectHandle::<Smi, Handle<Smi>>::with_object_smi(
                    Smi::from_int(3),
                    TestWithIsolate::i_isolate(self),
                )))
                .to_handle_checked_2(),
        );
        let _cmp = cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(5));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(5)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_PARAMETER1_ASSIGN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_parameter1_assign_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_PARAMETER1_ASSIGN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterParameter1Assign".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 935)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 935), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 935), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterParameter1AssignTest>(TestFactoryImpl::<InterpreterTestInterpreterParameter1AssignTest>::new_interpreter_test_interpreter_parameter1_assign_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterParameter1AssignTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_PARAMETER1_ASSIGN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterParameter1AssignTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterParameter1AssignTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterParameter1AssignTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterParameter1AssignTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterParameter1AssignTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterParameter1AssignTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterParameter1AssignTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_PARAMETER1_ASSIGN_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterParameter1AssignTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterParameter1AssignTestVtable {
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
pub struct InterpreterTestInterpreterLoadGlobalTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLoadGlobalTest, base: InterpreterTest);

impl InterpreterTestInterpreterLoadGlobalTest {
    pub unsafe fn test_body(&self) {
        // Test loading a global.
        let mut source = rt::room!(string);
        {
            rt::object!(string, t = InterpreterTester::function_name());
            rt::object!(string, t_2 = add_str(c"var global = 321;\nfunction ".p(), t));
            add_string(source.p(), t_2, c"() {\n  return global;\n}".p());
        }
        let _source = rt::guard(source.p());
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(self),
                source.c_str(),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
        let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
        let _cmp =
            cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(321));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(321)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_GLOBAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_global_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_GLOBAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLoadGlobal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 953)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 953), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 953), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLoadGlobalTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadGlobalTest>::new_interpreter_test_interpreter_load_global_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLoadGlobalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_GLOBAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadGlobalTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLoadGlobalTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLoadGlobalTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLoadGlobalTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLoadGlobalTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLoadGlobalTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLoadGlobalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_GLOBAL_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLoadGlobalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLoadGlobalTestVtable {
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
pub struct InterpreterTestInterpreterStoreGlobalTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterStoreGlobalTest, base: InterpreterTest);

impl InterpreterTestInterpreterStoreGlobalTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        // Test storing to a global.
        let mut source = rt::room!(string);
        {
            rt::object!(string, t = InterpreterTester::function_name());
            rt::object!(string, t_2 = add_str(c"var global = 321;\nfunction ".p(), t));
            add_string(source.p(), t_2, c"() {\n  global = 999;\n}".p());
        }
        let _source = rt::guard(source.p());
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(self),
                source.c_str(),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
        callable.call().to_handle_checked_2();
        let name = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"global")));
        let global_obj = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle_js_global_object(TestWithIsolate::i_isolate(self).global_object()),
                DirectHandle::from_direct_handle(name),
            )
            .to_handle_checked_2(),
        );
        let _cmp =
            cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(global_obj.deref_object()), Smi::from_int(999));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*global_obj) == Smi::FromInt(999)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_STORE_GLOBAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_store_global_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_STORE_GLOBAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterStoreGlobal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 969)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 969), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 969), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterStoreGlobalTest>(TestFactoryImpl::<InterpreterTestInterpreterStoreGlobalTest>::new_interpreter_test_interpreter_store_global_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterStoreGlobalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_STORE_GLOBAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterStoreGlobalTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterStoreGlobalTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterStoreGlobalTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterStoreGlobalTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterStoreGlobalTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterStoreGlobalTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterStoreGlobalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_STORE_GLOBAL_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterStoreGlobalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterStoreGlobalTestVtable {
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
pub struct InterpreterTestInterpreterCallGlobalTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterCallGlobalTest, base: InterpreterTest);

impl InterpreterTestInterpreterCallGlobalTest {
    pub unsafe fn test_body(&self) {
        // Test calling a global function.
        let mut source = rt::room!(string);
        {
            rt::object!(string, t = InterpreterTester::function_name());
            rt::object!(string, t_2 = add_str(c"function g_add(a, b) { return a + b; }\nfunction ".p(), t));
            add_string(source.p(), t_2, c"() {\n  return g_add(5, 10);\n}".p());
        }
        let _source = rt::guard(source.p());
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(self),
                source.c_str(),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
        let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
        let _cmp = cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(15));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(15)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CALL_GLOBAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_call_global_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CALL_GLOBAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterCallGlobal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 991)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 991), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 991), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterCallGlobalTest>(TestFactoryImpl::<InterpreterTestInterpreterCallGlobalTest>::new_interpreter_test_interpreter_call_global_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterCallGlobalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CALL_GLOBAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCallGlobalTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterCallGlobalTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterCallGlobalTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterCallGlobalTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterCallGlobalTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterCallGlobalTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterCallGlobalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CALL_GLOBAL_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterCallGlobalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterCallGlobalTestVtable {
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
pub struct InterpreterTestInterpreterLoadUnallocatedTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLoadUnallocatedTest, base: InterpreterTest);

impl InterpreterTestInterpreterLoadUnallocatedTest {
    pub unsafe fn test_body(&self) {
        // Test loading an unallocated global.
        let mut source = rt::room!(string);
        {
            rt::object!(string, t = InterpreterTester::function_name());
            rt::object!(string, t_2 = add_str(c"unallocated = 123;\nfunction ".p(), t));
            add_string(source.p(), t_2, c"() {\n  return unallocated;\n}".p());
        }
        let _source = rt::guard(source.p());
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(self),
                source.c_str(),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
        let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
        let _cmp =
            cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(123));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(123)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_UNALLOCATED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_unallocated_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_UNALLOCATED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLoadUnallocated".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1007)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1007), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1007), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLoadUnallocatedTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadUnallocatedTest>::new_interpreter_test_interpreter_load_unallocated_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLoadUnallocatedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_UNALLOCATED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadUnallocatedTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLoadUnallocatedTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLoadUnallocatedTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLoadUnallocatedTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLoadUnallocatedTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLoadUnallocatedTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLoadUnallocatedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_UNALLOCATED_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLoadUnallocatedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLoadUnallocatedTestVtable {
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
pub struct InterpreterTestInterpreterStoreUnallocatedTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterStoreUnallocatedTest, base: InterpreterTest);

impl InterpreterTestInterpreterStoreUnallocatedTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        // Test storing to an unallocated global.
        let mut source = rt::room!(string);
        {
            rt::object!(string, t = InterpreterTester::function_name());
            rt::object!(string, t_2 = add_str(c"unallocated = 321;\nfunction ".p(), t));
            add_string(source.p(), t_2, c"() {\n  unallocated = 999;\n}".p());
        }
        let _source = rt::guard(source.p());
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(self),
                source.c_str(),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
        callable.call().to_handle_checked_2();
        let name =
            <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"unallocated")));
        let global_obj = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle_js_global_object(TestWithIsolate::i_isolate(self).global_object()),
                DirectHandle::from_direct_handle(name),
            )
            .to_handle_checked_2(),
        );
        let _cmp =
            cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(global_obj.deref_object()), Smi::from_int(999));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*global_obj) == Smi::FromInt(999)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_STORE_UNALLOCATED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_store_unallocated_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_STORE_UNALLOCATED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterStoreUnallocated".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1023)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1023), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1023), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterStoreUnallocatedTest>(TestFactoryImpl::<InterpreterTestInterpreterStoreUnallocatedTest>::new_interpreter_test_interpreter_store_unallocated_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterStoreUnallocatedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_STORE_UNALLOCATED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterStoreUnallocatedTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterStoreUnallocatedTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterStoreUnallocatedTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterStoreUnallocatedTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterStoreUnallocatedTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterStoreUnallocatedTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterStoreUnallocatedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_STORE_UNALLOCATED_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterStoreUnallocatedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterStoreUnallocatedTestVtable {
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
pub struct InterpreterTestInterpreterLoadNamedPropertyTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLoadNamedPropertyTest, base: InterpreterTest);

impl InterpreterTestInterpreterLoadNamedPropertyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                TestWithIsolate::i_isolate(self).ast_string_constants(),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
            )
        );
        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
        let slot = feedback_spec.add_load_ic_slot();
        let metadata = FeedbackMetadata::make_isolate(TestWithIsolate::i_isolate(self), feedback_spec);
        let name = ast_factory.get_one_byte_string_str(c"val".p());
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                0,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        builder.load_named_property(builder.receiver(), name, get_index(slot)).return_();
        ast_factory.internalize(TestWithIsolate::i_isolate(self));
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(self),
                bytecode_array,
                MaybeHandle::from_handle(metadata),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableWithReceiver, mut callable = tester.get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>());
        let object =
            DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(c"({ val : 123 })".p()));
        // Test IC miss.
        let mut return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
            callable.call(DirectHandle::from_direct_handle_js_any(object)).to_handle_checked_2(),
        );
        let _cmp =
            cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(123));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(123)");
        // Test transition to monomorphic IC.
        return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
            callable.call(DirectHandle::from_direct_handle_js_any(object)).to_handle_checked_2(),
        );
        let _cmp =
            cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(123));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(123)");
        // Test transition to polymorphic IC.
        let object2 = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(
            c"({ val : 456, other : 123 })".p(),
        ));
        return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
            callable.call(DirectHandle::from_direct_handle_js_any(object2)).to_handle_checked_2(),
        );
        let _cmp =
            cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(456));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(456)");
        // Test transition to megamorphic IC.
        let object3 = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(
            c"({ val : 789, val2 : 123 })".p(),
        ));
        callable.call(DirectHandle::from_direct_handle_js_any(object3)).to_handle_checked_2();
        let object4 = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(
            c"({ val : 789, val3 : 123 })".p(),
        ));
        callable.call(DirectHandle::from_direct_handle_js_any(object4)).to_handle_checked_2();
        let object5 = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(
            c"({ val : 789, val4 : 123 })".p(),
        ));
        return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
            callable.call(DirectHandle::from_direct_handle_js_any(object5)).to_handle_checked_2(),
        );
        let _cmp =
            cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(789));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(789)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_NAMED_PROPERTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_named_property_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_NAMED_PROPERTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLoadNamedProperty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1045)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1045), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1045), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLoadNamedPropertyTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadNamedPropertyTest>::new_interpreter_test_interpreter_load_named_property_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLoadNamedPropertyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_NAMED_PROPERTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadNamedPropertyTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLoadNamedPropertyTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLoadNamedPropertyTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLoadNamedPropertyTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLoadNamedPropertyTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLoadNamedPropertyTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLoadNamedPropertyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_NAMED_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLoadNamedPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLoadNamedPropertyTestVtable {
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
pub struct InterpreterTestInterpreterLoadKeyedPropertyTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLoadKeyedPropertyTest, base: InterpreterTest);

impl InterpreterTestInterpreterLoadKeyedPropertyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                TestWithIsolate::i_isolate(self).ast_string_constants(),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
            )
        );
        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
        let slot = feedback_spec.add_keyed_load_ic_slot();
        let metadata = FeedbackMetadata::make_isolate(TestWithIsolate::i_isolate(self), feedback_spec);
        let key = ast_factory.get_one_byte_string_str(c"key".p());
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                1,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        builder.load_literal_ast_raw_string(key).load_keyed_property(builder.receiver(), get_index(slot)).return_();
        ast_factory.internalize(TestWithIsolate::i_isolate(self));
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(self),
                bytecode_array,
                MaybeHandle::from_handle(metadata),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableWithReceiver, mut callable = tester.get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>());
        let object =
            DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(c"({ key : 123 })".p()));
        // Test IC miss.
        let mut return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
            callable.call(DirectHandle::from_direct_handle_js_any(object)).to_handle_checked_2(),
        );
        let _cmp =
            cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(123));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(123)");
        // Test transition to monomorphic IC.
        return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
            callable.call(DirectHandle::from_direct_handle_js_any(object)).to_handle_checked_2(),
        );
        let _cmp =
            cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(123));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(123)");
        // Test transition to megamorphic IC.
        let object3 = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(
            c"({ key : 789, val2 : 123 })".p(),
        ));
        return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
            callable.call(DirectHandle::from_direct_handle_js_any(object3)).to_handle_checked_2(),
        );
        let _cmp =
            cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(789));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(789)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_KEYED_PROPERTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_keyed_property_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_KEYED_PROPERTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLoadKeyedProperty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1094)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1094), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1094), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLoadKeyedPropertyTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadKeyedPropertyTest>::new_interpreter_test_interpreter_load_keyed_property_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLoadKeyedPropertyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_KEYED_PROPERTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadKeyedPropertyTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLoadKeyedPropertyTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLoadKeyedPropertyTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLoadKeyedPropertyTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLoadKeyedPropertyTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLoadKeyedPropertyTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLoadKeyedPropertyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_KEYED_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLoadKeyedPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLoadKeyedPropertyTestVtable {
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
pub struct InterpreterTestInterpreterSetNamedPropertyTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterSetNamedPropertyTest, base: InterpreterTest);

impl InterpreterTestInterpreterSetNamedPropertyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                TestWithIsolate::i_isolate(self).ast_string_constants(),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
            )
        );
        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
        let slot = feedback_spec.add_store_ic_slot(LanguageMode::Strict);
        let metadata = FeedbackMetadata::make_isolate(TestWithIsolate::i_isolate(self), feedback_spec);
        let name = ast_factory.get_one_byte_string_str(c"val".p());
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                0,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        builder
            .load_literal(Smi::from_int(999))
            .set_named_property_ast_raw_string(builder.receiver(), name, get_index(slot), LanguageMode::Strict)
            .return_();
        ast_factory.internalize(TestWithIsolate::i_isolate(self));
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(self),
                bytecode_array,
                MaybeHandle::from_handle(metadata),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableWithReceiver, mut callable = tester.get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>());
        let object =
            DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(c"({ val : 123 })".p()));
        // Test IC miss.
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        callable.call(DirectHandle::from_direct_handle_js_any(object)).to_handle_checked_2();
        check!(
            Runtime::get_object_property(
                TestWithIsolate::i_isolate(self),
                object,
                DirectHandle::from_handle_internalized_string(name.string()),
                DirectHandle::new(),
                Ptr::null()
            )
            .to_handle_direct_handle_ptr(result.p()),
            c"Runtime::GetObjectProperty(i_isolate(), object, name->string()) .ToHandle(&result)"
        );
        let _cmp = cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(result.deref_object()), Smi::from_int(999));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*result) == Smi::FromInt(999)");
        // Test transition to monomorphic IC.
        callable.call(DirectHandle::from_direct_handle_js_any(object)).to_handle_checked_2();
        check!(
            Runtime::get_object_property(
                TestWithIsolate::i_isolate(self),
                object,
                DirectHandle::from_handle_internalized_string(name.string()),
                DirectHandle::new(),
                Ptr::null()
            )
            .to_handle_direct_handle_ptr(result.p()),
            c"Runtime::GetObjectProperty(i_isolate(), object, name->string()) .ToHandle(&result)"
        );
        let _cmp = cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(result.deref_object()), Smi::from_int(999));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*result) == Smi::FromInt(999)");
        // Test transition to polymorphic IC.
        let object2 = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(
            c"({ val : 456, other : 123 })".p(),
        ));
        callable.call(DirectHandle::from_direct_handle_js_any(object2)).to_handle_checked_2();
        check!(
            Runtime::get_object_property(
                TestWithIsolate::i_isolate(self),
                object2,
                DirectHandle::from_handle_internalized_string(name.string()),
                DirectHandle::new(),
                Ptr::null()
            )
            .to_handle_direct_handle_ptr(result.p()),
            c"Runtime::GetObjectProperty(i_isolate(), object2, name->string()) .ToHandle(&result)"
        );
        let _cmp = cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(result.deref_object()), Smi::from_int(999));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*result) == Smi::FromInt(999)");
        // Test transition to megamorphic IC.
        let object3 = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(
            c"({ val : 789, val2 : 123 })".p(),
        ));
        callable.call(DirectHandle::from_direct_handle_js_any(object3)).to_handle_checked_2();
        let object4 = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(
            c"({ val : 789, val3 : 123 })".p(),
        ));
        callable.call(DirectHandle::from_direct_handle_js_any(object4)).to_handle_checked_2();
        let object5 = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(
            c"({ val : 789, val4 : 123 })".p(),
        ));
        callable.call(DirectHandle::from_direct_handle_js_any(object5)).to_handle_checked_2();
        check!(
            Runtime::get_object_property(
                TestWithIsolate::i_isolate(self),
                object5,
                DirectHandle::from_handle_internalized_string(name.string()),
                DirectHandle::new(),
                Ptr::null()
            )
            .to_handle_direct_handle_ptr(result.p()),
            c"Runtime::GetObjectProperty(i_isolate(), object5, name->string()) .ToHandle(&result)"
        );
        let _cmp = cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(result.deref_object()), Smi::from_int(999));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*result) == Smi::FromInt(999)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_SET_NAMED_PROPERTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_set_named_property_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_SET_NAMED_PROPERTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterSetNamedProperty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1133)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1133), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1133), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterSetNamedPropertyTest>(TestFactoryImpl::<InterpreterTestInterpreterSetNamedPropertyTest>::new_interpreter_test_interpreter_set_named_property_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterSetNamedPropertyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_SET_NAMED_PROPERTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterSetNamedPropertyTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterSetNamedPropertyTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterSetNamedPropertyTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterSetNamedPropertyTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterSetNamedPropertyTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterSetNamedPropertyTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterSetNamedPropertyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_SET_NAMED_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterSetNamedPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterSetNamedPropertyTestVtable {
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
pub struct InterpreterTestInterpreterSetKeyedPropertyTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterSetKeyedPropertyTest, base: InterpreterTest);

impl InterpreterTestInterpreterSetKeyedPropertyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                TestWithIsolate::i_isolate(self).ast_string_constants(),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
            )
        );
        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
        let slot = feedback_spec.add_keyed_store_ic_slot(LanguageMode::Sloppy);
        let metadata = FeedbackMetadata::make_isolate(TestWithIsolate::i_isolate(self), feedback_spec);
        let name = ast_factory.get_one_byte_string_str(c"val".p());
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                1,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        builder
            .load_literal_ast_raw_string(name)
            .store_accumulator_in_register(Register::new(0))
            .load_literal(Smi::from_int(999))
            .set_keyed_property(builder.receiver(), Register::new(0), get_index(slot), LanguageMode::Sloppy)
            .return_();
        ast_factory.internalize(TestWithIsolate::i_isolate(self));
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(self),
                bytecode_array,
                MaybeHandle::from_handle(metadata),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableWithReceiver, mut callable = tester.get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>());
        let object =
            DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(c"({ val : 123 })".p()));
        // Test IC miss.
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        callable.call(DirectHandle::from_direct_handle_js_any(object)).to_handle_checked_2();
        check!(
            Runtime::get_object_property(
                TestWithIsolate::i_isolate(self),
                object,
                DirectHandle::from_handle_internalized_string(name.string()),
                DirectHandle::new(),
                Ptr::null()
            )
            .to_handle_direct_handle_ptr(result.p()),
            c"Runtime::GetObjectProperty(i_isolate(), object, name->string()) .ToHandle(&result)"
        );
        let _cmp = cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(result.deref_object()), Smi::from_int(999));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*result) == Smi::FromInt(999)");
        // Test transition to monomorphic IC.
        callable.call(DirectHandle::from_direct_handle_js_any(object)).to_handle_checked_2();
        check!(
            Runtime::get_object_property(
                TestWithIsolate::i_isolate(self),
                object,
                DirectHandle::from_handle_internalized_string(name.string()),
                DirectHandle::new(),
                Ptr::null()
            )
            .to_handle_direct_handle_ptr(result.p()),
            c"Runtime::GetObjectProperty(i_isolate(), object, name->string()) .ToHandle(&result)"
        );
        let _cmp = cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(result.deref_object()), Smi::from_int(999));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*result) == Smi::FromInt(999)");
        // Test transition to megamorphic IC.
        let object2 = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(
            c"({ val : 456, other : 123 })".p(),
        ));
        callable.call(DirectHandle::from_direct_handle_js_any(object2)).to_handle_checked_2();
        check!(
            Runtime::get_object_property(
                TestWithIsolate::i_isolate(self),
                object2,
                DirectHandle::from_handle_internalized_string(name.string()),
                DirectHandle::new(),
                Ptr::null()
            )
            .to_handle_direct_handle_ptr(result.p()),
            c"Runtime::GetObjectProperty(i_isolate(), object2, name->string()) .ToHandle(&result)"
        );
        let _cmp = cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(result.deref_object()), Smi::from_int(999));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*result) == Smi::FromInt(999)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_SET_KEYED_PROPERTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_set_keyed_property_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_SET_KEYED_PROPERTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterSetKeyedProperty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1193)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1193), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1193), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterSetKeyedPropertyTest>(TestFactoryImpl::<InterpreterTestInterpreterSetKeyedPropertyTest>::new_interpreter_test_interpreter_set_keyed_property_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterSetKeyedPropertyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_SET_KEYED_PROPERTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterSetKeyedPropertyTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterSetKeyedPropertyTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterSetKeyedPropertyTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterSetKeyedPropertyTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterSetKeyedPropertyTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterSetKeyedPropertyTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterSetKeyedPropertyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_SET_KEYED_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterSetKeyedPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterSetKeyedPropertyTestVtable {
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
pub struct InterpreterTestInterpreterCallTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterCallTest, base: InterpreterTest);

impl InterpreterTestInterpreterCallTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
        let slot = feedback_spec.add_load_ic_slot();
        let call_slot = feedback_spec.add_call_ic_slot();
        let metadata = FeedbackMetadata::make_isolate(TestWithIsolate::i_isolate(self), feedback_spec);
        let slot_index = get_index(slot);
        let call_slot_index = get_index(call_slot);
        // Check with no args.
        {
            rt::object!(
                ast_factory = AstValueFactory::construct(
                    self.zone(),
                    TestWithIsolate::i_isolate(self).ast_string_constants(),
                    HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
                )
            );
            let name = ast_factory.get_one_byte_string_str(c"func".p());
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    self.zone(),
                    1,
                    1,
                    feedback_spec,
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            let reg = builder.register_allocator_mut().new_register();
            let args = builder.register_allocator_mut().new_register_list(1);
            builder
                .load_named_property(builder.receiver(), name, slot_index)
                .store_accumulator_in_register(reg)
                .move_register(builder.receiver(), args.index(0));
            builder.call_property(reg, args, call_slot_index);
            builder.return_();
            ast_factory.internalize(TestWithIsolate::i_isolate(self));
            let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
            rt::object!(
                tester = InterpreterTester::construct_with_bytecode(
                    TestWithIsolate::i_isolate(self),
                    bytecode_array,
                    MaybeHandle::from_handle(metadata),
                    FUNCTION_NAME.p().cast()
                )
            );
            rt::local!(InterpreterCallableWithReceiver, mut callable = tester.get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>());
            let object = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(
                c"new (function Obj() { this.func = function() { return 0x265; }})()".p(),
            ));
            let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
                callable.call(DirectHandle::from_direct_handle_js_any(object)).to_handle_checked_2(),
            );
            let _cmp =
                cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(0x265));
            rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(0x265)");
        }
        // Check that receiver is passed properly.
        {
            rt::object!(
                ast_factory = AstValueFactory::construct(
                    self.zone(),
                    TestWithIsolate::i_isolate(self).ast_string_constants(),
                    HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
                )
            );
            let name = ast_factory.get_one_byte_string_str(c"func".p());
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    self.zone(),
                    1,
                    1,
                    feedback_spec,
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            let reg = builder.register_allocator_mut().new_register();
            let args = builder.register_allocator_mut().new_register_list(1);
            builder
                .load_named_property(builder.receiver(), name, slot_index)
                .store_accumulator_in_register(reg)
                .move_register(builder.receiver(), args.index(0));
            builder.call_property(reg, args, call_slot_index);
            builder.return_();
            ast_factory.internalize(TestWithIsolate::i_isolate(self));
            let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
            rt::object!(
                tester = InterpreterTester::construct_with_bytecode(
                    TestWithIsolate::i_isolate(self),
                    bytecode_array,
                    MaybeHandle::from_handle(metadata),
                    FUNCTION_NAME.p().cast()
                )
            );
            rt::local!(InterpreterCallableWithReceiver, mut callable = tester.get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>());
            let object = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(
                c"new (function Obj() {  this.val = 1234;  this.func = function() { return this.val; };})()".p(),
            ));
            let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
                callable.call(DirectHandle::from_direct_handle_js_any(object)).to_handle_checked_2(),
            );
            let _cmp =
                cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(1234));
            rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(1234)");
        }
        // Check with two parameters (+ receiver).
        {
            rt::object!(
                ast_factory = AstValueFactory::construct(
                    self.zone(),
                    TestWithIsolate::i_isolate(self).ast_string_constants(),
                    HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
                )
            );
            let name = ast_factory.get_one_byte_string_str(c"func".p());
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    self.zone(),
                    1,
                    4,
                    feedback_spec,
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            let reg = builder.register_allocator_mut().new_register();
            let args = builder.register_allocator_mut().new_register_list(3);
            builder
                .load_named_property(builder.receiver(), name, slot_index)
                .store_accumulator_in_register(reg)
                .load_accumulator_with_register(builder.receiver())
                .store_accumulator_in_register(args.index(0))
                .load_literal(Smi::from_int(51))
                .store_accumulator_in_register(args.index(1))
                .load_literal(Smi::from_int(11))
                .store_accumulator_in_register(args.index(2));
            builder.call_property(reg, args, call_slot_index);
            builder.return_();
            ast_factory.internalize(TestWithIsolate::i_isolate(self));
            let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
            rt::object!(
                tester = InterpreterTester::construct_with_bytecode(
                    TestWithIsolate::i_isolate(self),
                    bytecode_array,
                    MaybeHandle::from_handle(metadata),
                    FUNCTION_NAME.p().cast()
                )
            );
            rt::local!(InterpreterCallableWithReceiver, mut callable = tester.get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>());
            let object = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(
                c"new (function Obj() {   this.func = function(a, b) { return a - b; }})()".p(),
            ));
            let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
                callable.call(DirectHandle::from_direct_handle_js_any(object)).to_handle_checked_2(),
            );
            check!(
                Object::same_value(return_val.deref_object(), TaggedObject::from_tagged_impl(Smi::from_int(40).base)),
                c"Object::SameValue(*return_val, Smi::FromInt(40))"
            );
        }
        // Check with 10 parameters (+ receiver).
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                TestWithIsolate::i_isolate(self).ast_string_constants(),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
            )
        );
        let name = ast_factory.get_one_byte_string_str(c"func".p());
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                12,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let reg = builder.register_allocator_mut().new_register();
        let args = builder.register_allocator_mut().new_register_list(11);
        builder
            .load_named_property(builder.receiver(), name, slot_index)
            .store_accumulator_in_register(reg)
            .load_accumulator_with_register(builder.receiver())
            .store_accumulator_in_register(args.index(0))
            .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(c"a".p()))
            .store_accumulator_in_register(args.index(1))
            .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(c"b".p()))
            .store_accumulator_in_register(args.index(2))
            .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(c"c".p()))
            .store_accumulator_in_register(args.index(3))
            .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(c"d".p()))
            .store_accumulator_in_register(args.index(4))
            .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(c"e".p()))
            .store_accumulator_in_register(args.index(5))
            .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(c"f".p()))
            .store_accumulator_in_register(args.index(6))
            .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(c"g".p()))
            .store_accumulator_in_register(args.index(7))
            .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(c"h".p()))
            .store_accumulator_in_register(args.index(8))
            .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(c"i".p()))
            .store_accumulator_in_register(args.index(9))
            .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(c"j".p()))
            .store_accumulator_in_register(args.index(10));
        builder.call_property(reg, args, call_slot_index);
        builder.return_();
        ast_factory.internalize(TestWithIsolate::i_isolate(self));
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(self),
                bytecode_array,
                MaybeHandle::from_handle(metadata),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableWithReceiver, mut callable = tester.get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>());
        let object = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(InterpreterTester::new_object(c"new (function Obj() {   this.prefix = \"prefix_\";  this.func = function(a, b, c, d, e, f, g, h, i, j) {      return this.prefix + a + b + c + d + e + f + g + h + i + j;  }})()".p()));
        let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
            callable.call(DirectHandle::from_direct_handle_js_any(object)).to_handle_checked_2(),
        );
        let expected = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(c"prefix_abcdefghij".p(), AllocationType::Young),
        );
        check!(
            cast::<String, Object, _, Tagged<String>>(return_val.deref_object()).equals(expected.deref()),
            c"i::Cast<i::String>(*return_val)->Equals(*expected)"
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_call_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"InterpreterCall".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/interpreter/interpreter-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1241,
                ))
                .0,
            ),
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".p(),
                1241,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".p(),
                1241,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterCallTest>(
                    TestFactoryImpl::<InterpreterTestInterpreterCallTest>::new_interpreter_test_interpreter_call_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl InterpreterTestInterpreterCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCallTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterCallTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterCallTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterCallTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterCallTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterCallTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterCallTestVtable {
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

pub unsafe fn set_register(
    builder: Ptr<BytecodeArrayBuilder>,
    reg: Register,
    value: i32,
    scratch: Register,
) -> Ptr<BytecodeArrayBuilder> {
    builder
        .store_accumulator_in_register(scratch)
        .load_literal(Smi::from_int(value))
        .store_accumulator_in_register(reg)
        .load_accumulator_with_register(scratch)
}

pub unsafe fn increment_register(
    builder: Ptr<BytecodeArrayBuilder>,
    reg: Register,
    value: i32,
    scratch: Register,
) -> Ptr<BytecodeArrayBuilder> {
    builder
        .store_accumulator_in_register(scratch)
        .load_literal(Smi::from_int(value))
        .binary_operation(TokenValue::Add, reg, FEEDBACK_IS_EMBEDDED)
        .store_accumulator_in_register(reg)
        .load_accumulator_with_register(scratch)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterJumpsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterJumpsTest, base: InterpreterTest);

impl InterpreterTestInterpreterJumpsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                2,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let slot2 = feedback_spec.add_jump_loop_slot();
        let metadata = FeedbackMetadata::make_isolate(TestWithIsolate::i_isolate(self), feedback_spec);
        let reg = Register::new(0);
        let scratch = Register::new(1);
        let mut loop_header = BytecodeLoopHeader::new();
        let mut label = rt::room!([BytecodeLabel; 2]);
        rt::construct_array(label.p().cast::<BytecodeLabel>(), rt::len(label.p()), |e_1| {
            *e_1.m() = BytecodeLabel::new()
        });
        builder.load_literal(Smi::zero()).store_accumulator_in_register(reg).jump(label[0].p());
        set_register(builder, reg, 1024, scratch).bind(label[0].p()).bind_bytecode_loop_header(loop_header.p());
        increment_register(builder, reg, 1, scratch).jump(label[1].p());
        set_register(builder, reg, 2048, scratch).jump_loop(loop_header.p(), 0, 0, slot2.to_int());
        set_register(builder, reg, 4096, scratch).bind(label[1].p());
        increment_register(builder, reg, 2, scratch).load_accumulator_with_register(reg).return_();
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        let return_value = self.run_bytecode(bytecode_array, MaybeHandle::from_handle(metadata));
        check_eq!(Smi::to_int(return_value.deref_object()), 3, c"Smi::ToInt(*return_value) == 3");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_JUMPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_jumps_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_JUMPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"InterpreterJumps".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/interpreter/interpreter-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1426,
                ))
                .0,
            ),
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".p(),
                1426,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".p(),
                1426,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterJumpsTest>(
                    TestFactoryImpl::<InterpreterTestInterpreterJumpsTest>::new_interpreter_test_interpreter_jumps_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl InterpreterTestInterpreterJumpsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_JUMPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterJumpsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterJumpsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterJumpsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterJumpsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterJumpsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterJumpsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterJumpsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_JUMPS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterJumpsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterJumpsTestVtable {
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
pub struct InterpreterTestInterpreterConditionalJumpsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterConditionalJumpsTest, base: InterpreterTest);

impl InterpreterTestInterpreterConditionalJumpsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                2,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let reg = Register::new(0);
        let scratch = Register::new(1);
        let mut label = rt::room!([BytecodeLabel; 2]);
        rt::construct_array(label.p().cast::<BytecodeLabel>(), rt::len(label.p()), |e_1| {
            *e_1.m() = BytecodeLabel::new()
        });
        let mut done = BytecodeLabel::new();
        let mut done1 = BytecodeLabel::new();
        builder
            .load_literal(Smi::zero())
            .store_accumulator_in_register(reg)
            .load_false()
            .jump_if_false(ToBooleanMode::AlreadyBoolean, label[0].p());
        increment_register(builder, reg, 1024, scratch)
            .bind(label[0].p())
            .load_true()
            .jump_if_false(ToBooleanMode::AlreadyBoolean, done.p());
        increment_register(builder, reg, 1, scratch)
            .load_true()
            .jump_if_true(ToBooleanMode::AlreadyBoolean, label[1].p());
        increment_register(builder, reg, 2048, scratch).bind(label[1].p());
        increment_register(builder, reg, 2, scratch)
            .load_false()
            .jump_if_true(ToBooleanMode::AlreadyBoolean, done1.p());
        increment_register(builder, reg, 4, scratch)
            .load_accumulator_with_register(reg)
            .bind(done.p())
            .bind(done1.p())
            .return_();
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        let return_value = self.run_bytecode(bytecode_array, MaybeHandle::new());
        check_eq!(Smi::to_int(return_value.deref_object()), 7, c"Smi::ToInt(*return_value) == 7");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONDITIONAL_JUMPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_conditional_jumps_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONDITIONAL_JUMPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterConditionalJumps".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1456)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1456), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1456), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterConditionalJumpsTest>(TestFactoryImpl::<InterpreterTestInterpreterConditionalJumpsTest>::new_interpreter_test_interpreter_conditional_jumps_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterConditionalJumpsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CONDITIONAL_JUMPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConditionalJumpsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterConditionalJumpsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterConditionalJumpsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterConditionalJumpsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterConditionalJumpsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterConditionalJumpsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterConditionalJumpsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CONDITIONAL_JUMPS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterConditionalJumpsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterConditionalJumpsTestVtable {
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
pub struct InterpreterTestInterpreterConditionalJumps2Test {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterConditionalJumps2Test, base: InterpreterTest);

impl InterpreterTestInterpreterConditionalJumps2Test {
    pub unsafe fn test_body(&self) {
        // TODO(oth): Add tests for all conditional jumps near and far.

        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                2,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let reg = Register::new(0);
        let scratch = Register::new(1);
        let mut label = rt::room!([BytecodeLabel; 2]);
        rt::construct_array(label.p().cast::<BytecodeLabel>(), rt::len(label.p()), |e_1| {
            *e_1.m() = BytecodeLabel::new()
        });
        let mut done = BytecodeLabel::new();
        let mut done1 = BytecodeLabel::new();
        builder
            .load_literal(Smi::zero())
            .store_accumulator_in_register(reg)
            .load_false()
            .jump_if_false(ToBooleanMode::AlreadyBoolean, label[0].p());
        increment_register(builder, reg, 1024, scratch)
            .bind(label[0].p())
            .load_true()
            .jump_if_false(ToBooleanMode::AlreadyBoolean, done.p());
        increment_register(builder, reg, 1, scratch)
            .load_true()
            .jump_if_true(ToBooleanMode::AlreadyBoolean, label[1].p());
        increment_register(builder, reg, 2048, scratch).bind(label[1].p());
        increment_register(builder, reg, 2, scratch)
            .load_false()
            .jump_if_true(ToBooleanMode::AlreadyBoolean, done1.p());
        increment_register(builder, reg, 4, scratch)
            .load_accumulator_with_register(reg)
            .bind(done.p())
            .bind(done1.p())
            .return_();
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        let return_value = self.run_bytecode(bytecode_array, MaybeHandle::new());
        check_eq!(Smi::to_int(return_value.deref_object()), 7, c"Smi::ToInt(*return_value) == 7");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONDITIONAL_JUMPS2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_conditional_jumps2_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONDITIONAL_JUMPS2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterConditionalJumps2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1489)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1489), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1489), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterConditionalJumps2Test>(TestFactoryImpl::<InterpreterTestInterpreterConditionalJumps2Test>::new_interpreter_test_interpreter_conditional_jumps2_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterConditionalJumps2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CONDITIONAL_JUMPS2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConditionalJumps2TestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterConditionalJumps2Test),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterConditionalJumps2Test),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterConditionalJumps2Test),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterConditionalJumps2Test),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterConditionalJumps2Test),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterConditionalJumps2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CONDITIONAL_JUMPS2_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterConditionalJumps2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterConditionalJumps2TestVtable {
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
pub struct InterpreterTestInterpreterJumpConstantWith16BitOperandTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterJumpConstantWith16BitOperandTest, base: InterpreterTest);

impl InterpreterTestInterpreterJumpConstantWith16BitOperandTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                TestWithIsolate::i_isolate(self).ast_string_constants(),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
            )
        );
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                257,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let reg = Register::new(0);
        let scratch = Register::new(256);
        let mut done = BytecodeLabel::new();
        let mut fake = BytecodeLabel::new();
        builder.load_literal(Smi::zero());
        builder.store_accumulator_in_register(reg);
        // Conditional jump to the fake label, to force both basic blocks to be live.
        builder.jump_if_true(ToBooleanMode::ConvertToBoolean, fake.p());
        // Consume all 8-bit operands
        let mut i: i32 = 1;
        while i <= 256 {
            builder.load_literal_f64(i as f64 + 0.5);
            builder.binary_operation(TokenValue::Add, reg, FEEDBACK_IS_EMBEDDED);
            builder.store_accumulator_in_register(reg);
            i += 1;
        }
        builder.jump(done.p());
        // Emit more than 16-bit immediate operands worth of code to jump over.
        builder.bind(fake.p());
        for _ in 0..6600i32 {
            builder.load_literal(Smi::zero()); // 1-byte
            builder.binary_operation(TokenValue::Add, scratch, FEEDBACK_IS_EMBEDDED); // 4-bytes
            builder.store_accumulator_in_register(scratch); // 4-bytes
            builder.move_register(scratch, reg); // 6-bytes
        }
        builder.bind(done.p());
        builder.load_accumulator_with_register(reg);
        builder.return_();
        ast_factory.internalize(TestWithIsolate::i_isolate(self));
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        {
            rt::object!(iterator = BytecodeArrayIterator::construct(bytecode_array, 0));
            let mut found_16bit_constant_jump = false;
            while !iterator.done() {
                if matches!(iterator.current_bytecode(), Bytecode::JumpConstant)
                    && iterator.current_operand_scale() == operand_scale::DOUBLE
                {
                    found_16bit_constant_jump = true;
                    break;
                }
                iterator.advance();
            }
            check!(found_16bit_constant_jump, c"found_16bit_constant_jump");
        }
        let return_value = self.run_bytecode(bytecode_array, MaybeHandle::new());
        check_eq!(
            cast::<HeapNumber, Object, _, DirectHandle<HeapNumber>>(return_value).value(),
            256.0 / 2.0 * (1.5 + 256.5),
            c"Cast<HeapNumber>(return_value)->value() == 256.0 / 2 * (1.5 + 256.5)"
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_JUMP_CONSTANT_WITH16_BIT_OPERAND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_jump_constant_with16_bit_operand_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_JUMP_CONSTANT_WITH16_BIT_OPERAND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterJumpConstantWith16BitOperand".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1524)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1524), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1524), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterJumpConstantWith16BitOperandTest>(TestFactoryImpl::<InterpreterTestInterpreterJumpConstantWith16BitOperandTest>::new_interpreter_test_interpreter_jump_constant_with16_bit_operand_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterJumpConstantWith16BitOperandTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_JUMP_CONSTANT_WITH16_BIT_OPERAND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterJumpConstantWith16BitOperandTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterJumpConstantWith16BitOperandTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterJumpConstantWith16BitOperandTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterJumpConstantWith16BitOperandTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterJumpConstantWith16BitOperandTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterJumpConstantWith16BitOperandTest),
    pub setup: unsafe fn(
        *mut InterpreterTestInterpreterJumpConstantWith16BitOperandTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_JUMP_CONSTANT_WITH16_BIT_OPERAND_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterJumpConstantWith16BitOperandTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterJumpConstantWith16BitOperandTestVtable {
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
pub struct InterpreterTestInterpreterJumpWith32BitOperandTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterJumpWith32BitOperandTest, base: InterpreterTest);

impl InterpreterTestInterpreterJumpWith32BitOperandTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                TestWithIsolate::i_isolate(self).ast_string_constants(),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
            )
        );
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                1,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let reg = Register::new(0);
        let mut done = BytecodeLabel::new();
        builder.load_literal(Smi::zero());
        builder.store_accumulator_in_register(reg);
        // Consume all 16-bit constant pool entries. Make sure to use doubles so that
        // the jump can't reuse an integer.
        let mut i: i32 = 1;
        while i <= 65536 {
            builder.load_literal_f64(i as f64 + 0.5);
            i += 1;
        }
        builder.jump(done.p());
        builder.load_literal(Smi::zero());
        builder.bind(done.p());
        builder.return_();
        ast_factory.internalize(TestWithIsolate::i_isolate(self));
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        {
            rt::object!(iterator = BytecodeArrayIterator::construct(bytecode_array, 0));
            let mut found_32bit_jump = false;
            while !iterator.done() {
                if matches!(iterator.current_bytecode(), Bytecode::Jump)
                    && iterator.current_operand_scale() == operand_scale::QUADRUPLE
                {
                    found_32bit_jump = true;
                    break;
                }
                iterator.advance();
            }
            check!(found_32bit_jump, c"found_32bit_jump");
        }
        let return_value = self.run_bytecode(bytecode_array, MaybeHandle::new());
        check_eq!(
            cast::<HeapNumber, Object, _, DirectHandle<HeapNumber>>(return_value).value(),
            65536.5,
            c"Cast<HeapNumber>(return_value)->value() == 65536.5"
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_JUMP_WITH32_BIT_OPERAND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_jump_with32_bit_operand_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_JUMP_WITH32_BIT_OPERAND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterJumpWith32BitOperand".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1578)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1578), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1578), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterJumpWith32BitOperandTest>(TestFactoryImpl::<InterpreterTestInterpreterJumpWith32BitOperandTest>::new_interpreter_test_interpreter_jump_with32_bit_operand_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterJumpWith32BitOperandTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_JUMP_WITH32_BIT_OPERAND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterJumpWith32BitOperandTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterJumpWith32BitOperandTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterJumpWith32BitOperandTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterJumpWith32BitOperandTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterJumpWith32BitOperandTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterJumpWith32BitOperandTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterJumpWith32BitOperandTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_JUMP_WITH32_BIT_OPERAND_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterJumpWith32BitOperandTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterJumpWith32BitOperandTestVtable {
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

pub static COMPARISON_TYPES: rt::Const<[TokenValue; 6]> = rt::Const::new([
    TokenValue::Eq,
    TokenValue::EqStrict,
    TokenValue::LessThan,
    TokenValue::LessThanEq,
    TokenValue::GreaterThan,
    TokenValue::GreaterThanEq,
]);

pub unsafe fn compare_c_str(op: TokenValue, lhs: Ptr<i8>, rhs: Ptr<i8>, types_differed: bool) -> bool {
    match op {
        TokenValue::Eq => lhs == rhs,
        TokenValue::NotEq => lhs != rhs,
        TokenValue::EqStrict => lhs == rhs && !types_differed,
        TokenValue::NotEqStrict => lhs != rhs || types_differed,
        TokenValue::LessThan => lhs < rhs,
        TokenValue::LessThanEq => lhs <= rhs,
        TokenValue::GreaterThan => lhs > rhs,
        TokenValue::GreaterThanEq => lhs >= rhs,
        _ => unreachable!(),
    }
}

pub unsafe fn compare_c_f64(op: TokenValue, lhs: f64, rhs: f64, types_differed: bool) -> bool {
    match op {
        TokenValue::Eq => lhs == rhs,
        TokenValue::NotEq => lhs != rhs,
        TokenValue::EqStrict => lhs == rhs && !types_differed,
        TokenValue::NotEqStrict => lhs != rhs || types_differed,
        TokenValue::LessThan => lhs < rhs,
        TokenValue::LessThanEq => lhs <= rhs,
        TokenValue::GreaterThan => lhs > rhs,
        TokenValue::GreaterThanEq => lhs >= rhs,
        _ => unreachable!(),
    }
}

pub unsafe fn compare_c_i32(op: TokenValue, lhs: i32, rhs: i32, types_differed: bool) -> bool {
    match op {
        TokenValue::Eq => lhs == rhs,
        TokenValue::NotEq => lhs != rhs,
        TokenValue::EqStrict => lhs == rhs && !types_differed,
        TokenValue::NotEqStrict => lhs != rhs || types_differed,
        TokenValue::LessThan => lhs < rhs,
        TokenValue::LessThanEq => lhs <= rhs,
        TokenValue::GreaterThan => lhs > rhs,
        TokenValue::GreaterThanEq => lhs >= rhs,
        _ => unreachable!(),
    }
}

pub unsafe fn compare_c_string(op: TokenValue, lhs: Ptr<string>, rhs: Ptr<string>, types_differed: bool) -> bool {
    match op {
        TokenValue::Eq => eq(lhs, rhs),
        TokenValue::NotEq => !eq(lhs, rhs),
        TokenValue::EqStrict => eq(lhs, rhs) && !types_differed,
        TokenValue::NotEqStrict => !eq(lhs, rhs) || types_differed,
        TokenValue::LessThan => lt_strong_ordering_2(cmp(lhs, rhs), CmpUnspecifiedParam { _empty: 0 }),
        TokenValue::LessThanEq => le_2(cmp(lhs, rhs), CmpUnspecifiedParam { _empty: 0 }),
        TokenValue::GreaterThan => gt_strong_ordering_2(cmp(lhs, rhs), CmpUnspecifiedParam { _empty: 0 }),
        TokenValue::GreaterThanEq => ge(cmp(lhs, rhs), CmpUnspecifiedParam { _empty: 0 }),
        _ => unreachable!(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterSmiComparisonsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterSmiComparisonsTest, base: InterpreterTest);

impl InterpreterTestInterpreterSmiComparisonsTest {
    pub unsafe fn test_body(&self) {
        // NB Constants cover 31-bit space.
        let mut inputs: [i32; 14] =
            [MIN_INT / 2, MIN_INT / 4, -108733832, -999, -42, -2, -1, 0, 1, 2, 42, 12345678, MAX_INT / 4, MAX_INT / 2];
        let mut c: usize = 0;
        while c < rt::len(COMPARISON_TYPES.p()) {
            let comparison = *COMPARISON_TYPES.p().cast::<TokenValue>().add(c);
            let mut i: usize = 0;
            while i < arraysize!(inputs) {
                let mut j: usize = 0;
                while j < arraysize!(inputs) {
                    {
                        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
                        rt::object!(
                            builder = BytecodeArrayBuilder::construct_with_zone(
                                self.zone(),
                                1,
                                1,
                                feedback_spec,
                                RecordingMode::RECORD_SOURCE_POSITIONS
                            )
                        );
                        let r0 = Register::new(0);
                        builder
                            .load_literal(Smi::from_int(*inputs.p().cast::<i32>().add(i)))
                            .store_accumulator_in_register(r0)
                            .load_literal(Smi::from_int(*inputs.p().cast::<i32>().add(j)));
                        let comparison_bytecode_offset = builder.current_bytecode_size();
                        builder.compare_operation(comparison, r0, FEEDBACK_IS_EMBEDDED).return_();
                        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
                        rt::object!(
                            tester = InterpreterTester::construct_with_bytecode(
                                TestWithIsolate::i_isolate(self),
                                bytecode_array,
                                MaybeHandle::new(),
                                FUNCTION_NAME.p().cast()
                            )
                        );
                        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                        let return_value =
                            DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                        check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                        check_eq!(Object::boolean_value(return_value.deref_object(), TestWithIsolate::i_isolate(self)), compare_c_i32(comparison, *inputs.p().cast::<i32>().add(i), *inputs.p().cast::<i32>().add(j), false), c"Object::BooleanValue(*return_value, i_isolate()) == CompareC(comparison, inputs[i], inputs[j])");
                        let embedded_feedback = tester.get_embedded_feedback_compare_operation_feedback(
                            comparison,
                            comparison_bytecode_offset,
                            /* feedback_value_offset= */ 2,
                        );
                        check!(
                            matches!(embedded_feedback, CompareOperationFeedbackType::SignedSmall),
                            c"CompareOperationFeedback::kSignedSmall == embedded_feedback"
                        );
                    }
                    j += 1;
                }
                i += 1;
            }
            c += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_SMI_COMPARISONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_smi_comparisons_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_SMI_COMPARISONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterSmiComparisons".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1646)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1646), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1646), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterSmiComparisonsTest>(TestFactoryImpl::<InterpreterTestInterpreterSmiComparisonsTest>::new_interpreter_test_interpreter_smi_comparisons_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterSmiComparisonsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_SMI_COMPARISONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterSmiComparisonsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterSmiComparisonsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterSmiComparisonsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterSmiComparisonsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterSmiComparisonsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterSmiComparisonsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterSmiComparisonsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_SMI_COMPARISONS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterSmiComparisonsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterSmiComparisonsTestVtable {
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
pub struct InterpreterTestInterpreterHeapNumberComparisonsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterHeapNumberComparisonsTest, base: InterpreterTest);

impl InterpreterTestInterpreterHeapNumberComparisonsTest {
    pub unsafe fn test_body(&self) {
        let mut inputs: [f64; 7] = [f64::MIN_POSITIVE, f64::MAX, -0.001, 0.01, 0.1000001, 1e99, -1e-99];
        let mut c: usize = 0;
        while c < rt::len(COMPARISON_TYPES.p()) {
            let comparison = *COMPARISON_TYPES.p().cast::<TokenValue>().add(c);
            let mut i: usize = 0;
            while i < arraysize!(inputs) {
                let mut j: usize = 0;
                while j < arraysize!(inputs) {
                    {
                        rt::object!(
                            ast_factory = AstValueFactory::construct(
                                self.zone(),
                                TestWithIsolate::i_isolate(self).ast_string_constants(),
                                HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
                            )
                        );
                        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
                        rt::object!(
                            builder = BytecodeArrayBuilder::construct_with_zone(
                                self.zone(),
                                1,
                                1,
                                feedback_spec,
                                RecordingMode::RECORD_SOURCE_POSITIONS
                            )
                        );
                        let r0 = Register::new(0);
                        builder
                            .load_literal_f64(*inputs.p().cast::<f64>().add(i))
                            .store_accumulator_in_register(r0)
                            .load_literal_f64(*inputs.p().cast::<f64>().add(j));
                        let comparison_bytecode_offset = builder.current_bytecode_size();
                        builder.compare_operation(comparison, r0, FEEDBACK_IS_EMBEDDED).return_();
                        ast_factory.internalize(TestWithIsolate::i_isolate(self));
                        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
                        rt::object!(
                            tester = InterpreterTester::construct_with_bytecode(
                                TestWithIsolate::i_isolate(self),
                                bytecode_array,
                                MaybeHandle::new(),
                                FUNCTION_NAME.p().cast()
                            )
                        );
                        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                        let return_value =
                            DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                        check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                        check_eq!(Object::boolean_value(return_value.deref_object(), TestWithIsolate::i_isolate(self)), compare_c_f64(comparison, *inputs.p().cast::<f64>().add(i), *inputs.p().cast::<f64>().add(j), false), c"Object::BooleanValue(*return_value, i_isolate()) == CompareC(comparison, inputs[i], inputs[j])");
                        let embedded_feedback = tester.get_embedded_feedback_compare_operation_feedback(
                            comparison,
                            comparison_bytecode_offset,
                            /* feedback_value_offset= */ 2,
                        );
                        check!(
                            matches!(embedded_feedback, CompareOperationFeedbackType::Number),
                            c"CompareOperationFeedback::kNumber == embedded_feedback"
                        );
                    }
                    j += 1;
                }
                i += 1;
            }
            c += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_HEAP_NUMBER_COMPARISONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_heap_number_comparisons_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_HEAP_NUMBER_COMPARISONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterHeapNumberComparisons".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1697)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1697), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1697), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterHeapNumberComparisonsTest>(TestFactoryImpl::<InterpreterTestInterpreterHeapNumberComparisonsTest>::new_interpreter_test_interpreter_heap_number_comparisons_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterHeapNumberComparisonsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_HEAP_NUMBER_COMPARISONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterHeapNumberComparisonsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterHeapNumberComparisonsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterHeapNumberComparisonsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterHeapNumberComparisonsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterHeapNumberComparisonsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterHeapNumberComparisonsTest),
    pub setup:
        unsafe fn(*mut InterpreterTestInterpreterHeapNumberComparisonsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_HEAP_NUMBER_COMPARISONS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterHeapNumberComparisonsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterHeapNumberComparisonsTestVtable {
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
pub struct InterpreterTestInterpreterBigIntComparisonsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterBigIntComparisonsTest, base: InterpreterTest);

impl InterpreterTestInterpreterBigIntComparisonsTest {
    pub unsafe fn test_body(&self) {
        // This test only checks that the recorded type feedback is BigInt.
        let mut inputs: [AstBigInt; 3] = [
            AstBigInt::new(c"0".p()),
            AstBigInt::new(c"-42".p()),
            AstBigInt::new(c"0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF".p()),
        ];
        let mut c: usize = 0;
        while c < rt::len(COMPARISON_TYPES.p()) {
            let comparison = *COMPARISON_TYPES.p().cast::<TokenValue>().add(c);
            let mut i: usize = 0;
            while i < arraysize!(inputs) {
                let mut j: usize = 0;
                while j < arraysize!(inputs) {
                    {
                        rt::object!(
                            ast_factory = AstValueFactory::construct(
                                self.zone(),
                                TestWithIsolate::i_isolate(self).ast_string_constants(),
                                HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
                            )
                        );
                        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
                        rt::object!(
                            builder = BytecodeArrayBuilder::construct_with_zone(
                                self.zone(),
                                1,
                                1,
                                feedback_spec,
                                RecordingMode::RECORD_SOURCE_POSITIONS
                            )
                        );
                        let r0 = Register::new(0);
                        builder
                            .load_literal_ast_bigint(*inputs.p().cast::<AstBigInt>().add(i))
                            .store_accumulator_in_register(r0)
                            .load_literal_ast_bigint(*inputs.p().cast::<AstBigInt>().add(j));
                        let comparison_bytecode_offset = builder.current_bytecode_size();
                        builder.compare_operation(comparison, r0, FEEDBACK_IS_EMBEDDED).return_();
                        ast_factory.internalize(TestWithIsolate::i_isolate(self));
                        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
                        rt::object!(
                            tester = InterpreterTester::construct_with_bytecode(
                                TestWithIsolate::i_isolate(self),
                                bytecode_array,
                                MaybeHandle::new(),
                                FUNCTION_NAME.p().cast()
                            )
                        );
                        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                        let return_value =
                            DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                        check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                        let embedded_feedback = tester.get_embedded_feedback_compare_operation_feedback(
                            comparison,
                            comparison_bytecode_offset,
                            /* feedback_value_offset= */ 2,
                        );
                        check!(matches!(embedded_feedback, CompareOperationFeedbackType::BigInt | CompareOperationFeedbackType::BigInt64), c"CompareOperationFeedback::kBigInt == embedded_feedback || CompareOperationFeedback::kBigInt64 == embedded_feedback");
                    }
                    j += 1;
                }
                i += 1;
            }
            c += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_BIGINT_COMPARISONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_bigint_comparisons_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_BIGINT_COMPARISONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterBigIntComparisons".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1743)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1743), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1743), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterBigIntComparisonsTest>(TestFactoryImpl::<InterpreterTestInterpreterBigIntComparisonsTest>::new_interpreter_test_interpreter_bigint_comparisons_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterBigIntComparisonsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_BIGINT_COMPARISONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBigIntComparisonsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterBigIntComparisonsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterBigIntComparisonsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterBigIntComparisonsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterBigIntComparisonsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterBigIntComparisonsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterBigIntComparisonsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_BIGINT_COMPARISONS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterBigIntComparisonsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterBigIntComparisonsTestVtable {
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
pub struct InterpreterTestInterpreterStringComparisonsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterStringComparisonsTest, base: InterpreterTest);

impl InterpreterTestInterpreterStringComparisonsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(inputs, [string; 6]);
        *inputs.cast::<string>().m() = string::with_value(c"A".p(), rt::zeroed!(allocator<i8>));
        *inputs.cast::<string>().add(1).m() = string::with_value(c"abc".p(), rt::zeroed!(allocator<i8>));
        *inputs.cast::<string>().add(2).m() = string::with_value(c"z".p(), rt::zeroed!(allocator<i8>));
        *inputs.cast::<string>().add(3).m() =
            string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        *inputs.cast::<string>().add(4).m() = string::with_value(c"Foo!".p(), rt::zeroed!(allocator<i8>));
        *inputs.cast::<string>().add(5).m() = string::with_value(c"Foo".p(), rt::zeroed!(allocator<i8>));
        let _inputs = rt::guard(inputs);
        let mut c: usize = 0;
        while c < rt::len(COMPARISON_TYPES.p()) {
            let comparison = *COMPARISON_TYPES.p().cast::<TokenValue>().add(c);
            let mut i: usize = 0;
            while i < rt::len(inputs) {
                let mut j: usize = 0;
                while j < rt::len(inputs) {
                    {
                        rt::object!(
                            ast_factory = AstValueFactory::construct(
                                self.zone(),
                                TestWithIsolate::i_isolate(self).ast_string_constants(),
                                HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
                            )
                        );
                        let lhs = inputs.cast::<string>().add(i).c_str();
                        let rhs = inputs.cast::<string>().add(j).c_str();
                        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
                        rt::object!(
                            builder = BytecodeArrayBuilder::construct_with_zone(
                                self.zone(),
                                1,
                                1,
                                feedback_spec,
                                RecordingMode::RECORD_SOURCE_POSITIONS
                            )
                        );
                        let r0 = Register::new(0);
                        builder
                            .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(lhs))
                            .store_accumulator_in_register(r0)
                            .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(rhs));
                        let comparison_bytecode_offset = builder.current_bytecode_size();
                        builder.compare_operation(comparison, r0, FEEDBACK_IS_EMBEDDED).return_();
                        ast_factory.internalize(TestWithIsolate::i_isolate(self));
                        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
                        rt::object!(
                            tester = InterpreterTester::construct_with_bytecode(
                                TestWithIsolate::i_isolate(self),
                                bytecode_array,
                                MaybeHandle::new(),
                                FUNCTION_NAME.p().cast()
                            )
                        );
                        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                        let return_value =
                            DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                        check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                        check_eq!(Object::boolean_value(return_value.deref_object(), TestWithIsolate::i_isolate(self)), compare_c_string(comparison, Ptr::to(&mut rt::scoped(string::new_copy(inputs.cast::<string>().add(i))).0), Ptr::to(&mut rt::scoped(string::new_copy(inputs.cast::<string>().add(j))).0), false), c"Object::BooleanValue(*return_value, i_isolate()) == CompareC(comparison, inputs[i], inputs[j])");
                        let embedded_feedback = tester.get_embedded_feedback_compare_operation_feedback(
                            comparison,
                            comparison_bytecode_offset,
                            /* feedback_value_offset= */ 2,
                        );
                        let expected_feedback = if Token::is_ordered_relational_compare_op(comparison) {
                            CompareOperationFeedbackType::String
                        } else {
                            CompareOperationFeedbackType::InternalizedString
                        } as i32;
                        check_eq!(
                            embedded_feedback as i32,
                            expected_feedback,
                            c"static_cast<int>(embedded_feedback) == expected_feedback"
                        );
                    }
                    j += 1;
                }
                i += 1;
            }
            c += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_STRING_COMPARISONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_string_comparisons_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_STRING_COMPARISONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterStringComparisons".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1784)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1784), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1784), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterStringComparisonsTest>(TestFactoryImpl::<InterpreterTestInterpreterStringComparisonsTest>::new_interpreter_test_interpreter_string_comparisons_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterStringComparisonsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_STRING_COMPARISONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterStringComparisonsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterStringComparisonsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterStringComparisonsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterStringComparisonsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterStringComparisonsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterStringComparisonsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterStringComparisonsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_STRING_COMPARISONS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterStringComparisonsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterStringComparisonsTestVtable {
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

pub unsafe fn load_string_and_add_space(
    builder: Ptr<BytecodeArrayBuilder>,
    ast_factory: Ptr<AstValueFactory>,
    cstr: Ptr<i8>,
) {
    let string_reg = builder.register_allocator_mut().new_register();
    builder
        .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(cstr))
        .store_accumulator_in_register(string_reg)
        .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(c" ".p()))
        .binary_operation(TokenValue::Add, string_reg, FEEDBACK_IS_EMBEDDED);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterMixedComparisonsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterMixedComparisonsTest, base: InterpreterTest);

impl InterpreterTestInterpreterMixedComparisonsTest {
    pub unsafe fn test_body(&self) {
        // This test compares a HeapNumber with a String. The latter is
        // convertible to a HeapNumber so comparison will be between numeric
        // values except for the strict comparisons where no conversion is
        // performed.
        let mut inputs: [Ptr<i8>; 5] = [c"-1.77".p(), c"-40.333".p(), c"0.01".p(), c"55.77e50".p(), c"2.01".p()];
        let mut c: usize = 0;
        while c < rt::len(COMPARISON_TYPES.p()) {
            let comparison = *COMPARISON_TYPES.p().cast::<TokenValue>().add(c);
            let mut i: usize = 0;
            while i < arraysize!(inputs) {
                let mut j: usize = 0;
                while j < arraysize!(inputs) {
                    {
                        // We test the case where either the lhs or the rhs is a string...
                        let mut t = rt::room!([WhichSideString; 2]);
                        *t.p().cast::<WhichSideString>().m() = WhichSideString::LhsIsString;
                        *t.p().cast::<WhichSideString>().add(1).m() = WhichSideString::RhsIsString;
                        let range = initializer_list::<WhichSideString>::of(t.p().raw());
                        for which_side in rt::values(range.begin(), range.end()) {
                            // ... and the case when the string is internalized or computed.
                            let mut t_2 = rt::room!([StringType; 2]);
                            *t_2.p().cast::<StringType>().m() = StringType::InternalizedStringConstant;
                            *t_2.p().cast::<StringType>().add(1).m() = StringType::ComputedString;
                            let range_2 = initializer_list::<StringType>::of(t_2.p().raw());
                            for string_type in rt::values(range_2.begin(), range_2.end()) {
                                let lhs_cstr = *inputs.p().cast::<Ptr<i8>>().add(i);
                                let rhs_cstr = *inputs.p().cast::<Ptr<i8>>().add(j);
                                let lhs = string_to_double(lhs_cstr, ConversionFlag::NO_CONVERSION_FLAG, 0.0);
                                let rhs = string_to_double(rhs_cstr, ConversionFlag::NO_CONVERSION_FLAG, 0.0);
                                rt::object!(
                                    ast_factory = AstValueFactory::construct(
                                        self.zone(),
                                        TestWithIsolate::i_isolate(self).ast_string_constants(),
                                        HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
                                    )
                                );
                                rt::object!(
                                    builder = BytecodeArrayBuilder::construct_with_zone(
                                        self.zone(),
                                        1,
                                        0,
                                        Ptr::null(),
                                        RecordingMode::RECORD_SOURCE_POSITIONS
                                    )
                                );
                                // lhs is in a register, rhs is in the accumulator.
                                let lhs_reg = builder.register_allocator_mut().new_register();
                                if matches!(which_side, WhichSideString::RhsIsString) {
                                    // Comparison with HeapNumber on the lhs and String on the rhs.

                                    builder.load_literal_f64(lhs).store_accumulator_in_register(lhs_reg);
                                    if matches!(string_type, StringType::InternalizedStringConstant) {
                                        // rhs string is internalized.
                                        builder
                                            .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(rhs_cstr));
                                    } else {
                                        let _cmp = matches!(string_type, StringType::ComputedString);
                                        rt::check!(_cmp, v8_fatal, c"string_type == kComputedString");
                                        // rhs string is not internalized (append a space to the end).
                                        load_string_and_add_space(builder, ast_factory, rhs_cstr);
                                    }
                                } else {
                                    let _cmp = matches!(which_side, WhichSideString::LhsIsString);
                                    rt::check!(_cmp, v8_fatal, c"which_side == kLhsIsString");
                                    // Comparison with String on the lhs and HeapNumber on the rhs.

                                    if matches!(string_type, StringType::InternalizedStringConstant) {
                                        // lhs string is internalized
                                        builder
                                            .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(lhs_cstr));
                                    } else {
                                        let _cmp = matches!(string_type, StringType::ComputedString);
                                        rt::check!(_cmp, v8_fatal, c"string_type == kComputedString");
                                        // lhs string is not internalized (append a space to the end).
                                        load_string_and_add_space(builder, ast_factory, lhs_cstr);
                                    }
                                    builder.store_accumulator_in_register(lhs_reg);
                                    builder.load_literal_f64(rhs);
                                }
                                let comparison_bytecode_offset = builder.current_bytecode_size();
                                builder.compare_operation(comparison, lhs_reg, FEEDBACK_IS_EMBEDDED).return_();
                                ast_factory.internalize(TestWithIsolate::i_isolate(self));
                                let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
                                rt::object!(
                                    tester = InterpreterTester::construct_with_bytecode(
                                        TestWithIsolate::i_isolate(self),
                                        bytecode_array,
                                        MaybeHandle::new(),
                                        FUNCTION_NAME.p().cast()
                                    )
                                );
                                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                                let return_value = DirectHandle::<Object, Handle<Object>>::from_handle(
                                    callable.call().to_handle_checked_2(),
                                );
                                check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                                check_eq!(Object::boolean_value(return_value.deref_object(), TestWithIsolate::i_isolate(self)), compare_c_f64(comparison, lhs, rhs, true), c"Object::BooleanValue(*return_value, i_isolate()) == CompareC(comparison, lhs, rhs, true)");
                                let embedded_feedback = tester.get_embedded_feedback_compare_operation_feedback(
                                    comparison,
                                    comparison_bytecode_offset,
                                    /* feedback_value_offset= */ 2,
                                );
                                // Comparison with a number and string collects Any feedback.
                                let _cmp = matches!(embedded_feedback, CompareOperationFeedbackType::Any);
                                rt::check!(_cmp, v8_fatal, c"CompareOperationFeedback::kAny == embedded_feedback");
                            }
                        }
                    }
                    j += 1;
                }
                i += 1;
            }
            c += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_MIXED_COMPARISONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_mixed_comparisons_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_MIXED_COMPARISONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterMixedComparisons".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1842)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1842), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1842), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterMixedComparisonsTest>(TestFactoryImpl::<InterpreterTestInterpreterMixedComparisonsTest>::new_interpreter_test_interpreter_mixed_comparisons_test())).0).release().cast())
    };
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WhichSideString {
    LhsIsString,
    RhsIsString,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StringType {
    InternalizedStringConstant,
    ComputedString,
}

impl InterpreterTestInterpreterMixedComparisonsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_MIXED_COMPARISONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterMixedComparisonsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterMixedComparisonsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterMixedComparisonsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterMixedComparisonsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterMixedComparisonsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterMixedComparisonsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterMixedComparisonsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_MIXED_COMPARISONS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterMixedComparisonsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterMixedComparisonsTestVtable {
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
pub struct InterpreterTestInterpreterStrictNotEqualTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterStrictNotEqualTest, base: InterpreterTest);

impl InterpreterTestInterpreterStrictNotEqualTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let code_snippet = c"function f(lhs, rhs) {\n  return lhs !== rhs;\n}\nf(0, 0);\n".p();
        rt::object!(
            tester =
                InterpreterTester::construct(TestWithIsolate::i_isolate(self), code_snippet, FUNCTION_NAME.p().cast())
        );
        rt::local!(InterpreterCallableUndefinedReceiverObjectHandle, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiverObjectHandle, 2>());
        // Test passing different types.
        let mut inputs: [Ptr<i8>; 5] = [c"-1.77".p(), c"-40.333".p(), c"0.01".p(), c"55.77e5".p(), c"2.01".p()];
        let mut i: usize = 0;
        while i < arraysize!(inputs) {
            let mut j: usize = 0;
            while j < arraysize!(inputs) {
                let lhs =
                    string_to_double(*inputs.p().cast::<Ptr<i8>>().add(i), ConversionFlag::NO_CONVERSION_FLAG, 0.0);
                let rhs =
                    string_to_double(*inputs.p().cast::<Ptr<i8>>().add(j), ConversionFlag::NO_CONVERSION_FLAG, 0.0);
                let lhs_obj = Handle::<Object>::from_handle_number(factory.new_number_young(lhs));
                let rhs_obj = Handle::<Object>::from_handle(
                    factory.new_string_from_ascii_checked(*inputs.p().cast::<Ptr<i8>>().add(j), AllocationType::Young),
                );
                let return_value = DirectHandle::<Object, Handle<Object>>::from_handle(
                    callable.call(lhs_obj, rhs_obj).to_handle_checked_2(),
                );
                check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                check_eq!(Object::boolean_value(return_value.deref_object(), TestWithIsolate::i_isolate(self)), compare_c_f64(TokenValue::NotEqStrict, lhs, rhs, true), c"Object::BooleanValue(*return_value, i_isolate()) == CompareC(Token::kNotEqStrict, lhs, rhs, true)");
                j += 1;
            }
            i += 1;
        }
        // Test passing string types.
        let mut inputs_str: [Ptr<i8>; 6] =
            [c"A".p(), c"abc".p(), c"z".p(), Ptr::new(rt::EMPTY.as_ptr()), c"Foo!".p(), c"Foo".p()];
        let mut i: usize = 0;
        while i < arraysize!(inputs_str) {
            let mut j: usize = 0;
            while j < arraysize!(inputs_str) {
                let lhs_obj = Handle::<Object>::from_handle(
                    factory
                        .new_string_from_ascii_checked(*inputs_str.p().cast::<Ptr<i8>>().add(i), AllocationType::Young),
                );
                let rhs_obj = Handle::<Object>::from_handle(
                    factory
                        .new_string_from_ascii_checked(*inputs_str.p().cast::<Ptr<i8>>().add(j), AllocationType::Young),
                );
                let return_value = DirectHandle::<Object, Handle<Object>>::from_handle(
                    callable.call(lhs_obj, rhs_obj).to_handle_checked_2(),
                );
                check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                check_eq!(Object::boolean_value(return_value.deref_object(), TestWithIsolate::i_isolate(self)), compare_c_str(TokenValue::NotEqStrict, *inputs_str.p().cast::<Ptr<i8>>().add(i), *inputs_str.p().cast::<Ptr<i8>>().add(j), false), c"Object::BooleanValue(*return_value, i_isolate()) == CompareC(Token::kNotEqStrict, inputs_str[i], inputs_str[j])");
                j += 1;
            }
            i += 1;
        }
        // Test passing doubles.
        let mut inputs_number: [f64; 7] = [f64::MIN_POSITIVE, f64::MAX, -0.001, 0.01, 0.1000001, 1e99, -1e-99];
        let mut i: usize = 0;
        while i < arraysize!(inputs_number) {
            let mut j: usize = 0;
            while j < arraysize!(inputs_number) {
                let lhs_obj = Handle::<Object>::from_handle_number(
                    factory.new_number_young(*inputs_number.p().cast::<f64>().add(i)),
                );
                let rhs_obj = Handle::<Object>::from_handle_number(
                    factory.new_number_young(*inputs_number.p().cast::<f64>().add(j)),
                );
                let return_value = DirectHandle::<Object, Handle<Object>>::from_handle(
                    callable.call(lhs_obj, rhs_obj).to_handle_checked_2(),
                );
                check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                check_eq!(Object::boolean_value(return_value.deref_object(), TestWithIsolate::i_isolate(self)), compare_c_f64(TokenValue::NotEqStrict, *inputs_number.p().cast::<f64>().add(i), *inputs_number.p().cast::<f64>().add(j), false), c"Object::BooleanValue(*return_value, i_isolate()) == CompareC(Token::kNotEqStrict, inputs_number[i], inputs_number[j])");
                j += 1;
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_STRICT_NOT_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_strict_not_equal_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_STRICT_NOT_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterStrictNotEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1932)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1932), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1932), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterStrictNotEqualTest>(TestFactoryImpl::<InterpreterTestInterpreterStrictNotEqualTest>::new_interpreter_test_interpreter_strict_not_equal_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterStrictNotEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_STRICT_NOT_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterStrictNotEqualTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterStrictNotEqualTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterStrictNotEqualTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterStrictNotEqualTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterStrictNotEqualTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterStrictNotEqualTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterStrictNotEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_STRICT_NOT_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterStrictNotEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterStrictNotEqualTestVtable {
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
pub struct InterpreterTestInterpreterCompareTypeOfTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterCompareTypeOfTest, base: InterpreterTest);

impl InterpreterTestInterpreterCompareTypeOfTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut inputs: [pair<Handle<Object>, LiteralFlag>; 12] = [
            pair::<Handle<Object>, LiteralFlag>::with_u1_move::<_, Smi>(
                handle::<_, Handle<Smi>>(Smi::from_int(24), TestWithIsolate::i_isolate(self)),
                LiteralFlag::Number,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move::<_, Number>(
                factory.new_number_young(2.5),
                LiteralFlag::Number,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move::<_, String>(
                factory.new_string_from_ascii_checked(c"foo".p(), AllocationType::Young),
                LiteralFlag::String,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move::<_, String>(
                factory
                    .new_cons_string_left_handle(
                        factory.new_string_from_ascii_checked(c"foo".p(), AllocationType::Young),
                        factory.new_string_from_ascii_checked(c"bar".p(), AllocationType::Young),
                        AllocationType::Young,
                    )
                    .to_handle_checked(),
                LiteralFlag::String,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move::<_, InternalizedString>(
                factory.prototype_string(),
                LiteralFlag::String,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move::<_, Symbol>(
                factory.new_symbol(AllocationType::Old),
                LiteralFlag::Symbol,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move::<_, True>(factory.true_value(), LiteralFlag::Boolean),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move::<_, False>(factory.false_value(), LiteralFlag::Boolean),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move::<_, Undefined>(
                factory.undefined_value(),
                LiteralFlag::Undefined,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move::<_, JSAny>(
                InterpreterTester::new_object(c"(function() { return function() {}; })();".p()),
                LiteralFlag::Function,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move::<_, JSAny>(
                InterpreterTester::new_object(c"new Object();".p()),
                LiteralFlag::Object,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move::<_, Null>(factory.null_value(), LiteralFlag::Object),
        ];
        let mut l: usize = 0;
        while l < rt::len(TEST_BODY_LITERALS.p()) {
            'next: {
                let literal_flag = *TEST_BODY_LITERALS.p().cast::<LiteralFlag>().add(l);
                if matches!(literal_flag, LiteralFlag::Other) {
                    break 'next;
                }
                rt::object!(
                    builder = BytecodeArrayBuilder::construct_with_zone(
                        self.zone(),
                        2,
                        0,
                        Ptr::null(),
                        RecordingMode::RECORD_SOURCE_POSITIONS
                    )
                );
                builder
                    .load_accumulator_with_register(builder.parameter(0))
                    .compare_type_of(*TEST_BODY_LITERALS.p().cast::<LiteralFlag>().add(l))
                    .return_();
                let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
                rt::object!(
                    tester = InterpreterTester::construct_with_bytecode(
                        TestWithIsolate::i_isolate(self),
                        bytecode_array,
                        MaybeHandle::new(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiverObject, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiverObject, 1>());
                let mut i: usize = 0;
                while i < arraysize!(inputs) {
                    let return_value = DirectHandle::<Object, Handle<Object>>::from_handle(
                        callable
                            .call(inputs.p().cast::<pair<Handle<Object>, LiteralFlag>>().add(i).first)
                            .to_handle_checked_2(),
                    );
                    check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                    check_eq!(
                        Object::boolean_value(return_value.deref_object(), TestWithIsolate::i_isolate(self)),
                        (inputs.p().cast::<pair<Handle<Object>, LiteralFlag>>().add(i).second == literal_flag),
                        c"Object::BooleanValue(*return_value, i_isolate()) == inputs[i].second == literal_flag"
                    );
                    i += 1;
                }
            }
            l += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COMPARE_TYPE_OF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_compare_type_of_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COMPARE_TYPE_OF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterCompareTypeOf".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1999)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1999), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 1999), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterCompareTypeOfTest>(TestFactoryImpl::<InterpreterTestInterpreterCompareTypeOfTest>::new_interpreter_test_interpreter_compare_type_of_test())).0).release().cast())
    };
}

pub static TEST_BODY_LITERALS: rt::Const<[LiteralFlag; 9]> = rt::Const::new([
    LiteralFlag::Number,
    LiteralFlag::String,
    LiteralFlag::Symbol,
    LiteralFlag::Boolean,
    LiteralFlag::BigInt,
    LiteralFlag::Undefined,
    LiteralFlag::Function,
    LiteralFlag::Object,
    LiteralFlag::Other,
]);

impl InterpreterTestInterpreterCompareTypeOfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_COMPARE_TYPE_OF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCompareTypeOfTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterCompareTypeOfTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterCompareTypeOfTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterCompareTypeOfTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterCompareTypeOfTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterCompareTypeOfTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterCompareTypeOfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_COMPARE_TYPE_OF_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterCompareTypeOfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterCompareTypeOfTestVtable {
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
pub struct InterpreterTestInterpreterInstanceOfTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterInstanceOfTest, base: InterpreterTest);

impl InterpreterTestInterpreterInstanceOfTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let name = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(c"cons".p(), AllocationType::Young),
        );
        let func = factory.new_function_for_testing(name);
        let instance = factory.new_js_object(
            DirectHandle::from_handle(func),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        let other = Handle::<Object>::from_handle_number(factory.new_number_young(3.3333));
        let mut cases: [Handle<Object>; 2] = [cast::<Object, JSObject, _, Handle<Object>>(instance), other];
        let mut i: usize = 0;
        while i < arraysize!(cases) {
            {
                let expected_value = i == 0;
                rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
                rt::object!(
                    builder = BytecodeArrayBuilder::construct_with_zone(
                        self.zone(),
                        1,
                        1,
                        feedback_spec,
                        RecordingMode::RECORD_SOURCE_POSITIONS
                    )
                );
                let r0 = Register::new(0);
                let case_entry = builder.allocate_deferred_constant_pool_entry();
                builder.set_deferred_constant_pool_entry(case_entry, *cases.p().cast::<Handle<Object>>().add(i));
                builder.load_constant_pool_entry(case_entry).store_accumulator_in_register(r0);
                let slot = feedback_spec.add_instance_of_slot();
                let metadata = FeedbackMetadata::make_isolate(TestWithIsolate::i_isolate(self), feedback_spec);
                let func_entry = builder.allocate_deferred_constant_pool_entry();
                builder.set_deferred_constant_pool_entry(func_entry, Handle::from_handle(func));
                builder
                    .load_constant_pool_entry(func_entry)
                    .compare_operation(TokenValue::InstanceOf, r0, get_index(slot))
                    .return_();
                let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
                let return_value = self.run_bytecode(bytecode_array, MaybeHandle::from_handle(metadata));
                check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                check_eq!(
                    Object::boolean_value(return_value.deref_object(), TestWithIsolate::i_isolate(self)),
                    expected_value,
                    c"Object::BooleanValue(*return_value, i_isolate()) == expected_value"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_INSTANCE_OF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_instance_of_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_INSTANCE_OF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterInstanceOf".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2052)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2052), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2052), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterInstanceOfTest>(TestFactoryImpl::<InterpreterTestInterpreterInstanceOfTest>::new_interpreter_test_interpreter_instance_of_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterInstanceOfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_INSTANCE_OF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterInstanceOfTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterInstanceOfTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterInstanceOfTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterInstanceOfTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterInstanceOfTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterInstanceOfTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterInstanceOfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_INSTANCE_OF_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterInstanceOfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterInstanceOfTestVtable {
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
pub struct InterpreterTestInterpreterTestInTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterTestInTest, base: InterpreterTest);

impl InterpreterTestInterpreterTestInTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        // Allocate an array
        let array = factory.new_js_array(0, ElementsKind::PACKED_SMI_ELEMENTS, AllocationType::Young);
        // Check for these properties on the array object
        let mut properties: [Ptr<i8>; 4] = [c"length".p(), c"fuzzle".p(), c"x".p(), c"0".p()];
        let mut i: usize = 0;
        while i < arraysize!(properties) {
            {
                rt::object!(
                    ast_factory = AstValueFactory::construct(
                        self.zone(),
                        TestWithIsolate::i_isolate(self).ast_string_constants(),
                        HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
                    )
                );
                let expected_value = i == 0;
                rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
                rt::object!(
                    builder = BytecodeArrayBuilder::construct_with_zone(
                        self.zone(),
                        1,
                        1,
                        feedback_spec,
                        RecordingMode::RECORD_SOURCE_POSITIONS
                    )
                );
                let r0 = Register::new(0);
                builder
                    .load_literal_ast_raw_string(
                        ast_factory.get_one_byte_string_str(*properties.p().cast::<Ptr<i8>>().add(i)),
                    )
                    .store_accumulator_in_register(r0);
                let slot = feedback_spec.add_keyed_has_ic_slot();
                let metadata = FeedbackMetadata::make_isolate(TestWithIsolate::i_isolate(self), feedback_spec);
                let array_entry = builder.allocate_deferred_constant_pool_entry();
                builder.set_deferred_constant_pool_entry(array_entry, Handle::from_handle(array));
                builder
                    .load_constant_pool_entry(array_entry)
                    .compare_operation(TokenValue::In, r0, get_index(slot))
                    .return_();
                ast_factory.internalize(TestWithIsolate::i_isolate(self));
                let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
                let return_value = self.run_bytecode(bytecode_array, MaybeHandle::from_handle(metadata));
                check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                check_eq!(
                    Object::boolean_value(return_value.deref_object(), TestWithIsolate::i_isolate(self)),
                    expected_value,
                    c"Object::BooleanValue(*return_value, i_isolate()) == expected_value"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_TEST_IN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_test_in_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_TEST_IN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterTestIn".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2086)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2086), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2086), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterTestInTest>(TestFactoryImpl::<InterpreterTestInterpreterTestInTest>::new_interpreter_test_interpreter_test_in_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterTestInTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_TEST_IN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterTestInTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterTestInTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterTestInTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterTestInTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterTestInTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterTestInTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterTestInTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_TEST_IN_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterTestInTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterTestInTestVtable {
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
pub struct InterpreterTestInterpreterUnaryNotTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterUnaryNotTest, base: InterpreterTest);

impl InterpreterTestInterpreterUnaryNotTest {
    pub unsafe fn test_body(&self) {
        for i in 1..10usize {
            let expected_value = (i & 1) == 1;
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    self.zone(),
                    1,
                    0,
                    Ptr::null(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            builder.load_false();
            for _ in 0..i {
                builder.logical_not(ToBooleanMode::AlreadyBoolean);
            }
            builder.return_();
            let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
            let return_value = self.run_bytecode(bytecode_array, MaybeHandle::new());
            check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
            check_eq!(
                Object::boolean_value(return_value.deref_object(), TestWithIsolate::i_isolate(self)),
                expected_value,
                c"Object::BooleanValue(*return_value, i_isolate()) == expected_value"
            );
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_UNARY_NOT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_unary_not_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_UNARY_NOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterUnaryNot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2123)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2123), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2123), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterUnaryNotTest>(TestFactoryImpl::<InterpreterTestInterpreterUnaryNotTest>::new_interpreter_test_interpreter_unary_not_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterUnaryNotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_UNARY_NOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterUnaryNotTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterUnaryNotTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterUnaryNotTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterUnaryNotTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterUnaryNotTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterUnaryNotTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterUnaryNotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_UNARY_NOT_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterUnaryNotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterUnaryNotTestVtable {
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
pub struct InterpreterTestInterpreterUnaryNotNonBooleanTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterUnaryNotNonBooleanTest, base: InterpreterTest);

impl InterpreterTestInterpreterUnaryNotNonBooleanTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                TestWithIsolate::i_isolate(self).ast_string_constants(),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(self))
            )
        );
        let mut object_type_tuples: [pair<LiteralForTest, bool>; 8] = [
            make_pair::<LiteralForTest, bool, _, _, LiteralForTest, bool>(
                LiteralForTest::from_literal_for_test_type(LiteralForTestType::Undefined),
                true,
            ),
            make_pair::<LiteralForTest, bool, _, _, LiteralForTest, bool>(
                LiteralForTest::from_literal_for_test_type(LiteralForTestType::Null),
                true,
            ),
            make_pair::<LiteralForTest, bool, _, _, LiteralForTest, bool>(
                LiteralForTest::from_literal_for_test_type(LiteralForTestType::False),
                true,
            ),
            make_pair::<LiteralForTest, bool, _, _, LiteralForTest, bool>(
                LiteralForTest::from_literal_for_test_type(LiteralForTestType::True),
                false,
            ),
            make_pair::<LiteralForTest, bool, _, _, LiteralForTest, bool>(LiteralForTest::from_f64(9.1), false),
            make_pair::<LiteralForTest, bool, _, _, LiteralForTest, bool>(LiteralForTest::from_i32(0), true),
            make_pair::<LiteralForTest, bool, _, _, LiteralForTest, bool>(
                LiteralForTest::new(ast_factory.get_one_byte_string_str(c"hello".p())),
                false,
            ),
            make_pair::<LiteralForTest, bool, _, _, LiteralForTest, bool>(
                LiteralForTest::new(ast_factory.get_one_byte_string_str(Ptr::new(rt::EMPTY.as_ptr()))),
                true,
            ),
        ];
        ast_factory.internalize(TestWithIsolate::i_isolate(self));
        let mut i: usize = 0;
        while i < arraysize!(object_type_tuples) {
            {
                rt::object!(
                    builder = BytecodeArrayBuilder::construct_with_zone(
                        self.zone(),
                        1,
                        0,
                        Ptr::null(),
                        RecordingMode::RECORD_SOURCE_POSITIONS
                    )
                );
                load_literal_for_test(
                    builder,
                    object_type_tuples.p().cast::<pair<LiteralForTest, bool>>().add(i).first.p(),
                );
                builder.logical_not(ToBooleanMode::ConvertToBoolean).return_();
                let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
                let return_value = self.run_bytecode(bytecode_array, MaybeHandle::new());
                check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                check_eq!(
                    Object::boolean_value(return_value.deref_object(), TestWithIsolate::i_isolate(self)),
                    object_type_tuples.p().cast::<pair<LiteralForTest, bool>>().add(i).second,
                    c"Object::BooleanValue(*return_value, i_isolate()) == object_type_tuples[i].second"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_UNARY_NOT_NON_BOOLEAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_unary_not_non_boolean_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_UNARY_NOT_NON_BOOLEAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterUnaryNotNonBoolean".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2140)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2140), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2140), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterUnaryNotNonBooleanTest>(TestFactoryImpl::<InterpreterTestInterpreterUnaryNotNonBooleanTest>::new_interpreter_test_interpreter_unary_not_non_boolean_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterUnaryNotNonBooleanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_UNARY_NOT_NON_BOOLEAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterUnaryNotNonBooleanTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterUnaryNotNonBooleanTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterUnaryNotNonBooleanTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterUnaryNotNonBooleanTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterUnaryNotNonBooleanTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterUnaryNotNonBooleanTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterUnaryNotNonBooleanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_UNARY_NOT_NON_BOOLEAN_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterUnaryNotNonBooleanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterUnaryNotNonBooleanTestVtable {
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
pub struct InterpreterTestInterpreterTypeofTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterTypeofTest, base: InterpreterTest);

impl InterpreterTestInterpreterTypeofTest {
    pub unsafe fn test_body(&self) {
        let mut typeof_vals: [pair<Ptr<i8>, Ptr<i8>>; 8] = [
            make_pair_i8::<25, 10>(
                Ptr::new(rt::literal(b"return typeof undefined;\0")),
                Ptr::new(rt::literal(b"undefined\0")),
            ),
            make_pair_i8::<20, 7>(Ptr::new(rt::literal(b"return typeof null;\0")), Ptr::new(rt::literal(b"object\0"))),
            make_pair_i8::<20, 8>(Ptr::new(rt::literal(b"return typeof true;\0")), Ptr::new(rt::literal(b"boolean\0"))),
            make_pair_i8::<21, 8>(
                Ptr::new(rt::literal(b"return typeof false;\0")),
                Ptr::new(rt::literal(b"boolean\0")),
            ),
            make_pair_i8::<19, 7>(Ptr::new(rt::literal(b"return typeof 9.1;\0")), Ptr::new(rt::literal(b"number\0"))),
            make_pair_i8::<20, 7>(Ptr::new(rt::literal(b"return typeof 7771;\0")), Ptr::new(rt::literal(b"number\0"))),
            make_pair_i8::<23, 7>(
                Ptr::new(rt::literal(b"return typeof 'hello';\0")),
                Ptr::new(rt::literal(b"string\0")),
            ),
            make_pair_i8::<34, 10>(
                Ptr::new(rt::literal(b"return typeof global_unallocated;\0")),
                Ptr::new(rt::literal(b"undefined\0")),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(typeof_vals) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        typeof_vals.p().cast::<pair<Ptr<i8>, Ptr<i8>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value = <DirectHandle<String>>::from_handle(cast::<String, Object, _, Handle_2<String>>(
                    callable.call().to_handle_checked_2(),
                ));
                rt::scoped!(
                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                    actual = return_value.to_c_string(Ptr::null())
                );
                check_eq!(
                    strcmp(actual.index(0).raw(), typeof_vals.p().cast::<pair<Ptr<i8>, Ptr<i8>>>().add(i).second.raw()),
                    0,
                    c"strcmp(&actual[0], typeof_vals[i].second) == 0"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_TYPEOF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_typeof_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_TYPEOF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterTypeof".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2170)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2170), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2170), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterTypeofTest>(TestFactoryImpl::<InterpreterTestInterpreterTypeofTest>::new_interpreter_test_interpreter_typeof_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterTypeofTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_TYPEOF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterTypeofTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterTypeofTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterTypeofTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterTypeofTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterTypeofTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterTypeofTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterTypeofTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_TYPEOF_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterTypeofTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterTypeofTestVtable {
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
pub struct InterpreterTestInterpreterCallRuntimeTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterCallRuntimeTest, base: InterpreterTest);

impl InterpreterTestInterpreterCallRuntimeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                2,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let args = builder.register_allocator_mut().new_register_list(2);
        builder
            .load_literal(Smi::from_int(15))
            .store_accumulator_in_register(args.index(0))
            .load_literal(Smi::from_int(40))
            .store_accumulator_in_register(args.index(1))
            .call_runtime_with_args(FunctionId::Add, args)
            .return_();
        let bytecode_array = builder.to_bytecode_array(TestWithIsolate::i_isolate(self));
        let return_val = self.run_bytecode(bytecode_array, MaybeHandle::new());
        let _cmp = cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(55));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(55)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CALL_RUNTIME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_call_runtime_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CALL_RUNTIME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterCallRuntime".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2194)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2194), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2194), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterCallRuntimeTest>(TestFactoryImpl::<InterpreterTestInterpreterCallRuntimeTest>::new_interpreter_test_interpreter_call_runtime_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterCallRuntimeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CALL_RUNTIME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCallRuntimeTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterCallRuntimeTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterCallRuntimeTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterCallRuntimeTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterCallRuntimeTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterCallRuntimeTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterCallRuntimeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CALL_RUNTIME_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterCallRuntimeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterCallRuntimeTestVtable {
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
pub struct InterpreterTestInterpreterFunctionLiteralTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterFunctionLiteralTest, base: InterpreterTest);

impl InterpreterTestInterpreterFunctionLiteralTest {
    pub unsafe fn test_body(&self) {
        // Test calling a function literal.
        let mut source = rt::room!(string);
        {
            rt::object!(string, t = InterpreterTester::function_name());
            rt::object!(string, t_2 = add_str(c"function ".p(), t));
            add_string(source.p(), t_2, c"(a) {\n  return (function(x){ return x + 2; })(a);\n}".p());
        }
        let _source = rt::guard(source.p());
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(self),
                source.c_str(),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableUndefinedReceiverObject, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiverObject, 1>());
        let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
            callable
                .call(Handle::from_handle_smi(Handle::<Smi>::with_object_smi(
                    Smi::from_int(3),
                    TestWithIsolate::i_isolate(self),
                )))
                .to_handle_checked_2(),
        );
        let _cmp = cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(5));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(5)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_FUNCTION_LITERAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_function_literal_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_FUNCTION_LITERAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterFunctionLiteral".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2210)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2210), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2210), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterFunctionLiteralTest>(TestFactoryImpl::<InterpreterTestInterpreterFunctionLiteralTest>::new_interpreter_test_interpreter_function_literal_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterFunctionLiteralTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_FUNCTION_LITERAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterFunctionLiteralTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterFunctionLiteralTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterFunctionLiteralTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterFunctionLiteralTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterFunctionLiteralTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterFunctionLiteralTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterFunctionLiteralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_FUNCTION_LITERAL_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterFunctionLiteralTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterFunctionLiteralTestVtable {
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
pub struct InterpreterTestInterpreterRegExpLiteralsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterRegExpLiteralsTest, base: InterpreterTest);

impl InterpreterTestInterpreterRegExpLiteralsTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut literals: [pair<Ptr<i8>, Handle<Object>>; 5] = [
            pair::<Ptr<i8>, Handle<Object>>::from_pair_null(make_pair::<
                Ptr<[i8; 32]>,
                Handle_2<Null>,
                Ptr<[i8; 32]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return /abd/.exec('cccabbdd');\n\0")),
                factory.null_value(),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 36]>,
                Handle_2<String>,
                Ptr<[i8; 36]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return /ab+d/.exec('cccabbdd')[0];\n\0")),
                factory.new_string_from_static_chars::<5>(Ptr::new(rt::literal(b"abbd\0")), AllocationType::Young),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 33]>,
                Handle_2<String>,
                Ptr<[i8; 33]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return /AbC/i.exec('ssaBC')[0];\n\0")),
                factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"aBC\0")), AllocationType::Young),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 34]>,
                Handle_2<String>,
                Ptr<[i8; 34]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return 'ssaBC'.match(/AbC/i)[0];\n\0")),
                factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"aBC\0")), AllocationType::Young),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 41]>,
                Handle_2<String>,
                Ptr<[i8; 41]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return 'ssaBCtAbC'.match(/(AbC)/gi)[1];\n\0")),
                factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"AbC\0")), AllocationType::Young),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(literals) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        literals.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        literals.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *literals[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_REGEXP_LITERALS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_regexp_literals_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_REGEXP_LITERALS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterRegExpLiterals".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2224)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2224), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2224), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterRegExpLiteralsTest>(TestFactoryImpl::<InterpreterTestInterpreterRegExpLiteralsTest>::new_interpreter_test_interpreter_regexp_literals_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterRegExpLiteralsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_REGEXP_LITERALS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterRegExpLiteralsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterRegExpLiteralsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterRegExpLiteralsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterRegExpLiteralsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterRegExpLiteralsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterRegExpLiteralsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterRegExpLiteralsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_REGEXP_LITERALS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterRegExpLiteralsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterRegExpLiteralsTestVtable {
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
pub struct InterpreterTestInterpreterArrayLiteralsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterArrayLiteralsTest, base: InterpreterTest);

impl InterpreterTestInterpreterArrayLiteralsTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut literals: [pair<Ptr<i8>, Handle<Object>>; 6] = [
            pair::<Ptr<i8>, Handle<Object>>::from_pair_undefined(make_pair::<
                Ptr<[i8; 15]>,
                Handle_2<Undefined>,
                Ptr<[i8; 15]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return [][0];\n\0")),
                factory.undefined_value(),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 22]>,
                Handle<Smi>,
                Ptr<[i8; 22]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return [1, 3, 2][1];\n\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(3), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 28]>,
                Handle_2<String>,
                Ptr<[i8; 28]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return ['a', 'b', 'c'][2];\n\0")),
                factory.new_string_from_static_chars::<2>(Ptr::new(rt::literal(b"c\0")), AllocationType::Young),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 50]>,
                Handle<Smi>,
                Ptr<[i8; 50]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 100; return [a, a + 1, a + 2, a + 3][2];\n\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(102), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 44]>,
                Handle_2<String>,
                Ptr<[i8; 44]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return [[1, 2, 3], ['a', 'b', 'c']][1][0];\n\0")),
                factory.new_string_from_static_chars::<2>(Ptr::new(rt::literal(b"a\0")), AllocationType::Young),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 54]>,
                Handle_2<String>,
                Ptr<[i8; 54]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var t = 't'; return [[t, t + 'est'], [1 + t]][0][1];\n\0")),
                factory.new_string_from_static_chars::<5>(Ptr::new(rt::literal(b"test\0")), AllocationType::Young),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(literals) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        literals.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        literals.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *literals[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_ARRAY_LITERALS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_array_literals_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_ARRAY_LITERALS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterArrayLiterals".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2249)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2249), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2249), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterArrayLiteralsTest>(TestFactoryImpl::<InterpreterTestInterpreterArrayLiteralsTest>::new_interpreter_test_interpreter_array_literals_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterArrayLiteralsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_ARRAY_LITERALS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterArrayLiteralsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterArrayLiteralsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterArrayLiteralsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterArrayLiteralsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterArrayLiteralsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterArrayLiteralsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterArrayLiteralsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_ARRAY_LITERALS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterArrayLiteralsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterArrayLiteralsTestVtable {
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
pub struct InterpreterTestInterpreterObjectLiteralsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterObjectLiteralsTest, base: InterpreterTest);

impl InterpreterTestInterpreterObjectLiteralsTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut literals: [pair<Ptr<i8>, Handle<Object>>; 14] = [pair::<Ptr<i8>, Handle<Object>>::from_pair_undefined(make_pair::<Ptr<[i8; 17]>, Handle_2<Undefined>, Ptr<[i8; 17]>, _, _, _>(Ptr::new(rt::literal(b"return { }.name;\0")), factory.undefined_value())), pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<Ptr<[i8; 42]>, Handle_2<String>, Ptr<[i8; 42]>, _, _, _>(Ptr::new(rt::literal(b"return { name: 'string', val: 9.2 }.name;\0")), factory.new_string_from_static_chars::<7>(Ptr::new(rt::literal(b"string\0")), AllocationType::Young))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 51]>, Handle<Smi>, Ptr<[i8; 51]>, _, _, _>(Ptr::new(rt::literal(b"var a = 15; return { name: 'string', val: a }.val;\0")), handle::<_, Handle<Smi>>(Smi::from_int(15), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 46]>, Handle<Smi>, Ptr<[i8; 46]>, _, _, _>(Ptr::new(rt::literal(b"var a = 5; return { val: a, val: a + 1 }.val;\0")), handle::<_, Handle<Smi>>(Smi::from_int(6), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<Ptr<[i8; 54]>, Handle_2<String>, Ptr<[i8; 54]>, _, _, _>(Ptr::new(rt::literal(b"return { func: function() { return 'test' } }.func();\0")), factory.new_string_from_static_chars::<5>(Ptr::new(rt::literal(b"test\0")), AllocationType::Young))), pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<Ptr<[i8; 52]>, Handle_2<String>, Ptr<[i8; 52]>, _, _, _>(Ptr::new(rt::literal(b"return { func(a) { return a + 'st'; } }.func('te');\0")), factory.new_string_from_static_chars::<5>(Ptr::new(rt::literal(b"test\0")), AllocationType::Young))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 37]>, Handle<Smi>, Ptr<[i8; 37]>, _, _, _>(Ptr::new(rt::literal(b"return { get a() { return 22; } }.a;\0")), handle::<_, Handle<Smi>>(Smi::from_int(22), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<Ptr<[i8; 115]>, Handle_2<String>, Ptr<[i8; 115]>, _, _, _>(Ptr::new(rt::literal(b"var a = { get b() { return this.x + 't'; },\n          set b(val) { this.x = val + 's' } };\na.b = 'te';\nreturn a.b;\0")), factory.new_string_from_static_chars::<5>(Ptr::new(rt::literal(b"test\0")), AllocationType::Young))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 33]>, Handle<Smi>, Ptr<[i8; 33]>, _, _, _>(Ptr::new(rt::literal(b"var a = 123; return { 1: a }[1];\0")), handle::<_, Handle<Smi>>(Smi::from_int(123), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_null(make_pair::<Ptr<[i8; 51]>, Handle_2<Null>, Ptr<[i8; 51]>, _, _, _>(Ptr::new(rt::literal(b"return Object.getPrototypeOf({ __proto__: null });\0")), factory.null_value())), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 40]>, Handle<Smi>, Ptr<[i8; 40]>, _, _, _>(Ptr::new(rt::literal(b"var a = 'test'; return { [a]: 1 }.test;\0")), handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<Ptr<[i8; 56]>, Handle_2<String>, Ptr<[i8; 56]>, _, _, _>(Ptr::new(rt::literal(b"var a = 'test'; return { b: a, [a]: a + 'ing' }['test']\0")), factory.new_string_from_static_chars::<8>(Ptr::new(rt::literal(b"testing\0")), AllocationType::Young))), pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<Ptr<[i8; 101]>, Handle_2<String>, Ptr<[i8; 101]>, _, _, _>(Ptr::new(rt::literal(b"var a = 'proto_str';\nvar b = { [a]: 1, __proto__: { var : a } };\nreturn Object.getPrototypeOf(b).var\0")), factory.new_string_from_static_chars::<10>(Ptr::new(rt::literal(b"proto_str\0")), AllocationType::Young))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 68]>, Handle<Smi>, Ptr<[i8; 68]>, _, _, _>(Ptr::new(rt::literal(b"var n = 'name';\nreturn { [n]: 'val', get a() { return 987 } }['a'];\0")), handle::<_, Handle<Smi>>(Smi::from_int(987), TestWithIsolate::i_isolate(self))))];
        let mut i: usize = 0;
        while i < arraysize!(literals) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        literals.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        literals.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *literals[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_OBJECT_LITERALS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_object_literals_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_OBJECT_LITERALS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterObjectLiterals".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2275)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2275), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2275), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterObjectLiteralsTest>(TestFactoryImpl::<InterpreterTestInterpreterObjectLiteralsTest>::new_interpreter_test_interpreter_object_literals_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterObjectLiteralsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_OBJECT_LITERALS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterObjectLiteralsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterObjectLiteralsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterObjectLiteralsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterObjectLiteralsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterObjectLiteralsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterObjectLiteralsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterObjectLiteralsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_OBJECT_LITERALS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterObjectLiteralsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterObjectLiteralsTestVtable {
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
pub struct InterpreterTestInterpreterConstructTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterConstructTest, base: InterpreterTest);

impl InterpreterTestInterpreterConstructTest {
    pub unsafe fn test_body(&self) {
        let mut source = rt::room!(string);
        {
            rt::object!(string, t = InterpreterTester::function_name());
            rt::object!(string, t_2 = add_str(c"function counter() { this.count = 0; }\nfunction ".p(), t));
            add_string(source.p(), t_2, c"() {\n  var c = new counter();\n  return c.count;\n}".p());
        }
        let _source = rt::guard(source.p());
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(self),
                source.c_str(),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
        let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
        let _cmp = cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::zero());
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::zero()");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONSTRUCT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_construct_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONSTRUCT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterConstruct".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2324)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2324), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2324), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterConstructTest>(TestFactoryImpl::<InterpreterTestInterpreterConstructTest>::new_interpreter_test_interpreter_construct_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterConstructTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CONSTRUCT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConstructTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterConstructTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterConstructTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterConstructTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterConstructTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterConstructTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterConstructTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CONSTRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterConstructTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterConstructTestVtable {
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
pub struct InterpreterTestInterpreterConstructWithArgumentTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterConstructWithArgumentTest, base: InterpreterTest);

impl InterpreterTestInterpreterConstructWithArgumentTest {
    pub unsafe fn test_body(&self) {
        let mut source = rt::room!(string);
        {
            rt::object!(string, t = InterpreterTester::function_name());
            rt::object!(
                string,
                t_2 = add_str(c"function counter(arg0) { this.count = 17; this.x = arg0; }\nfunction ".p(), t)
            );
            add_string(source.p(), t_2, c"() {\n  var c = new counter(3);\n  return c.x;\n}".p());
        }
        let _source = rt::guard(source.p());
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(self),
                source.c_str(),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
        let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
        let _cmp = cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(3));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(3)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONSTRUCT_WITH_ARGUMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_construct_with_argument_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONSTRUCT_WITH_ARGUMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterConstructWithArgument".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2340)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2340), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2340), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterConstructWithArgumentTest>(TestFactoryImpl::<InterpreterTestInterpreterConstructWithArgumentTest>::new_interpreter_test_interpreter_construct_with_argument_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterConstructWithArgumentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CONSTRUCT_WITH_ARGUMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConstructWithArgumentTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterConstructWithArgumentTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterConstructWithArgumentTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterConstructWithArgumentTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterConstructWithArgumentTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterConstructWithArgumentTest),
    pub setup:
        unsafe fn(*mut InterpreterTestInterpreterConstructWithArgumentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CONSTRUCT_WITH_ARGUMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterConstructWithArgumentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterConstructWithArgumentTestVtable {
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
pub struct InterpreterTestInterpreterConstructWithArgumentsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterConstructWithArgumentsTest, base: InterpreterTest);

impl InterpreterTestInterpreterConstructWithArgumentsTest {
    pub unsafe fn test_body(&self) {
        let mut source = rt::room!(string);
        {
            rt::object!(string, t = InterpreterTester::function_name());
            rt::object!(
                string,
                t_2 = add_str(
                    c"function counter(arg0, arg1) {\n  this.count = 7; this.x = arg0; this.y = arg1;\n}\nfunction "
                        .p(),
                    t
                )
            );
            add_string(source.p(), t_2, c"() {\n  var c = new counter(3, 5);\n  return c.count + c.x + c.y;\n}".p());
        }
        let _source = rt::guard(source.p());
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(self),
                source.c_str(),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
        let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
        let _cmp = cmp_eq_impl_smi_smi(cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()), Smi::from_int(15));
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(15)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONSTRUCT_WITH_ARGUMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_construct_with_arguments_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONSTRUCT_WITH_ARGUMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterConstructWithArguments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2356)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2356), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2356), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterConstructWithArgumentsTest>(TestFactoryImpl::<InterpreterTestInterpreterConstructWithArgumentsTest>::new_interpreter_test_interpreter_construct_with_arguments_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterConstructWithArgumentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CONSTRUCT_WITH_ARGUMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConstructWithArgumentsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterConstructWithArgumentsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterConstructWithArgumentsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterConstructWithArgumentsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterConstructWithArgumentsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterConstructWithArgumentsTest),
    pub setup:
        unsafe fn(*mut InterpreterTestInterpreterConstructWithArgumentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CONSTRUCT_WITH_ARGUMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterConstructWithArgumentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterConstructWithArgumentsTestVtable {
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
pub struct InterpreterTestInterpreterContextVariablesTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterContextVariablesTest, base: InterpreterTest);

impl InterpreterTestInterpreterContextVariablesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(unique_vars = ostringstream::construct());
        for i in 0..250i32 {
            print_str(print_str(unique_vars.cast(), c"var a".p()).shl_i32(i), c" = 0;".p());
        }
        rt::local!(context_vars, [pair<string, Handle<Object>>; 6]);
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            let mut t_4 = rt::room!(Handle<Smi>);
            let mut t_5 = make_pair::<Ptr<[i8; 44]>, Handle<Smi>, Ptr<[i8; 44]>, _, Ptr<i8>, Handle<Smi>>(
                Ptr::new(rt::literal(b"var a; (function() { a = 1; })(); return a;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            );
            *context_vars.cast::<pair<string, Handle<Object>>>().m() =
                pair::<string, Handle<Object>>::from_pair(t_5.p());
            let mut t_6 = make_pair::<Ptr<[i8; 45]>, Handle<Smi>, Ptr<[i8; 45]>, _, Ptr<i8>, Handle<Smi>>(
                Ptr::new(rt::literal(b"var a = 10; (function() { a; })(); return a;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(10), TestWithIsolate::i_isolate(self)),
            );
            *context_vars.cast::<pair<string, Handle<Object>>>().add(1).m() =
                pair::<string, Handle<Object>>::from_pair(t_6.p());
            let mut t_7 = make_pair::<Ptr<[i8; 65]>, Handle<Smi>, Ptr<[i8; 65]>, _, Ptr<i8>, Handle<Smi>>(
                Ptr::new(rt::literal(b"var a = 20; var b = 30;\nreturn (function() { return a + b; })();\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(50), TestWithIsolate::i_isolate(self)),
            );
            *context_vars.cast::<pair<string, Handle<Object>>>().add(2).m() =
                pair::<string, Handle<Object>>::from_pair(t_7.p());
            let mut t_8 = make_pair::<Ptr<[i8; 81]>, Handle<Smi>, Ptr<[i8; 81]>, _, Ptr<i8>, Handle<Smi>>(
                Ptr::new(rt::literal(
                    b"'use strict'; let a = 1;\n{ let b = 2; return (function() { return a + b; })(); }\0",
                )),
                handle::<_, Handle<Smi>>(Smi::from_int(3), TestWithIsolate::i_isolate(self)),
            );
            *context_vars.cast::<pair<string, Handle<Object>>>().add(3).m() =
                pair::<string, Handle<Object>>::from_pair(t_8.p());
            let mut t_9 = make_pair::<Ptr<[i8; 89]>, Handle<Smi>, Ptr<[i8; 89]>, _, Ptr<i8>, Handle<Smi>>(
                Ptr::new(rt::literal(
                    b"'use strict'; let a = 10;\n{ let b = 20; var c = function() { [a, b] };\n  return a + b; }\0",
                )),
                handle::<_, Handle<Smi>>(Smi::from_int(30), TestWithIsolate::i_isolate(self)),
            );
            *context_vars.cast::<pair<string, Handle<Object>>>().add(4).m() =
                pair::<string, Handle<Object>>::from_pair(t_9.p());
            unique_vars.str(t.p());
            add_str(t_3.p(), c"'use strict';".p(), t.live());
            add_string(t_2.p(), t_3.live(), c"eval(); var b = 100; return b;".p());
            rt::object!(pair<string, Handle<Smi>>, t_10 = make_pair_2::<string, Handle<Smi>, string, Handle<Smi>, Ptr<string>>(t_2.live(), {
                t_4 = handle::<_, Handle<Smi>>(Smi::from_int(100), TestWithIsolate::i_isolate(self));
                t_4.p()
            }));
            *context_vars.cast::<pair<string, Handle<Object>>>().add(5).m() =
                pair::<string, Handle<Object>>::from_pair_smi(t_10);
        }
        let _context_vars = rt::guard(context_vars);
        let mut i: usize = 0;
        while i < rt::len(context_vars) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        context_vars.cast::<pair<string, Handle<Object>>>().add(i).first.c_str()
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        context_vars.cast::<pair<string, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *context_vars[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONTEXT_VARIABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_context_variables_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONTEXT_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterContextVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2374)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2374), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2374), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterContextVariablesTest>(TestFactoryImpl::<InterpreterTestInterpreterContextVariablesTest>::new_interpreter_test_interpreter_context_variables_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterContextVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CONTEXT_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterContextVariablesTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterContextVariablesTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterContextVariablesTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterContextVariablesTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterContextVariablesTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterContextVariablesTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterContextVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CONTEXT_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterContextVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterContextVariablesTestVtable {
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
pub struct InterpreterTestInterpreterContextParametersTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterContextParametersTest, base: InterpreterTest);

impl InterpreterTestInterpreterContextParametersTest {
    pub unsafe fn test_body(&self) {
        let mut context_params: [pair<Ptr<i8>, Handle<Object>>; 3] = [
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 40]>,
                Handle<Smi>,
                Ptr<[i8; 40]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return (function() { return arg1; })();\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 43]>,
                Handle<Smi>,
                Ptr<[i8; 43]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"(function() { arg1 = 4; })(); return arg1;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(4), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 53]>,
                Handle<Smi>,
                Ptr<[i8; 53]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"(function() { arg3 = arg2 - arg1; })(); return arg3;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(context_params) {
            {
                let mut source = rt::room!(string);
                {
                    rt::object!(string, t = InterpreterTester::function_name());
                    rt::object!(string, t_3 = add_str(c"function ".p(), t));
                    rt::object!(string, t_2 = add_string(t_3, c"(arg1, arg2, arg3) {".p()));
                    rt::object!(
                        string,
                        t_4 = add_string(t_2, context_params.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first)
                    );
                    add_string(source.p(), t_4, c"}".p());
                }
                let _source = rt::guard(source.p());
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiverObjectHandleObject, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiverObjectHandleObject, 3>());
                let a1 = Handle::<Object>::from_handle_smi(handle(Smi::from_int(1), TestWithIsolate::i_isolate(self)));
                let a2 = Handle::<Object>::from_handle_smi(handle(Smi::from_int(2), TestWithIsolate::i_isolate(self)));
                let a3 = Handle::<Object>::from_handle_smi(handle(Smi::from_int(3), TestWithIsolate::i_isolate(self)));
                let return_value = DirectHandle::<Object, Handle<Object>>::from_handle(
                    callable.call(a1, a2, a3).to_handle_checked_2(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        context_params.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *context_params[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONTEXT_PARAMETERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_context_parameters_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONTEXT_PARAMETERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterContextParameters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2410)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2410), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2410), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterContextParametersTest>(TestFactoryImpl::<InterpreterTestInterpreterContextParametersTest>::new_interpreter_test_interpreter_context_parameters_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterContextParametersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CONTEXT_PARAMETERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterContextParametersTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterContextParametersTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterContextParametersTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterContextParametersTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterContextParametersTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterContextParametersTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterContextParametersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CONTEXT_PARAMETERS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterContextParametersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterContextParametersTestVtable {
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
pub struct InterpreterTestInterpreterOuterContextVariablesTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterOuterContextVariablesTest, base: InterpreterTest);

impl InterpreterTestInterpreterOuterContextVariablesTest {
    pub unsafe fn test_body(&self) {
        let mut context_vars: [pair<Ptr<i8>, Handle<Object>>; 2] = [
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 28]>,
                Handle<Smi>,
                Ptr<[i8; 28]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return outerVar * innerArg;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(200), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 37]>,
                Handle<Smi>,
                Ptr<[i8; 37]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"outerVar = innerArg; return outerVar\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(20), TestWithIsolate::i_isolate(self)),
            )),
        ];
        rt::scoped!(
            string,
            header = string::with_value(
                c"function Outer() {  var outerVar = 10;  function Inner(innerArg) {    this.innerFunc = function() { "
                    .p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(string, footer = string::with_value(c"  }}  this.getInnerFunc = function() { return new Inner(20).innerFunc; }}var f = new Outer().getInnerFunc();".p(), rt::zeroed!(allocator<i8>)));
        let mut i: usize = 0;
        while i < arraysize!(context_vars) {
            {
                let mut source = rt::room!(string);
                {
                    rt::object!(
                        string,
                        t = add_string_copy(
                            header.p(),
                            context_vars.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                        )
                    );
                    add_string_string_copy(source.p(), t, footer.p());
                }
                let _source = rt::guard(source.p());
                rt::object!(
                    tester = InterpreterTester::construct(TestWithIsolate::i_isolate(self), source.c_str(), c"*".p())
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        context_vars.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *context_vars[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_OUTER_CONTEXT_VARIABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_outer_context_variables_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_OUTER_CONTEXT_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterOuterContextVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2436)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2436), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2436), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterOuterContextVariablesTest>(TestFactoryImpl::<InterpreterTestInterpreterOuterContextVariablesTest>::new_interpreter_test_interpreter_outer_context_variables_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterOuterContextVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_OUTER_CONTEXT_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterOuterContextVariablesTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterOuterContextVariablesTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterOuterContextVariablesTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterOuterContextVariablesTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterOuterContextVariablesTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterOuterContextVariablesTest),
    pub setup:
        unsafe fn(*mut InterpreterTestInterpreterOuterContextVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_OUTER_CONTEXT_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterOuterContextVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterOuterContextVariablesTestVtable {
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
pub struct InterpreterTestInterpreterCommaTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterCommaTest, base: InterpreterTest);

impl InterpreterTestInterpreterCommaTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut literals: [pair<Ptr<i8>, Handle<Object>>; 6] = [
            pair::<Ptr<i8>, Handle<Object>>::from_pair_undefined(make_pair::<
                Ptr<[i8; 21]>,
                Handle_2<Undefined>,
                Ptr<[i8; 21]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a; return 0, a;\n\0")),
                factory.undefined_value(),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 21]>,
                Handle<Smi>,
                Ptr<[i8; 21]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return 'a', 2.2, 3;\n\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(3), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 23]>,
                Handle_2<String>,
                Ptr<[i8; 23]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return 'a', 'b', 'c';\n\0")),
                factory.new_string_from_static_chars::<2>(Ptr::new(rt::literal(b"c\0")), AllocationType::Young),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_number(make_pair::<
                Ptr<[i8; 23]>,
                Handle<Number>,
                Ptr<[i8; 23]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return 3.2, 2.3, 4.5;\n\0")),
                factory.new_number_young(4.5),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 36]>,
                Handle<Smi>,
                Ptr<[i8; 36]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 10; return b = a, b = b+1;\n\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(11), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 44]>,
                Handle<Smi>,
                Ptr<[i8; 44]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 10; return b = a, b = b+1, b + 10;\n\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(21), TestWithIsolate::i_isolate(self)),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(literals) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        literals.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        literals.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *literals[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COMMA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_comma_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COMMA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"InterpreterComma".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/interpreter/interpreter-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    2465,
                ))
                .0,
            ),
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".p(),
                2465,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".p(),
                2465,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterCommaTest>(
                    TestFactoryImpl::<InterpreterTestInterpreterCommaTest>::new_interpreter_test_interpreter_comma_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl InterpreterTestInterpreterCommaTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_COMMA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCommaTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterCommaTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterCommaTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterCommaTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterCommaTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterCommaTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterCommaTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_COMMA_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterCommaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterCommaTestVtable {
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
pub struct InterpreterTestInterpreterLogicalOrTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLogicalOrTest, base: InterpreterTest);

impl InterpreterTestInterpreterLogicalOrTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut literals: [pair<Ptr<i8>, Handle<Object>>; 6] = [
            pair::<Ptr<i8>, Handle<Object>>::from_pair_undefined(make_pair::<
                Ptr<[i8; 26]>,
                Handle_2<Undefined>,
                Ptr<[i8; 26]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a, b; return a || b;\n\0")),
                factory.undefined_value(),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 31]>,
                Handle<Smi>,
                Ptr<[i8; 31]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a, b = 10; return a || b;\n\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(10), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 37]>,
                Handle_2<String>,
                Ptr<[i8; 37]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = '0', b = 10; return a || b;\n\0")),
                factory.new_string_from_static_chars::<2>(Ptr::new(rt::literal(b"0\0")), AllocationType::Young),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_number(make_pair::<
                Ptr<[i8; 18]>,
                Handle<Number>,
                Ptr<[i8; 18]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return 0 || 3.2;\n\0")),
                factory.new_number_young(3.2),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 18]>,
                Handle_2<String>,
                Ptr<[i8; 18]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return 'a' || 0;\n\0")),
                factory.new_string_from_static_chars::<2>(Ptr::new(rt::literal(b"a\0")), AllocationType::Young),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_true(make_pair::<
                Ptr<[i8; 44]>,
                Handle_2<True>,
                Ptr<[i8; 44]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = '0', b = 10; return (a == 0) || b;\n\0")),
                factory.true_value(),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(literals) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        literals.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        literals.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *literals[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOGICAL_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_logical_or_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOGICAL_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLogicalOr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2490)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2490), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2490), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLogicalOrTest>(TestFactoryImpl::<InterpreterTestInterpreterLogicalOrTest>::new_interpreter_test_interpreter_logical_or_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLogicalOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOGICAL_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLogicalOrTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLogicalOrTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLogicalOrTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLogicalOrTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLogicalOrTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLogicalOrTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLogicalOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOGICAL_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLogicalOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLogicalOrTestVtable {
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
pub struct InterpreterTestInterpreterLogicalAndTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLogicalAndTest, base: InterpreterTest);

impl InterpreterTestInterpreterLogicalAndTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut literals: [pair<Ptr<i8>, Handle<Object>>; 8] = [
            pair::<Ptr<i8>, Handle<Object>>::from_pair_undefined(make_pair::<
                Ptr<[i8; 31]>,
                Handle_2<Undefined>,
                Ptr<[i8; 31]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a, b = 10; return a && b;\n\0")),
                factory.undefined_value(),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 39]>,
                Handle<Smi>,
                Ptr<[i8; 39]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 0, b = 10; return a && b / a;\n\0")),
                handle::<_, Handle<Smi>>(Smi::zero(), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 37]>,
                Handle<Smi>,
                Ptr<[i8; 37]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = '0', b = 10; return a && b;\n\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(10), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 20]>,
                Handle<Smi>,
                Ptr<[i8; 20]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return 0.0 && 3.2;\n\0")),
                handle::<_, Handle<Smi>>(Smi::zero(), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 20]>,
                Handle_2<String>,
                Ptr<[i8; 20]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return 'a' && 'b';\n\0")),
                factory.new_string_from_static_chars::<2>(Ptr::new(rt::literal(b"b\0")), AllocationType::Young),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 30]>,
                Handle_2<String>,
                Ptr<[i8; 30]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return 'a' && 0 || 'b', 'c';\n\0")),
                factory.new_string_from_static_chars::<2>(Ptr::new(rt::literal(b"c\0")), AllocationType::Young),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 43]>,
                Handle<Smi>,
                Ptr<[i8; 43]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var x = 1, y = 3; return x && 0 + 1 || y;\n\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_true(make_pair::<
                Ptr<[i8; 53]>,
                Handle_2<True>,
                Ptr<[i8; 53]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var x = 1, y = 3; return (x == 1) && (3 == 3) || y;\n\0")),
                factory.true_value(),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(literals) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        literals.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        literals.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *literals[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOGICAL_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_logical_and_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOGICAL_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLogicalAnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2515)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2515), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2515), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLogicalAndTest>(TestFactoryImpl::<InterpreterTestInterpreterLogicalAndTest>::new_interpreter_test_interpreter_logical_and_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLogicalAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOGICAL_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLogicalAndTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLogicalAndTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLogicalAndTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLogicalAndTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLogicalAndTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLogicalAndTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLogicalAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOGICAL_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLogicalAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLogicalAndTestVtable {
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
pub struct InterpreterTestInterpreterTryCatchTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterTryCatchTest, base: InterpreterTest);

impl InterpreterTestInterpreterTryCatchTest {
    pub unsafe fn test_body(&self) {
        let mut catches: [pair<Ptr<i8>, Handle<Object>>; 4] = [pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 55]>, Handle<Smi>, Ptr<[i8; 55]>, _, _, _>(Ptr::new(rt::literal(b"var a = 1; try { a = 2 } catch(e) { a = 3 }; return a;\0")), handle::<_, Handle<Smi>>(Smi::from_int(2), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 53]>, Handle<Smi>, Ptr<[i8; 53]>, _, _, _>(Ptr::new(rt::literal(b"var a; try { undef.x } catch(e) { a = 2 }; return a;\0")), handle::<_, Handle<Smi>>(Smi::from_int(2), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 57]>, Handle<Smi>, Ptr<[i8; 57]>, _, _, _>(Ptr::new(rt::literal(b"var a; try { throw 1 } catch(e) { a = e + 2 }; return a;\0")), handle::<_, Handle<Smi>>(Smi::from_int(3), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 103]>, Handle<Smi>, Ptr<[i8; 103]>, _, _, _>(Ptr::new(rt::literal(b"var a; try { throw 1 } catch(e) { a = e + 2 };       try { throw a } catch(e) { a = e + 3 }; return a;\0")), handle::<_, Handle<Smi>>(Smi::from_int(6), TestWithIsolate::i_isolate(self))))];
        let mut i: usize = 0;
        while i < arraysize!(catches) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        catches.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        catches.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *catches[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_TRY_CATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_try_catch_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_TRY_CATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterTryCatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2545)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2545), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2545), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterTryCatchTest>(TestFactoryImpl::<InterpreterTestInterpreterTryCatchTest>::new_interpreter_test_interpreter_try_catch_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterTryCatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_TRY_CATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterTryCatchTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterTryCatchTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterTryCatchTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterTryCatchTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterTryCatchTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterTryCatchTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterTryCatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_TRY_CATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterTryCatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterTryCatchTestVtable {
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
pub struct InterpreterTestInterpreterTryFinallyTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterTryFinallyTest, base: InterpreterTest);

impl InterpreterTestInterpreterTryFinallyTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut finallies: [pair<Ptr<i8>, Handle<Object>>; 9] = [pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<Ptr<[i8; 64]>, Handle_2<String>, Ptr<[i8; 64]>, _, _, _>(Ptr::new(rt::literal(b"var a = 1; try { a = a + 1; } finally { a = a + 2; }; return a;\0")), factory.new_string_from_static_chars::<3>(Ptr::new(rt::literal(b"R4\0")), AllocationType::Young))), pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<Ptr<[i8; 66]>, Handle_2<String>, Ptr<[i8; 66]>, _, _, _>(Ptr::new(rt::literal(b"var a = 1; try { a = 2; return 23; } finally { a = 3 }; return a;\0")), factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"R23\0")), AllocationType::Young))), pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<Ptr<[i8; 65]>, Handle_2<String>, Ptr<[i8; 65]>, _, _, _>(Ptr::new(rt::literal(b"var a = 1; try { a = 2; throw 23; } finally { a = 3 }; return a;\0")), factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"E23\0")), AllocationType::Young))), pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<Ptr<[i8; 59]>, Handle_2<String>, Ptr<[i8; 59]>, _, _, _>(Ptr::new(rt::literal(b"var a = 1; try { a = 2; throw 23; } finally { return a; };\0")), factory.new_string_from_static_chars::<3>(Ptr::new(rt::literal(b"R2\0")), AllocationType::Young))), pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<Ptr<[i8; 59]>, Handle_2<String>, Ptr<[i8; 59]>, _, _, _>(Ptr::new(rt::literal(b"var a = 1; try { a = 2; throw 23; } finally { throw 42; };\0")), factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"E42\0")), AllocationType::Young))), pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<Ptr<[i8; 103]>, Handle_2<String>, Ptr<[i8; 103]>, _, _, _>(Ptr::new(rt::literal(b"var a = 1; for (var i = 10; i < 20; i += 5) {  try { a = 2; break; } finally { a = 3; }} return a + i;\0")), factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"R13\0")), AllocationType::Young))), pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<Ptr<[i8; 106]>, Handle_2<String>, Ptr<[i8; 106]>, _, _, _>(Ptr::new(rt::literal(b"var a = 1; for (var i = 10; i < 20; i += 5) {  try { a = 2; continue; } finally { a = 3; }} return a + i;\0")), factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"R23\0")), AllocationType::Young))), pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<Ptr<[i8; 104]>, Handle_2<String>, Ptr<[i8; 104]>, _, _, _>(Ptr::new(rt::literal(b"var a = 1; try { a = 2;  try { a = 3; throw 23; } finally { a = 4; }} catch(e) { a = a + e; } return a;\0")), factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"R27\0")), AllocationType::Young))), pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<Ptr<[i8; 152]>, Handle_2<String>, Ptr<[i8; 152]>, _, _, _>(Ptr::new(rt::literal(b"var func_name;function tcf2(a) {  try { throw new Error('boom');}   catch(e) {return 153; }   finally {func_name = tcf2.name;}}tcf2();return func_name;\0")), factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"Rtcf2\0")), AllocationType::Young)))];
        let try_wrapper = c"(function() { try { return 'R' + f() } catch(e) { return 'E' + e }})()".p();
        let mut i: usize = 0;
        while i < arraysize!(finallies) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        finallies.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                {
                    rt::object!(
                        InterpreterCallableUndefinedReceiver,
                        t = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>()
                    );
                }
                let wrapped = Utils::open_direct_handle_data(compile_run(try_wrapper).deref().cast());
                check!(
                    Object::same_value(
                        wrapped.deref_object(),
                        finallies.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*wrapped, *finallies[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_TRY_FINALLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_try_finally_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_TRY_FINALLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterTryFinally".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2568)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2568), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2568), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterTryFinallyTest>(TestFactoryImpl::<InterpreterTestInterpreterTryFinallyTest>::new_interpreter_test_interpreter_try_finally_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterTryFinallyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_TRY_FINALLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterTryFinallyTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterTryFinallyTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterTryFinallyTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterTryFinallyTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterTryFinallyTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterTryFinallyTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterTryFinallyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_TRY_FINALLY_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterTryFinallyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterTryFinallyTestVtable {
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
pub struct InterpreterTestInterpreterThrowTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterThrowTest, base: InterpreterTest);

impl InterpreterTestInterpreterThrowTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut throws: [pair<Ptr<i8>, Handle<Object>>; 6] = [
            pair::<Ptr<i8>, Handle<Object>>::from_pair_undefined(make_pair::<
                Ptr<[i8; 18]>,
                Handle_2<Undefined>,
                Ptr<[i8; 18]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"throw undefined;\n\0")),
                factory.undefined_value(),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 10]>,
                Handle<Smi>,
                Ptr<[i8; 10]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"throw 1;\n\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 16]>,
                Handle_2<String>,
                Ptr<[i8; 16]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"throw 'Error';\n\0")),
                factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"Error\0")), AllocationType::Young),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 41]>,
                Handle_2<String>,
                Ptr<[i8; 41]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = true; if (a) { throw 'Error'; }\n\0")),
                factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"Error\0")), AllocationType::Young),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_undefined(make_pair::<
                Ptr<[i8; 42]>,
                Handle_2<Undefined>,
                Ptr<[i8; 42]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = false; if (a) { throw 'Error'; }\n\0")),
                factory.undefined_value(),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 32]>,
                Handle_2<String>,
                Ptr<[i8; 32]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"throw 'Error1'; throw 'Error2'\n\0")),
                factory.new_string_from_static_chars::<7>(Ptr::new(rt::literal(b"Error1\0")), AllocationType::Young),
            )),
        ];
        let try_wrapper = c"(function() { try { f(); } catch(e) { return e; }})()".p();
        let mut i: usize = 0;
        while i < arraysize!(throws) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        throws.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                {
                    rt::object!(
                        InterpreterCallableUndefinedReceiver,
                        t = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>()
                    );
                }
                let thrown_obj = Utils::open_direct_handle_data(compile_run(try_wrapper).deref().cast());
                check!(
                    Object::same_value(
                        thrown_obj.deref_object(),
                        throws.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*thrown_obj, *throws[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_THROW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_throw_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_THROW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"InterpreterThrow".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/interpreter/interpreter-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    2623,
                ))
                .0,
            ),
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".p(),
                2623,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".p(),
                2623,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterThrowTest>(
                    TestFactoryImpl::<InterpreterTestInterpreterThrowTest>::new_interpreter_test_interpreter_throw_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl InterpreterTestInterpreterThrowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_THROW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterThrowTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterThrowTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterThrowTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterThrowTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterThrowTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterThrowTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterThrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_THROW_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterThrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterThrowTestVtable {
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
pub struct InterpreterTestInterpreterCountOperatorsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterCountOperatorsTest, base: InterpreterTest);

impl InterpreterTestInterpreterCountOperatorsTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut count_ops: [pair<Ptr<i8>, Handle<Object>>; 21] = [
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 23]>,
                Handle<Smi>,
                Ptr<[i8; 23]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 1; return ++a;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(2), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 23]>,
                Handle<Smi>,
                Ptr<[i8; 23]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 1; return a++;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 23]>,
                Handle<Smi>,
                Ptr<[i8; 23]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 5; return --a;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(4), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 23]>,
                Handle<Smi>,
                Ptr<[i8; 23]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 5; return a--;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(5), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_heap_number(make_pair::<
                Ptr<[i8; 25]>,
                Handle_2<HeapNumber>,
                Ptr<[i8; 25]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 5.2; return --a;\0")),
                factory.new_heap_number_young(4.2),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_heap_number(make_pair::<
                Ptr<[i8; 30]>,
                Handle_2<HeapNumber>,
                Ptr<[i8; 30]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 'string'; return ++a;\0")),
                factory.nan_value(),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_heap_number(make_pair::<
                Ptr<[i8; 30]>,
                Handle_2<HeapNumber>,
                Ptr<[i8; 30]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 'string'; return a--;\0")),
                factory.nan_value(),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 26]>,
                Handle<Smi>,
                Ptr<[i8; 26]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = true; return ++a;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(2), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 27]>,
                Handle<Smi>,
                Ptr<[i8; 27]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = false; return a--;\0")),
                handle::<_, Handle<Smi>>(Smi::zero(), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 37]>,
                Handle<Smi>,
                Ptr<[i8; 37]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = { val: 11 }; return ++a.val;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(12), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 37]>,
                Handle<Smi>,
                Ptr<[i8; 37]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = { val: 11 }; return a.val--;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(11), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 37]>,
                Handle<Smi>,
                Ptr<[i8; 37]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = { val: 11 }; return ++a.val;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(12), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 57]>,
                Handle<Smi>,
                Ptr<[i8; 57]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var name = 'val'; var a = { val: 22 }; return --a[name];\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(21), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 57]>,
                Handle<Smi>,
                Ptr<[i8; 57]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var name = 'val'; var a = { val: 22 }; return a[name]++;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(22), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 49]>,
                Handle<Smi>,
                Ptr<[i8; 49]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 1; (function() { a = 2 })(); return ++a;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(3), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 49]>,
                Handle<Smi>,
                Ptr<[i8; 49]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 1; (function() { a = 2 })(); return a--;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(2), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 36]>,
                Handle<Smi>,
                Ptr<[i8; 36]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var i = 5; while(i--) {}; return i;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(-1), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 53]>,
                Handle<Smi>,
                Ptr<[i8; 53]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var i = 1; if(i--) { return 1; } else { return 2; };\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 43]>,
                Handle<Smi>,
                Ptr<[i8; 43]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var i = -2; do {} while(i++) {}; return i;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 38]>,
                Handle<Smi>,
                Ptr<[i8; 38]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var i = -1; for(; i++; ) {}; return i\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 70]>,
                Handle<Smi>,
                Ptr<[i8; 70]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var i = 20; switch(i++) {\n  case 20: return 1;\n  default: return 2;\n}\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(count_ops) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        count_ops.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        count_ops.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *count_ops[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COUNT_OPERATORS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_count_operators_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COUNT_OPERATORS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterCountOperators".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2652)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2652), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2652), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterCountOperatorsTest>(TestFactoryImpl::<InterpreterTestInterpreterCountOperatorsTest>::new_interpreter_test_interpreter_count_operators_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterCountOperatorsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_COUNT_OPERATORS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCountOperatorsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterCountOperatorsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterCountOperatorsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterCountOperatorsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterCountOperatorsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterCountOperatorsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterCountOperatorsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_COUNT_OPERATORS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterCountOperatorsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterCountOperatorsTestVtable {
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
pub struct InterpreterTestInterpreterGlobalCountOperatorsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterGlobalCountOperatorsTest, base: InterpreterTest);

impl InterpreterTestInterpreterGlobalCountOperatorsTest {
    pub unsafe fn test_body(&self) {
        let mut count_ops: [pair<Ptr<i8>, Handle<Object>>; 6] = [
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 50]>,
                Handle<Smi>,
                Ptr<[i8; 50]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var global = 100;function f(){ return ++global; }\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(101), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 51]>,
                Handle<Smi>,
                Ptr<[i8; 51]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var global = 100; function f(){ return --global; }\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(99), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 51]>,
                Handle<Smi>,
                Ptr<[i8; 51]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var global = 100; function f(){ return global++; }\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(100), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 57]>,
                Handle<Smi>,
                Ptr<[i8; 57]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"unallocated = 200; function f(){ return ++unallocated; }\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(201), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 57]>,
                Handle<Smi>,
                Ptr<[i8; 57]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"unallocated = 200; function f(){ return --unallocated; }\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(199), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 57]>,
                Handle<Smi>,
                Ptr<[i8; 57]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"unallocated = 200; function f(){ return unallocated++; }\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(200), TestWithIsolate::i_isolate(self)),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(count_ops) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        count_ops.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first,
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        count_ops.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *count_ops[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_GLOBAL_COUNT_OPERATORS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_global_count_operators_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_GLOBAL_COUNT_OPERATORS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterGlobalCountOperators".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2710)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2710), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2710), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterGlobalCountOperatorsTest>(TestFactoryImpl::<InterpreterTestInterpreterGlobalCountOperatorsTest>::new_interpreter_test_interpreter_global_count_operators_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterGlobalCountOperatorsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_GLOBAL_COUNT_OPERATORS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterGlobalCountOperatorsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterGlobalCountOperatorsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterGlobalCountOperatorsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterGlobalCountOperatorsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterGlobalCountOperatorsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterGlobalCountOperatorsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterGlobalCountOperatorsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_GLOBAL_COUNT_OPERATORS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterGlobalCountOperatorsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterGlobalCountOperatorsTestVtable {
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
pub struct InterpreterTestInterpreterCompoundExpressionsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterCompoundExpressionsTest, base: InterpreterTest);

impl InterpreterTestInterpreterCompoundExpressionsTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut compound_expr: [pair<Ptr<i8>, Handle<Object>>; 5] = [
            make_pair::<Ptr<[i8; 29]>, Handle<Object>, Ptr<[i8; 29]>, _, Ptr<i8>, Handle<Object>>(
                Ptr::new(rt::literal(b"var a = 1; a += 2; return a;\0")),
                Handle::<Object>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::from_int(3).base),
                    TestWithIsolate::i_isolate(self),
                ),
            ),
            make_pair::<Ptr<[i8; 30]>, Handle<Object>, Ptr<[i8; 30]>, _, Ptr<i8>, Handle<Object>>(
                Ptr::new(rt::literal(b"var a = 10; a /= 2; return a;\0")),
                Handle::<Object>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::from_int(5).base),
                    TestWithIsolate::i_isolate(self),
                ),
            ),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 38]>,
                Handle_2<String>,
                Ptr<[i8; 38]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 'test'; a += 'ing'; return a;\0")),
                factory.new_string_from_static_chars::<8>(Ptr::new(rt::literal(b"testing\0")), AllocationType::Young),
            )),
            make_pair::<Ptr<[i8; 46]>, Handle<Object>, Ptr<[i8; 46]>, _, Ptr<i8>, Handle<Object>>(
                Ptr::new(rt::literal(b"var a = { val: 2 }; a.val *= 2; return a.val;\0")),
                Handle::<Object>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::from_int(4).base),
                    TestWithIsolate::i_isolate(self),
                ),
            ),
            make_pair::<Ptr<[i8; 58]>, Handle<Object>, Ptr<[i8; 58]>, _, Ptr<i8>, Handle<Object>>(
                Ptr::new(rt::literal(b"var a = 1; (function f() { a = 2; })(); a += 24;return a;\0")),
                Handle::<Object>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::from_int(26).base),
                    TestWithIsolate::i_isolate(self),
                ),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(compound_expr) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        compound_expr.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        compound_expr.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *compound_expr[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COMPOUND_EXPRESSIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_compound_expressions_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COMPOUND_EXPRESSIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterCompoundExpressions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2735)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2735), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2735), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterCompoundExpressionsTest>(TestFactoryImpl::<InterpreterTestInterpreterCompoundExpressionsTest>::new_interpreter_test_interpreter_compound_expressions_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterCompoundExpressionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_COMPOUND_EXPRESSIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCompoundExpressionsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterCompoundExpressionsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterCompoundExpressionsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterCompoundExpressionsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterCompoundExpressionsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterCompoundExpressionsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterCompoundExpressionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_COMPOUND_EXPRESSIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterCompoundExpressionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterCompoundExpressionsTestVtable {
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
pub struct InterpreterTestInterpreterGlobalCompoundExpressionsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterGlobalCompoundExpressionsTest, base: InterpreterTest);

impl InterpreterTestInterpreterGlobalCompoundExpressionsTest {
    pub unsafe fn test_body(&self) {
        let mut compound_expr: [pair<Ptr<i8>, Handle<Object>>; 2] = [
            make_pair::<Ptr<[i8; 63]>, Handle<Object>, Ptr<[i8; 63]>, _, Ptr<i8>, Handle<Object>>(
                Ptr::new(rt::literal(b"var global = 100;function f() { global += 20; return global; }\0")),
                Handle::<Object>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::from_int(120).base),
                    TestWithIsolate::i_isolate(self),
                ),
            ),
            make_pair::<Ptr<[i8; 74]>, Handle<Object>, Ptr<[i8; 74]>, _, Ptr<i8>, Handle<Object>>(
                Ptr::new(rt::literal(b"unallocated = 100;function f() { unallocated -= 20; return unallocated; }\0")),
                Handle::<Object>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::from_int(80).base),
                    TestWithIsolate::i_isolate(self),
                ),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(compound_expr) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        compound_expr.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first,
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        compound_expr.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *compound_expr[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_GLOBAL_COMPOUND_EXPRESSIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_global_compound_expressions_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_GLOBAL_COMPOUND_EXPRESSIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterGlobalCompoundExpressions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2763)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2763), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2763), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterGlobalCompoundExpressionsTest>(TestFactoryImpl::<InterpreterTestInterpreterGlobalCompoundExpressionsTest>::new_interpreter_test_interpreter_global_compound_expressions_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterGlobalCompoundExpressionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_GLOBAL_COMPOUND_EXPRESSIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterGlobalCompoundExpressionsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterGlobalCompoundExpressionsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterGlobalCompoundExpressionsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterGlobalCompoundExpressionsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterGlobalCompoundExpressionsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterGlobalCompoundExpressionsTest),
    pub setup:
        unsafe fn(*mut InterpreterTestInterpreterGlobalCompoundExpressionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_GLOBAL_COMPOUND_EXPRESSIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterGlobalCompoundExpressionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterGlobalCompoundExpressionsTestVtable {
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
pub struct InterpreterTestInterpreterCreateArgumentsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterCreateArgumentsTest, base: InterpreterTest);

impl InterpreterTestInterpreterCreateArgumentsTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        // Check arguments are mapped in sloppy mode and unmapped in strict.
        // Check arguments for duplicate parameters in sloppy mode.
        // check rest parameters
        let mut create_args: [pair<Ptr<i8>, i32>; 17] = [
            make_pair::<Ptr<[i8; 38]>, i32, Ptr<[i8; 38]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f() { return arguments[0]; }\0")),
                0,
            ),
            make_pair::<Ptr<[i8; 39]>, i32, Ptr<[i8; 39]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f(a) { return arguments[0]; }\0")),
                0,
            ),
            make_pair::<Ptr<[i8; 38]>, i32, Ptr<[i8; 38]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f() { return arguments[2]; }\0")),
                2,
            ),
            make_pair::<Ptr<[i8; 39]>, i32, Ptr<[i8; 39]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f(a) { return arguments[2]; }\0")),
                2,
            ),
            make_pair::<Ptr<[i8; 48]>, i32, Ptr<[i8; 48]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f(a, b, c, d) { return arguments[2]; }\0")),
                2,
            ),
            make_pair::<Ptr<[i8; 52]>, i32, Ptr<[i8; 52]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f(a) {'use strict'; return arguments[0]; }\0")),
                0,
            ),
            make_pair::<Ptr<[i8; 61]>, i32, Ptr<[i8; 61]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f(a, b, c, d) {'use strict'; return arguments[2]; }\0")),
                2,
            ),
            make_pair::<Ptr<[i8; 56]>, i32, Ptr<[i8; 56]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f(a, b, c, d) {  c = b; return arguments[2]; }\0")),
                1,
            ),
            make_pair::<Ptr<[i8; 70]>, i32, Ptr<[i8; 70]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f(a, b, c, d) {  'use strict'; c = b; return arguments[2]; }\0")),
                2,
            ),
            make_pair::<Ptr<[i8; 45]>, i32, Ptr<[i8; 45]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f(a, a, b) { return arguments[1]; }\0")),
                1,
            ),
            make_pair::<Ptr<[i8; 50]>, i32, Ptr<[i8; 50]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f(...restArray) { return restArray[0]; }\0")),
                0,
            ),
            make_pair::<Ptr<[i8; 53]>, i32, Ptr<[i8; 53]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f(a, ...restArray) { return restArray[0]; }\0")),
                1,
            ),
            make_pair::<Ptr<[i8; 53]>, i32, Ptr<[i8; 53]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f(a, ...restArray) { return arguments[0]; }\0")),
                0,
            ),
            make_pair::<Ptr<[i8; 53]>, i32, Ptr<[i8; 53]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f(a, ...restArray) { return arguments[1]; }\0")),
                1,
            ),
            make_pair::<Ptr<[i8; 53]>, i32, Ptr<[i8; 53]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f(a, ...restArray) { return restArray[1]; }\0")),
                2,
            ),
            make_pair::<Ptr<[i8; 53]>, i32, Ptr<[i8; 53]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f(a, ...arguments) { return arguments[0]; }\0")),
                1,
            ),
            make_pair::<Ptr<[i8; 56]>, i32, Ptr<[i8; 56]>, _, Ptr<i8>, i32>(
                Ptr::new(rt::literal(b"function f(a, b, ...restArray) { return restArray[0]; }\0")),
                2,
            ),
        ];
        // Test passing no arguments.
        let mut i: usize = 0;
        while i < arraysize!(create_args) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        create_args.p().cast::<pair<Ptr<i8>, i32>>().add(i).first,
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_val =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    return_val.is_identical_to_2(factory.undefined_value()),
                    c"return_val.is_identical_to(factory->undefined_value())"
                );
            }
            i += 1;
        }
        // Test passing one argument.
        let mut i: usize = 0;
        while i < arraysize!(create_args) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        create_args.p().cast::<pair<Ptr<i8>, i32>>().add(i).first,
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiverObject, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiverObject, 1>());
                let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
                    callable
                        .call(Handle::from_handle_smi(handle(Smi::from_int(40), TestWithIsolate::i_isolate(self))))
                        .to_handle_checked_2(),
                );
                if create_args.p().cast::<pair<Ptr<i8>, i32>>().add(i).second == 0 {
                    let _cmp = cmp_eq_impl_smi_smi(
                        cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()),
                        Smi::from_int(40),
                    );
                    rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(40)");
                } else {
                    check!(
                        return_val.is_identical_to_2(factory.undefined_value()),
                        c"return_val.is_identical_to(factory->undefined_value())"
                    );
                }
            }
            i += 1;
        }
        // Test passing three argument.
        let mut i: usize = 0;
        while i < arraysize!(create_args) {
            {
                let mut args: [Handle<Object>; 3] = [
                    Handle::<Object>::from_handle_smi(handle(Smi::from_int(40), TestWithIsolate::i_isolate(self))),
                    Handle::<Object>::from_handle_smi(handle(Smi::from_int(60), TestWithIsolate::i_isolate(self))),
                    Handle::<Object>::from_handle_smi(handle(Smi::from_int(80), TestWithIsolate::i_isolate(self))),
                ];
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        create_args.p().cast::<pair<Ptr<i8>, i32>>().add(i).first,
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiverObjectHandleObject, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiverObjectHandleObject, 3>());
                let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
                    callable.call(args[0], args[1], args[2]).to_handle_checked_2(),
                );
                check!(
                    Object::same_value(
                        return_val.deref_object(),
                        (*args
                            .p()
                            .cast::<Handle<Object>>()
                            .offset(create_args.p().cast::<pair<Ptr<i8>, i32>>().add(i).second as isize))
                        .deref_object()
                    ),
                    c"Object::SameValue(*return_val, *args[create_args[i].second])"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CREATE_ARGUMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_create_arguments_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CREATE_ARGUMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterCreateArguments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2782)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2782), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2782), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterCreateArgumentsTest>(TestFactoryImpl::<InterpreterTestInterpreterCreateArgumentsTest>::new_interpreter_test_interpreter_create_arguments_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterCreateArgumentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CREATE_ARGUMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCreateArgumentsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterCreateArgumentsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterCreateArgumentsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterCreateArgumentsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterCreateArgumentsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterCreateArgumentsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterCreateArgumentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CREATE_ARGUMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterCreateArgumentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterCreateArgumentsTestVtable {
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
pub struct InterpreterTestInterpreterConditionalTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterConditionalTest, base: InterpreterTest);

impl InterpreterTestInterpreterConditionalTest {
    pub unsafe fn test_body(&self) {
        let mut conditional: [pair<Ptr<i8>, Handle<Object>>; 8] = [
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 21]>,
                Handle<Smi>,
                Ptr<[i8; 21]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return true ? 2 : 3;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(2), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 22]>,
                Handle<Smi>,
                Ptr<[i8; 22]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return false ? 2 : 3;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(3), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 31]>,
                Handle<Smi>,
                Ptr<[i8; 31]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 1; return a ? 20 : 30;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(20), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 31]>,
                Handle<Smi>,
                Ptr<[i8; 31]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 1; return a ? 20 : 30;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(20), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 38]>,
                Handle<Smi>,
                Ptr<[i8; 38]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = 'string'; return a ? 20 : 30;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(20), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 39]>,
                Handle<Smi>,
                Ptr<[i8; 39]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = undefined; return a ? 20 : 30;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(30), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 26]>,
                Handle<Smi>,
                Ptr<[i8; 26]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return 1 ? 2 ? 3 : 4 : 5;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(3), TestWithIsolate::i_isolate(self)),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<
                Ptr<[i8; 26]>,
                Handle<Smi>,
                Ptr<[i8; 26]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return 0 ? 2 ? 3 : 4 : 5;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(5), TestWithIsolate::i_isolate(self)),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(conditional) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        conditional.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        conditional.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *conditional[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONDITIONAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_conditional_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONDITIONAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterConditional".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2855)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2855), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2855), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterConditionalTest>(TestFactoryImpl::<InterpreterTestInterpreterConditionalTest>::new_interpreter_test_interpreter_conditional_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterConditionalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CONDITIONAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConditionalTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterConditionalTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterConditionalTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterConditionalTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterConditionalTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterConditionalTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterConditionalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CONDITIONAL_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterConditionalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterConditionalTestVtable {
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
pub struct InterpreterTestInterpreterDeleteTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterDeleteTest, base: InterpreterTest);

impl InterpreterTestInterpreterDeleteTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        // Tests for delete for local variables that work both in strict
        // and sloppy modes
        let mut test_delete: [pair<Ptr<i8>, Handle<Object>>; 8] = [
            pair::<Ptr<i8>, Handle<Object>>::from_pair_undefined(make_pair::<
                Ptr<[i8; 59]>,
                Handle_2<Undefined>,
                Ptr<[i8; 59]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = { x:10, y:'abc', z:30.2}; delete a.x; return a.x;\n\0")),
                factory.undefined_value(),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 59]>,
                Handle_2<String>,
                Ptr<[i8; 59]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var b = { x:10, y:'abc', z:30.2}; delete b.x; return b.y;\n\0")),
                factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"abc\0")), AllocationType::Young),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_undefined(make_pair::<
                Ptr<[i8; 70]>,
                Handle_2<Undefined>,
                Ptr<[i8; 70]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var c = { x:10, y:'abc', z:30.2}; var d = c; delete d.x; return c.x;\n\0")),
                factory.undefined_value(),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_string(make_pair::<
                Ptr<[i8; 70]>,
                Handle_2<String>,
                Ptr<[i8; 70]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var e = { x:10, y:'abc', z:30.2}; var g = e; delete g.x; return e.y;\n\0")),
                factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"abc\0")), AllocationType::Young),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair_undefined(make_pair::<
                Ptr<[i8; 68]>,
                Handle_2<Undefined>,
                Ptr<[i8; 68]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = { x:10, y:'abc', z:30.2};\nvar b = a;delete b.x;return b.x;\n\0")),
                factory.undefined_value(),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair(make_pair::<
                Ptr<[i8; 64]>,
                Handle_2<Boolean>,
                Ptr<[i8; 64]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"var a = {1:10};\n(function f1() {return a;});return delete a[1];\0")),
                factory.to_boolean(true),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair(make_pair::<
                Ptr<[i8; 20]>,
                Handle_2<Boolean>,
                Ptr<[i8; 20]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return delete this;\0")),
                factory.to_boolean(true),
            )),
            pair::<Ptr<i8>, Handle<Object>>::from_pair(make_pair::<
                Ptr<[i8; 22]>,
                Handle_2<Boolean>,
                Ptr<[i8; 22]>,
                _,
                _,
                _,
            >(
                Ptr::new(rt::literal(b"return delete 'test';\0")),
                factory.to_boolean(true),
            )),
        ];
        // Test delete in sloppy mode
        let mut i: usize = 0;
        while i < arraysize!(test_delete) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        test_delete.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        test_delete.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *test_delete[i].second)"
                );
            }
            i += 1;
        }
        // Test delete in strict mode
        let mut i: usize = 0;
        while i < arraysize!(test_delete) {
            {
                rt::object!(string, mut strict_test = add_str(c"'use strict'; ".p(), Ptr::to(&mut rt::scoped(string::with_value(test_delete.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first, rt::zeroed!(allocator<i8>))).0)));
                rt::object!(string, source = InterpreterTester::source_for_body(strict_test.c_str()));
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        test_delete.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *test_delete[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_DELETE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_delete_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_DELETE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterDelete".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2885)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2885), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2885), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterDeleteTest>(TestFactoryImpl::<InterpreterTestInterpreterDeleteTest>::new_interpreter_test_interpreter_delete_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterDeleteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_DELETE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterDeleteTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterDeleteTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterDeleteTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterDeleteTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterDeleteTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterDeleteTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterDeleteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_DELETE_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterDeleteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterDeleteTestVtable {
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
pub struct InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest, base: InterpreterTest);

impl InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        // These tests generate a syntax error for strict mode. We don't
        // test for it here.
        // TODO(mythria) When try-catch is implemented change the tests to check
        // if delete actually deletes
        // "try{return a.x;} catch(e) {return b;}\n"
        let mut test_delete: [pair<Ptr<i8>, Handle<Object>>; 3] = [make_pair::<Ptr<[i8; 141]>, Handle<Object>, Ptr<[i8; 141]>, _, Ptr<i8>, Handle<Object>>(Ptr::new(rt::literal(b"var sloppy_a = { x:10, y:'abc'};\nvar sloppy_b = delete sloppy_a;\nif (delete sloppy_a) {\n  return undefined;\n} else {\n  return sloppy_a.x;\n}\n\0")), Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(10).base), TestWithIsolate::i_isolate(self))), pair::<Ptr<i8>, Handle<Object>>::from_pair(make_pair::<Ptr<[i8; 78]>, Handle_2<Boolean>, Ptr<[i8; 78]>, _, _, _>(Ptr::new(rt::literal(b"sloppy_a = { x:10, y:'abc'};\nvar sloppy_b = delete sloppy_a;\nreturn sloppy_b;\0")), factory.to_boolean(true))), pair::<Ptr<i8>, Handle<Object>>::from_pair(make_pair::<Ptr<[i8; 78]>, Handle_2<Boolean>, Ptr<[i8; 78]>, _, _, _>(Ptr::new(rt::literal(b"sloppy_a = { x:10, y:'abc'};\nvar sloppy_b = delete sloppy_c;\nreturn sloppy_b;\0")), factory.to_boolean(true)))];
        let mut i: usize = 0;
        while i < arraysize!(test_delete) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        test_delete.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        test_delete.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *test_delete[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_DELETE_SLOPPY_UNQUALIFIED_IDENTIFIER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_delete_sloppy_unqualified_identifier_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_DELETE_SLOPPY_UNQUALIFIED_IDENTIFIER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterDeleteSloppyUnqualifiedIdentifier".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2938)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2938), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2938), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest>(TestFactoryImpl::<InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest>::new_interpreter_test_interpreter_delete_sloppy_unqualified_identifier_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_DELETE_SLOPPY_UNQUALIFIED_IDENTIFIER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest),
    pub setup: unsafe fn(
        *mut InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_DELETE_SLOPPY_UNQUALIFIED_IDENTIFIER_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTestVtable {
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
pub struct InterpreterTestInterpreterGlobalDeleteTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterGlobalDeleteTest, base: InterpreterTest);

impl InterpreterTestInterpreterGlobalDeleteTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut test_global_delete: [pair<Ptr<i8>, Handle<Object>>; 7] = [pair::<Ptr<i8>, Handle<Object>>::from_pair_undefined(make_pair::<Ptr<[i8; 86]>, Handle_2<Undefined>, Ptr<[i8; 86]>, _, _, _>(Ptr::new(rt::literal(b"var a = { x:10, y:'abc', z:30.2 };\nfunction f() {\n  delete a.x;\n  return a.x;\n}\nf();\n\0")), factory.undefined_value())), make_pair::<Ptr<[i8; 88]>, Handle<Object>, Ptr<[i8; 88]>, _, Ptr<i8>, Handle<Object>>(Ptr::new(rt::literal(b"var b = {1:10, 2:'abc', 3:30.2 };\nfunction f() {\n  delete b[2];\n  return b[1];\n }\nf();\n\0")), Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(10).base), TestWithIsolate::i_isolate(self))), make_pair::<Ptr<[i8; 102]>, Handle<Object>, Ptr<[i8; 102]>, _, Ptr<i8>, Handle<Object>>(Ptr::new(rt::literal(b"var c = { x:10, y:'abc', z:30.2 };\nfunction f() {\n   var d = c;\n   delete d.y;\n   return d.x;\n}\nf();\n\0")), Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(10).base), TestWithIsolate::i_isolate(self))), pair::<Ptr<i8>, Handle<Object>>::from_pair(make_pair::<Ptr<[i8; 65]>, Handle_2<Boolean>, Ptr<[i8; 65]>, _, _, _>(Ptr::new(rt::literal(b"e = { x:10, y:'abc' };\nfunction f() {\n  return delete e;\n}\nf();\n\0")), factory.to_boolean(true))), pair::<Ptr<i8>, Handle<Object>>::from_pair(make_pair::<Ptr<[i8; 69]>, Handle_2<Boolean>, Ptr<[i8; 69]>, _, _, _>(Ptr::new(rt::literal(b"var g = { x:10, y:'abc' };\nfunction f() {\n  return delete g;\n}\nf();\n\0")), factory.to_boolean(false))), pair::<Ptr<i8>, Handle<Object>>::from_pair(make_pair::<Ptr<[i8; 89]>, Handle_2<Boolean>, Ptr<[i8; 89]>, _, _, _>(Ptr::new(rt::literal(b"function f() {\n  var obj = {h:10, f1() {return delete this;}};\n  return obj.f1();\n}\nf();\0")), factory.to_boolean(true))), pair::<Ptr<i8>, Handle<Object>>::from_pair(make_pair::<Ptr<[i8; 147]>, Handle_2<Boolean>, Ptr<[i8; 147]>, _, _, _>(Ptr::new(rt::literal(b"function f() {\n  var obj = {h:10,\n             f1() {\n              'use strict';\n              return delete this.h;}};\n  return obj.f1();\n}\nf();\0")), factory.to_boolean(true)))];
        let mut i: usize = 0;
        while i < arraysize!(test_global_delete) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        test_global_delete.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first,
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        test_global_delete.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *test_global_delete[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_GLOBAL_DELETE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_global_delete_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_GLOBAL_DELETE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterGlobalDelete".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2974)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2974), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 2974), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterGlobalDeleteTest>(TestFactoryImpl::<InterpreterTestInterpreterGlobalDeleteTest>::new_interpreter_test_interpreter_global_delete_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterGlobalDeleteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_GLOBAL_DELETE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterGlobalDeleteTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterGlobalDeleteTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterGlobalDeleteTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterGlobalDeleteTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterGlobalDeleteTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterGlobalDeleteTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterGlobalDeleteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_GLOBAL_DELETE_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterGlobalDeleteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterGlobalDeleteTestVtable {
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
pub struct InterpreterTestInterpreterBasicLoopsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterBasicLoopsTest, base: InterpreterTest);

impl InterpreterTestInterpreterBasicLoopsTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut loops: [pair<Ptr<i8>, Handle<Object>>; 11] = [pair::<Ptr<i8>, Handle<Object>>::from_pair_heap_number(make_pair::<Ptr<[i8; 75]>, Handle_2<HeapNumber>, Ptr<[i8; 75]>, _, _, _>(Ptr::new(rt::literal(b"var a = 10; var b = 1;\nwhile (a) {\n  b = b * 2;\n  a = a - 1;\n};\nreturn b;\n\0")), factory.new_heap_number_young(1024.0))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 70]>, Handle<Smi>, Ptr<[i8; 70]>, _, _, _>(Ptr::new(rt::literal(b"var a = 1; var b = 1;\ndo {\n  b = b * 2;\n  --a;\n} while(a);\nreturn b;\n\0")), handle::<_, Handle<Smi>>(Smi::from_int(2), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_heap_number(make_pair::<Ptr<[i8; 61]>, Handle_2<HeapNumber>, Ptr<[i8; 61]>, _, _, _>(Ptr::new(rt::literal(b"var b = 1;\nfor ( var a = 10; a; a--) {\n  b *= 2;\n}\nreturn b;\0")), factory.new_heap_number_young(1024.0))), pair::<Ptr<i8>, Handle<Object>>::from_pair_heap_number(make_pair::<Ptr<[i8; 79]>, Handle_2<HeapNumber>, Ptr<[i8; 79]>, _, _, _>(Ptr::new(rt::literal(b"var a = 10; var b = 1;\nwhile (a > 0) {\n  b = b * 2;\n  a = a - 1;\n};\nreturn b;\n\0")), factory.new_heap_number_young(1024.0))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 70]>, Handle<Smi>, Ptr<[i8; 70]>, _, _, _>(Ptr::new(rt::literal(b"var a = 1; var b = 1;\ndo {\n  b = b * 2;\n  --a;\n} while(a);\nreturn b;\n\0")), handle::<_, Handle<Smi>>(Smi::from_int(2), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_heap_number(make_pair::<Ptr<[i8; 65]>, Handle_2<HeapNumber>, Ptr<[i8; 65]>, _, _, _>(Ptr::new(rt::literal(b"var b = 1;\nfor ( var a = 10; a > 0; a--) {\n  b *= 2;\n}\nreturn b;\0")), factory.new_heap_number_young(1024.0))), make_pair::<Ptr<[i8; 78]>, Handle<Object>, Ptr<[i8; 78]>, _, Ptr<i8>, Handle<Object>>(Ptr::new(rt::literal(b"var a = 10; var b = 1;\nwhile (false) {\n  b = b * 2;\n  a = a - 1;\n}\nreturn b;\n\0")), Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(1).base), TestWithIsolate::i_isolate(self))), pair::<Ptr<i8>, Handle<Object>>::from_pair_heap_number(make_pair::<Ptr<[i8; 108]>, Handle_2<HeapNumber>, Ptr<[i8; 108]>, _, _, _>(Ptr::new(rt::literal(b"var a = 10; var b = 1;\nwhile (true) {\n  b = b * 2;\n  a = a - 1;\n  if (a == 0) break;  continue;}\nreturn b;\n\0")), factory.new_heap_number_young(1024.0))), pair::<Ptr<i8>, Handle<Object>>::from_pair_heap_number(make_pair::<Ptr<[i8; 100]>, Handle_2<HeapNumber>, Ptr<[i8; 100]>, _, _, _>(Ptr::new(rt::literal(b"var a = 10; var b = 1;\ndo {\n  b = b * 2;\n  a = a - 1;\n  if (a == 0) break;} while(true);\nreturn b;\n\0")), factory.new_heap_number_young(1024.0))), make_pair::<Ptr<[i8; 101]>, Handle<Object>, Ptr<[i8; 101]>, _, Ptr<i8>, Handle<Object>>(Ptr::new(rt::literal(b"var a = 10; var b = 1;\ndo {\n  b = b * 2;\n  a = a - 1;\n  if (a == 0) break;} while(false);\nreturn b;\n\0")), Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(2).base), TestWithIsolate::i_isolate(self))), make_pair::<Ptr<[i8; 81]>, Handle<Object>, Ptr<[i8; 81]>, _, Ptr<i8>, Handle<Object>>(Ptr::new(rt::literal(b"var a = 10; var b = 1;\nfor ( a = 1, b = 30; false; ) {\n  b = b * 2;\n}\nreturn b;\n\0")), Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(30).base), TestWithIsolate::i_isolate(self)))];
        let mut i: usize = 0;
        while i < arraysize!(loops) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        loops.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        loops.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *loops[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_BASIC_LOOPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_basic_loops_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_BASIC_LOOPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterBasicLoops".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3037)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3037), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3037), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterBasicLoopsTest>(TestFactoryImpl::<InterpreterTestInterpreterBasicLoopsTest>::new_interpreter_test_interpreter_basic_loops_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterBasicLoopsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_BASIC_LOOPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBasicLoopsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterBasicLoopsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterBasicLoopsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterBasicLoopsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterBasicLoopsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterBasicLoopsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterBasicLoopsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_BASIC_LOOPS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterBasicLoopsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterBasicLoopsTestVtable {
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
pub struct InterpreterTestInterpreterForInTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterForInTest, base: InterpreterTest);

impl InterpreterTestInterpreterForInTest {
    pub unsafe fn test_body(&self) {
        // This is to test if value is loaded
        // back from accumulator before storing
        // This is to test if value is loaded
        // back from accumulator before
        let mut for_in_samples: [pair<Ptr<i8>, i32>; 18] = [
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 54]>(Ptr::new(rt::literal(b"var r = -1;\nfor (var a in null) { r = a; }\nreturn r;\n\0")), -1),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 59]>(Ptr::new(rt::literal(b"var r = -1;\nfor (var a in undefined) { r = a; }\nreturn r;\n\0")), -1),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 69]>(Ptr::new(rt::literal(b"var r = 0;\nfor (var a in [0,6,7,9]) { r = r + (1 << a); }\nreturn r;\n\0")), 0xF),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 127]>(Ptr::new(rt::literal(b"var r = 0;\nfor (var a in [0,6,7,9]) { r = r + (1 << a); }\nvar r = 0;\nfor (var a in [0,6,7,9]) { r = r + (1 << a); }\nreturn r;\n\0")), 0xF),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 68]>(Ptr::new(rt::literal(b"var r = 0;\nfor (var a in 'foobar') { r = r + (1 << a); }\nreturn r;\n\0")), 0x3F),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 91]>(Ptr::new(rt::literal(b"var r = 0;\nfor (var a in {1:0, 10:1, 100:2, 1000:3}) {\n  r = r + Number(a);\n }\n return r;\n\0")), 1111),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 138]>(Ptr::new(rt::literal(b"var r = 0;\nvar data = {1:0, 10:1, 100:2, 1000:3};\nfor (var a in data) {\n  if (a == 1) delete data[1];\n  r = r + Number(a);\n }\n return r;\n\0")), 1111),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 141]>(Ptr::new(rt::literal(b"var r = 0;\nvar data = {1:0, 10:1, 100:2, 1000:3};\nfor (var a in data) {\n  if (a == 10) delete data[100];\n  r = r + Number(a);\n }\n return r;\n\0")), 1011),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 140]>(Ptr::new(rt::literal(b"var r = 0;\nvar data = {1:0, 10:1, 100:2, 1000:3};\nfor (var a in data) {\n  if (a == 10) data[10000] = 4;\n  r = r + Number(a);\n }\n return r;\n\0")), 1111),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 119]>(Ptr::new(rt::literal(b"var r = 0;\nvar input = 'foobar';\nfor (var a in input) {\n  if (input[a] == 'b') break;\n  r = r + (1 << a);\n}\nreturn r;\n\0")), 7),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 120]>(Ptr::new(rt::literal(b"var r = 0;\nvar input = 'foobar';\nfor (var a in input) {\n if (input[a] == 'b') continue;\n r = r + (1 << a);\n}\nreturn r;\n\0")), 0x37),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 149]>(Ptr::new(rt::literal(b"var r = 0;\nvar data = {1:0, 10:1, 100:2, 1000:3};\nfor (var a in data) {\n  if (a == 10) {\n     data[10000] = 4;\n  }\n  r = r + Number(a);\n}\nreturn r;\n\0")), 1111),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 101]>(Ptr::new(rt::literal(b"var r = [ 3 ];\nvar data = {1:0, 10:1, 100:2, 1000:3};\nfor (r[10] in data) {\n}\nreturn Number(r[10]);\n\0")), 1000),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 107]>(Ptr::new(rt::literal(b"var r = [ 3 ];\nvar data = {1:0, 10:1, 100:2, 1000:3};\nfor (r['100'] in data) {\n}\nreturn Number(r['100']);\n\0")), 1000),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 218]>(Ptr::new(rt::literal(b"var obj = {}\nvar descObj = new Boolean(false);\nvar accessed = 0;\ndescObj.enumerable = true;\nObject.defineProperties(obj, { prop:descObj });\nfor (var p in obj) {\n  if (p === 'prop') { accessed = 1; }\n}\nreturn accessed;\0")), 1),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 962]>(Ptr::new(rt::literal(b"var appointment = {};\nObject.defineProperty(appointment, 'startTime', {\n    value: 1001,\n    writable: false,\n    enumerable: false,\n    configurable: true\n});\nObject.defineProperty(appointment, 'name', {\n    value: 'NAME',\n    writable: false,\n    enumerable: false,\n    configurable: true\n});\nvar meeting = Object.create(appointment);\nObject.defineProperty(meeting, 'conferenceCall', {\n    value: 'In-person meeting',\n    writable: false,\n    enumerable: false,\n    configurable: true\n});\n\nvar teamMeeting = Object.create(meeting);\n\nvar flags = 0;\nfor (var p in teamMeeting) {\n    if (p === 'startTime') {\n        flags |= 1;\n    }\n    if (p === 'name') {\n        flags |= 2;\n    }\n    if (p === 'conferenceCall') {\n        flags |= 4;\n    }\n}\n\nvar hasOwnProperty = !teamMeeting.hasOwnProperty('name') &&\n    !teamMeeting.hasOwnProperty('startTime') &&\n    !teamMeeting.hasOwnProperty('conferenceCall');\nif (!hasOwnProperty) {\n    flags |= 8;\n}\nreturn flags;\n\0")), 0),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 136]>(/* named properties. */ Ptr::new(rt::literal(b"var data = {x:23, y:34};\n var result = 0;\nvar o = {};\nvar arr = [o];\nfor (arr[0].p in data)\n  result += data[arr[0].p];\nreturn result;\n\0")), 57),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 127]>(/* storing keyed properties. */ Ptr::new(rt::literal(b"var data = {x:23, y:34};\nvar result = 0;\nvar o = {};\nvar i = 0;\nfor (o[i++] in data)\n  result += data[o[i-1]];\nreturn result;\n\0")), 57),
        ];
        // Two passes are made for this test. On the first, 8-bit register
        // operands are employed, and on the 16-bit register operands are
        // used.
        for pass in 0..2i32 {
            rt::object!(wide_os = ostringstream::construct());
            if pass == 1 {
                for i in 0..200i32 {
                    print_str(print_str(wide_os.cast(), c"var local".p()).shl_i32(i), c" = 0;\n".p());
                }
            }
            let mut i: usize = 0;
            while i < arraysize!(for_in_samples) {
                {
                    rt::object!(body_os = ostringstream::construct());
                    {
                        rt::object!(string, t = wide_os.str());
                        print_str(
                            print_string(body_os.cast(), t),
                            for_in_samples.p().cast::<pair<Ptr<i8>, i32>>().add(i).first,
                        );
                    }
                    rt::object!(string, mut body = body_os.str());
                    rt::object!(string, function = InterpreterTester::source_for_body(body.c_str()));
                    rt::object!(
                        tester = InterpreterTester::construct(
                            TestWithIsolate::i_isolate(self),
                            function.c_str(),
                            FUNCTION_NAME.p().cast()
                        )
                    );
                    rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                    let return_val =
                        DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                    check_eq!(
                        cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()).value(),
                        for_in_samples.p().cast::<pair<Ptr<i8>, i32>>().add(i).second,
                        c"Cast<Smi>(*return_val).value() == for_in_samples[i].second"
                    );
                }
                i += 1;
            }
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_FOR_IN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_for_in_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_FOR_IN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterForIn".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3130)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3130), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3130), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterForInTest>(TestFactoryImpl::<InterpreterTestInterpreterForInTest>::new_interpreter_test_interpreter_for_in_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterForInTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_FOR_IN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterForInTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterForInTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterForInTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterForInTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterForInTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterForInTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterForInTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_FOR_IN_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterForInTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterForInTestVtable {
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
pub struct InterpreterTestInterpreterForOfTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterForOfTest, base: InterpreterTest);

impl InterpreterTestInterpreterForOfTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut for_of: [pair<Ptr<i8>, Handle<Object>>; 12] = [pair::with_u1_i8_handle::<_, 81, _>(Ptr::new(rt::literal(b"function f() {\n  var r = 0;\n  for (var a of [0,6,7,9]) { r += a; }\n  return r;\n}\0")), handle::<_, Handle<Smi>>(Smi::from_int(22), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 84, _>(Ptr::new(rt::literal(b"function f() {\n  var r = '';\n  for (var a of 'foobar') { r = a + r; }\n  return r;\n}\0")), factory.new_string_from_static_chars::<7>(Ptr::new(rt::literal(b"raboof\0")), AllocationType::Young)), pair::with_u1_i8_handle::<_, 108, _>(Ptr::new(rt::literal(b"function f() {\n  var a = [1, 2, 3];\n  a.name = 4;\n  var r = 0;\n  for (var x of a) { r += x; }\n  return r;\n}\0")), handle::<_, Handle<Smi>>(Smi::from_int(6), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 112, _>(Ptr::new(rt::literal(b"function f() {\n  var r = '';\n  var data = [1, 2, 3]; \n  for (a of data) { delete data[0]; r += a; } return r; }\0")), factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"123\0")), AllocationType::Young)), pair::with_u1_i8_handle::<_, 112, _>(Ptr::new(rt::literal(b"function f() {\n  var r = '';\n  var data = [1, 2, 3]; \n  for (a of data) { delete data[2]; r += a; } return r; }\0")), factory.new_string_from_static_chars::<12>(Ptr::new(rt::literal(b"12undefined\0")), AllocationType::Young)), pair::with_u1_i8_handle::<_, 109, _>(Ptr::new(rt::literal(b"function f() {\n  var r = '';\n  var data = [1, 2, 3]; \n  for (a of data) { delete data; r += a; } return r; }\0")), factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"123\0")), AllocationType::Young)), pair::with_u1_i8_handle::<_, 133, _>(Ptr::new(rt::literal(b"function f() {\n  var r = '';\n  var input = 'foobar';\n  for (var a of input) {\n    if (a == 'b') break;\n    r += a;\n  }\n  return r;\n}\0")), factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"foo\0")), AllocationType::Young)), pair::with_u1_i8_handle::<_, 136, _>(Ptr::new(rt::literal(b"function f() {\n  var r = '';\n  var input = 'foobar';\n  for (var a of input) {\n    if (a == 'b') continue;\n    r += a;\n  }\n  return r;\n}\0")), factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"fooar\0")), AllocationType::Young)), pair::with_u1_i8_handle::<_, 116, _>(Ptr::new(rt::literal(b"function f() {\n  var r = '';\n  var data = [1, 2, 3, 4]; \n  for (a of data) { data[2] = 567; r += a; }\n  return r;\n}\0")), factory.new_string_from_static_chars::<7>(Ptr::new(rt::literal(b"125674\0")), AllocationType::Young)), pair::with_u1_i8_handle::<_, 116, _>(Ptr::new(rt::literal(b"function f() {\n  var r = '';\n  var data = [1, 2, 3, 4]; \n  for (a of data) { data[4] = 567; r += a; }\n  return r;\n}\0")), factory.new_string_from_static_chars::<8>(Ptr::new(rt::literal(b"1234567\0")), AllocationType::Young)), pair::with_u1_i8_handle::<_, 116, _>(Ptr::new(rt::literal(b"function f() {\n  var r = '';\n  var data = [1, 2, 3, 4]; \n  for (a of data) { data[5] = 567; r += a; }\n  return r;\n}\0")), factory.new_string_from_static_chars::<17>(Ptr::new(rt::literal(b"1234undefined567\0")), AllocationType::Young)), pair::with_u1_i8_handle::<_, 346, _>(Ptr::new(rt::literal(b"function f() {\n  var r = '';\n  var obj = new Object();\n  obj[Symbol.iterator] = function() { return {\n    index: 3,\n    data: ['a', 'b', 'c', 'd'],    next: function() {      return {        done: this.index == -1,\n        value: this.index < 0 ? undefined : this.data[this.index--]\n      }\n    }\n    }}\n  for (a of obj) { r += a }\n  return r;\n}\0")), factory.new_string_from_static_chars::<5>(Ptr::new(rt::literal(b"dcba\0")), AllocationType::Young))];
        let mut i: usize = 0;
        while i < arraysize!(for_of) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        for_of.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first,
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_val =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_val.deref_object(),
                        for_of.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_val, *for_of[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_FOR_OF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_for_of_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_FOR_OF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterForOf".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3317)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3317), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3317), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterForOfTest>(TestFactoryImpl::<InterpreterTestInterpreterForOfTest>::new_interpreter_test_interpreter_for_of_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterForOfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_FOR_OF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterForOfTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterForOfTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterForOfTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterForOfTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterForOfTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterForOfTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterForOfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_FOR_OF_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterForOfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterForOfTestVtable {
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
pub struct InterpreterTestInterpreterSwitchTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterSwitchTest, base: InterpreterTest);

impl InterpreterTestInterpreterSwitchTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut switch_ops: [pair<Ptr<i8>, Handle<Object>>; 8] = [pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 64]>, Handle<Smi>, Ptr<[i8; 64]>, _, _, _>(Ptr::new(rt::literal(b"var a = 1;\nswitch(a) {\n case 1: return 2;\n case 2: return 3;\n}\n\0")), handle::<_, Handle<Smi>>(Smi::from_int(2), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 81]>, Handle<Smi>, Ptr<[i8; 81]>, _, _, _>(Ptr::new(rt::literal(b"var a = 1;\nswitch(a) {\n case 2: a = 2; break;\n case 1: a = 3; break;\n}\nreturn a;\0")), handle::<_, Handle<Smi>>(Smi::from_int(3), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 90]>, Handle<Smi>, Ptr<[i8; 90]>, _, _, _>(Ptr::new(rt::literal(b"var a = 1;\nswitch(a) {\n case 1: a = 2; // fall-through\n case 2: a = 3; break;\n}\nreturn a;\0")), handle::<_, Handle<Smi>>(Smi::from_int(3), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_undefined(make_pair::<Ptr<[i8; 87]>, Handle_2<Undefined>, Ptr<[i8; 87]>, _, _, _>(Ptr::new(rt::literal(b"var a = 100;\nswitch(a) {\n case 1: return 100;\n case 2: return 200;\n}\nreturn undefined;\0")), factory.undefined_value())), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 109]>, Handle<Smi>, Ptr<[i8; 109]>, _, _, _>(Ptr::new(rt::literal(b"var a = 100;\nswitch(a) {\n case 1: return 100;\n case 2: return 200;\n default: return 300;\n}\nreturn undefined;\0")), handle::<_, Handle<Smi>>(Smi::from_int(300), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 108]>, Handle<Smi>, Ptr<[i8; 108]>, _, _, _>(Ptr::new(rt::literal(b"var a = 100;\nswitch(typeof(a)) {\n case 'string': return 1;\n case 'number': return 2;\n default: return 3;\n}\n\0")), handle::<_, Handle<Smi>>(Smi::from_int(2), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 123]>, Handle<Smi>, Ptr<[i8; 123]>, _, _, _>(Ptr::new(rt::literal(b"var a = 100;\nswitch(a) {\n case a += 20: return 1;\n case a -= 10: return 2;\n case a -= 10: return 3;\n default: return 3;\n}\n\0")), handle::<_, Handle<Smi>>(Smi::from_int(3), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 164]>, Handle<Smi>, Ptr<[i8; 164]>, _, _, _>(Ptr::new(rt::literal(b"var a = 1;\nswitch(a) {\n case 1: \n   switch(a + 1) {\n      case 2 : a += 1; break;\n      default : a += 2; break;\n   }  // fall-through\n case 2: a += 3;\n}\nreturn a;\0")), handle::<_, Handle<Smi>>(Smi::from_int(5), TestWithIsolate::i_isolate(self))))];
        let mut i: usize = 0;
        while i < arraysize!(switch_ops) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        switch_ops.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        switch_ops.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *switch_ops[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_SWITCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_switch_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_SWITCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterSwitch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3424)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3424), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3424), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterSwitchTest>(TestFactoryImpl::<InterpreterTestInterpreterSwitchTest>::new_interpreter_test_interpreter_switch_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterSwitchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_SWITCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterSwitchTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterSwitchTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterSwitchTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterSwitchTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterSwitchTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterSwitchTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterSwitchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_SWITCH_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterSwitchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterSwitchTestVtable {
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
pub struct InterpreterTestInterpreterSloppyThisTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterSloppyThisTest, base: InterpreterTest);

impl InterpreterTestInterpreterSloppyThisTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut sloppy_this: [pair<Ptr<i8>, Handle<Object>>; 5] = [pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 64]>, Handle<Smi>, Ptr<[i8; 64]>, _, _, _>(Ptr::new(rt::literal(b"var global_val = 100;\nfunction f() { return this.global_val; }\n\0")), handle::<_, Handle<Smi>>(Smi::from_int(100), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 93]>, Handle<Smi>, Ptr<[i8; 93]>, _, _, _>(Ptr::new(rt::literal(b"var global_val = 110;\nfunction g() { return this.global_val; };function f() { return g(); }\n\0")), handle::<_, Handle<Smi>>(Smi::from_int(110), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_smi(make_pair::<Ptr<[i8; 106]>, Handle<Smi>, Ptr<[i8; 106]>, _, _, _>(Ptr::new(rt::literal(b"var global_val = 110;\nfunction g() { return this.global_val };function f() { 'use strict'; return g(); }\n\0")), handle::<_, Handle<Smi>>(Smi::from_int(110), TestWithIsolate::i_isolate(self)))), pair::<Ptr<i8>, Handle<Object>>::from_pair_undefined(make_pair::<Ptr<[i8; 45]>, Handle_2<Undefined>, Ptr<[i8; 45]>, _, _, _>(Ptr::new(rt::literal(b"function f() { 'use strict'; return this; }\n\0")), factory.undefined_value())), pair::<Ptr<i8>, Handle<Object>>::from_pair_undefined(make_pair::<Ptr<[i8; 74]>, Handle_2<Undefined>, Ptr<[i8; 74]>, _, _, _>(Ptr::new(rt::literal(b"function g() { 'use strict'; return this; };function f() { return g(); }\n\0")), factory.undefined_value()))];
        let mut i: usize = 0;
        while i < arraysize!(sloppy_this) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        sloppy_this.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first,
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        sloppy_this.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *sloppy_this[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_SLOPPY_THIS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_sloppy_this_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_SLOPPY_THIS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterSloppyThis".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3501)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3501), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3501), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterSloppyThisTest>(TestFactoryImpl::<InterpreterTestInterpreterSloppyThisTest>::new_interpreter_test_interpreter_sloppy_this_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterSloppyThisTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_SLOPPY_THIS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterSloppyThisTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterSloppyThisTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterSloppyThisTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterSloppyThisTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterSloppyThisTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterSloppyThisTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterSloppyThisTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_SLOPPY_THIS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterSloppyThisTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterSloppyThisTestVtable {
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
pub struct InterpreterTestInterpreterThisFunctionTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterThisFunctionTest, base: InterpreterTest);

impl InterpreterTestInterpreterThisFunctionTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(self),
                c"var f;\n f = function f() { return f.name; }".p(),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
        let return_value = DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
        check!(
            Object::same_value(
                return_value.deref_object(),
                TaggedObject::from_tagged_impl(
                    factory
                        .new_string_from_static_chars::<2>(Ptr::new(rt::literal(b"f\0")), AllocationType::Young)
                        .deref()
                        .base
                        .base
                )
            ),
            c"Object::SameValue(*return_value, *factory->NewStringFromStaticChars(\"f\"))"
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_THIS_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_this_function_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_THIS_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterThisFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3532)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3532), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3532), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterThisFunctionTest>(TestFactoryImpl::<InterpreterTestInterpreterThisFunctionTest>::new_interpreter_test_interpreter_this_function_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterThisFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_THIS_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterThisFunctionTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterThisFunctionTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterThisFunctionTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterThisFunctionTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterThisFunctionTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterThisFunctionTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterThisFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_THIS_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterThisFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterThisFunctionTestVtable {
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
pub struct InterpreterTestInterpreterNewTargetTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterNewTargetTest, base: InterpreterTest);

impl InterpreterTestInterpreterNewTargetTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        // TODO(rmcilroy): Add tests that we get the original constructor for
        // superclass constructors once we have class support.
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(self),
                c"function f() { this.a = new.target; }".p(),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
        callable.call().to_handle_checked_2();
        let new_target_name = Utils::open_direct_handle_data(
            compile_run(c"(function() { return (new f()).a.name; })();".p()).deref().cast(),
        );
        check!(
            Object::same_value(
                new_target_name.deref_object(),
                TaggedObject::from_tagged_impl(
                    factory
                        .new_string_from_static_chars::<2>(Ptr::new(rt::literal(b"f\0")), AllocationType::Young)
                        .deref()
                        .base
                        .base
                )
            ),
            c"Object::SameValue(*new_target_name, *factory->NewStringFromStaticChars(\"f\"))"
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_NEW_TARGET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_new_target_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_NEW_TARGET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterNewTarget".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3544)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3544), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3544), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterNewTargetTest>(TestFactoryImpl::<InterpreterTestInterpreterNewTargetTest>::new_interpreter_test_interpreter_new_target_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterNewTargetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_NEW_TARGET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterNewTargetTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterNewTargetTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterNewTargetTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterNewTargetTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterNewTargetTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterNewTargetTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterNewTargetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_NEW_TARGET_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterNewTargetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterNewTargetTestVtable {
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
pub struct InterpreterTestInterpreterAssignmentInExpressionsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterAssignmentInExpressionsTest, base: InterpreterTest);

impl InterpreterTestInterpreterAssignmentInExpressionsTest {
    pub unsafe fn test_body(&self) {
        let mut samples: [pair<Ptr<i8>, i32>; 21] = [
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 75]>(Ptr::new(rt::literal(b"function f() {\n  var x = 7;\n  var y = x + (x = 1) + (x = 2);\n  return y;\n}\0")), 10),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 75]>(Ptr::new(rt::literal(b"function f() {\n  var x = 7;\n  var y = x + (x = 1) + (x = 2);\n  return x;\n}\0")), 2),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 76]>(Ptr::new(rt::literal(b"function f() {\n  var x = 55;\n  x = x + (x = 100) + (x = 101);\n  return x;\n}\0")), 256),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 54]>(Ptr::new(rt::literal(b"function f() {\n  var x = 7;\n  return ++x + x + x++;\n}\0")), 24),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 71]>(Ptr::new(rt::literal(b"function f() {\n  var x = 7;\n  var y = 1 + ++x + x + x++;\n  return x;\n}\0")), 9),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 67]>(Ptr::new(rt::literal(b"function f() {\n  var x = 7;\n  var y = ++x + x + x++;\n  return x;\n}\0")), 9),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 103]>(Ptr::new(rt::literal(b"function f() {\n  var x = 7, y = 100, z = 1000;\n  return x + (x += 3) + y + (y *= 10) + (z *= 7) + z;\n}\0")), 15117),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 102]>(Ptr::new(rt::literal(b"function f() {\n  var inner = function (x) { return x + (x = 2) + (x = 4) + x; };\n  return inner(1);\n}\0")), 11),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 111]>(Ptr::new(rt::literal(b"function f() {\n  var x = 1, y = 2;\n  x = x + (x = 3) + y + (y = 4), y = y + (y = 5) + y + x;\n  return x + y;\n}\0")), 10 + 24),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 75]>(Ptr::new(rt::literal(b"function f() {\n  var x = 0;\n  var y = x | (x = 1) | (x = 2);\n  return x;\n}\0")), 2),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 66]>(Ptr::new(rt::literal(b"function f() {\n  var x = 0;\n  var y = x || (x = 1);\n  return x;\n}\0")), 1),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 77]>(Ptr::new(rt::literal(b"function f() {\n  var x = 1;\n  var y = x && (x = 2) && (x = 3);\n  return x;\n}\0")), 3),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 66]>(Ptr::new(rt::literal(b"function f() {\n  var x = 1;\n  var y = x || (x = 2);\n  return x;\n}\0")), 1),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 75]>(Ptr::new(rt::literal(b"function f() {\n  var x = 1;\n  x = (x << (x = 3)) | (x = 16);\n  return x;\n}\0")), 24),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 162]>(Ptr::new(rt::literal(b"function f() {\n  var r = 7;\n  var s = 11;\n  var t = 13;\n  var u = r + s + t + (r = 10) + (s = 20) +          (t = (r + s)) + r + s + t;\n  return r + s + t + u;\n}\0")), 211),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 123]>(Ptr::new(rt::literal(b"function f() {\n  var r = 7;\n  var s = 11;\n  var t = 13;\n  return r > (3 * s * (s = 1)) ? (t + (t += 1)) : (r + (r = 4));\n}\0")), 11),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 123]>(Ptr::new(rt::literal(b"function f() {\n  var r = 7;\n  var s = 11;\n  var t = 13;\n  return r > (3 * s * (s = 0)) ? (t + (t += 1)) : (r + (r = 4));\n}\0")), 27),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 94]>(Ptr::new(rt::literal(b"function f() {\n  var r = 7;\n  var s = 11;\n  var t = 13;\n  return (r + (r = 5)) > s ? r : t;\n}\0")), 5),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 52]>(Ptr::new(rt::literal(b"function f(a) {\n  return a + (arguments[0] = 10);\n}\0")), 50),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 56]>(Ptr::new(rt::literal(b"function f(a) {\n  return a + (arguments[0] = 10) + a;\n}\0")), 60),
            pair::<Ptr<i8>, i32>::with_u1_3::<[i8; 67]>(Ptr::new(rt::literal(b"function f(a) {\n  return a + (arguments[0] = 10) + arguments[0];\n}\0")), 60),
        ];
        let arg_value: i32 = 40;
        let mut i: usize = 0;
        while i < arraysize!(samples) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        samples.p().cast::<pair<Ptr<i8>, i32>>().add(i).first,
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiverObject, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiverObject, 1>());
                let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
                    callable
                        .call(Handle::from_handle_smi(handle(
                            Smi::from_int(arg_value),
                            TestWithIsolate::i_isolate(self),
                        )))
                        .to_handle_checked_2(),
                );
                check_eq!(
                    cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()).value(),
                    samples.p().cast::<pair<Ptr<i8>, i32>>().add(i).second,
                    c"Cast<Smi>(*return_val).value() == samples[i].second"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_ASSIGNMENT_IN_EXPRESSIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_assignment_in_expressions_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_ASSIGNMENT_IN_EXPRESSIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterAssignmentInExpressions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3560)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3560), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3560), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterAssignmentInExpressionsTest>(TestFactoryImpl::<InterpreterTestInterpreterAssignmentInExpressionsTest>::new_interpreter_test_interpreter_assignment_in_expressions_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterAssignmentInExpressionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_ASSIGNMENT_IN_EXPRESSIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterAssignmentInExpressionsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterAssignmentInExpressionsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterAssignmentInExpressionsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterAssignmentInExpressionsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterAssignmentInExpressionsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterAssignmentInExpressionsTest),
    pub setup:
        unsafe fn(*mut InterpreterTestInterpreterAssignmentInExpressionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_ASSIGNMENT_IN_EXPRESSIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterAssignmentInExpressionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterAssignmentInExpressionsTestVtable {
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
pub struct InterpreterTestInterpreterToNameTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterToNameTest, base: InterpreterTest);

impl InterpreterTestInterpreterToNameTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut to_name_tests: [pair<Ptr<i8>, Handle<Object>>; 8] = [pair::with_u1_i8_handle::<_, 53, _>(Ptr::new(rt::literal(b"var a = 'val'; var obj = {[a] : 10}; return obj.val;\0")), factory.new_number_from_int(10)), pair::with_u1_i8_handle::<_, 52, _>(Ptr::new(rt::literal(b"var a = 20; var obj = {[a] : 10}; return obj['20'];\0")), factory.new_number_from_int(10)), pair::with_u1_i8_handle::<_, 50, _>(Ptr::new(rt::literal(b"var a = 20; var obj = {[a] : 10}; return obj[20];\0")), factory.new_number_from_int(10)), pair::with_u1_i8_handle::<_, 55, _>(Ptr::new(rt::literal(b"var a = {val:23}; var obj = {[a] : 10}; return obj[a];\0")), factory.new_number_from_int(10)), pair::with_u1_i8_handle::<_, 71, _>(Ptr::new(rt::literal(b"var a = {val:23}; var obj = {[a] : 10};\nreturn obj['[object Object]'];\0")), factory.new_number_from_int(10)), pair::with_u1_i8_handle::<_, 83, _>(Ptr::new(rt::literal(b"var a = {toString : function() { return 'x'}};\nvar obj = {[a] : 10};\nreturn obj.x;\0")), factory.new_number_from_int(10)), pair::with_u1_i8_handle::<_, 82, _>(Ptr::new(rt::literal(b"var a = {valueOf : function() { return 'x'}};\nvar obj = {[a] : 10};\nreturn obj.x;\0")), factory.undefined_value()), pair::with_u1_i8_handle::<_, 95, _>(Ptr::new(rt::literal(b"var a = {[Symbol.toPrimitive] : function() { return 'x'}};\nvar obj = {[a] : 10};\nreturn obj.x;\0")), factory.new_number_from_int(10))];
        let mut i: usize = 0;
        while i < arraysize!(to_name_tests) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        to_name_tests.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        to_name_tests.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *to_name_tests[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_TO_NAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_to_name_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_TO_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterToName".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3698)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3698), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3698), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterToNameTest>(TestFactoryImpl::<InterpreterTestInterpreterToNameTest>::new_interpreter_test_interpreter_to_name_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterToNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_TO_NAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterToNameTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterToNameTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterToNameTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterToNameTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterToNameTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterToNameTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterToNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_TO_NAME_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterToNameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterToNameTestVtable {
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
pub struct InterpreterTestTemporaryRegisterAllocationTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestTemporaryRegisterAllocationTest, base: InterpreterTest);

impl InterpreterTestTemporaryRegisterAllocationTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut reg_tests: [pair<Ptr<i8>, Handle<Object>>; 2] = [pair::with_u1_i8_handle::<_, 106, _>(Ptr::new(rt::literal(b"function add(a, b, c) {   return a + b + c;}function f() {  var a = 10, b = 10;   return add(a, b++, b);}\0")), factory.new_number_from_int(31)), pair::with_u1_i8_handle::<_, 131, _>(Ptr::new(rt::literal(b"function add(a, b, c, d) {  return a + b + c + d;}function f() {  var x = 10, y = 20, z = 30;  return x + add(x, (y= x++), x, z);}\0")), factory.new_number_from_int(71))];
        let mut i: usize = 0;
        while i < arraysize!(reg_tests) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        reg_tests.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first,
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        reg_tests.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *reg_tests[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_TEMPORARY_REGISTER_ALLOCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_temporary_register_allocation_test_test_info() {
    *INTERPRETER_TEST_TEMPORARY_REGISTER_ALLOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"TemporaryRegisterAllocation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3738)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3738), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3738), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestTemporaryRegisterAllocationTest>(TestFactoryImpl::<InterpreterTestTemporaryRegisterAllocationTest>::new_interpreter_test_temporary_register_allocation_test())).0).release().cast())
    };
}

impl InterpreterTestTemporaryRegisterAllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_TEMPORARY_REGISTER_ALLOCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestTemporaryRegisterAllocationTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestTemporaryRegisterAllocationTest),
    pub delete: unsafe fn(*mut InterpreterTestTemporaryRegisterAllocationTest),
    pub set_up: unsafe fn(*mut InterpreterTestTemporaryRegisterAllocationTest),
    pub tear_down: unsafe fn(*mut InterpreterTestTemporaryRegisterAllocationTest),
    pub test_body: unsafe fn(*mut InterpreterTestTemporaryRegisterAllocationTest),
    pub setup: unsafe fn(*mut InterpreterTestTemporaryRegisterAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_TEMPORARY_REGISTER_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestTemporaryRegisterAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestTemporaryRegisterAllocationTestVtable {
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
pub struct InterpreterTestInterpreterLookupSlotTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLookupSlotTest, base: InterpreterTest);

impl InterpreterTestInterpreterLookupSlotTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        // TODO(mythria): Add more tests when we have support for eval/with.
        let function_prologue = c"var f;var x = 1;function f1() {  eval(\"function t() {".p();
        let function_epilogue = c"        }; f = t;\");}f1();".p();
        let mut lookup_slot: [pair<Ptr<i8>, Handle<Object>>; 5] = [
            pair::with_u1_i8_handle::<_, 10, _>(
                Ptr::new(rt::literal(b"return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 17, _>(
                Ptr::new(rt::literal(b"return typeof x;\0")),
                factory.new_string_from_static_chars::<7>(Ptr::new(rt::literal(b"number\0")), AllocationType::Young),
            ),
            pair::with_u1_i8_handle::<_, 21, _>(
                Ptr::new(rt::literal(b"return typeof dummy;\0")),
                factory
                    .new_string_from_static_chars::<10>(Ptr::new(rt::literal(b"undefined\0")), AllocationType::Young),
            ),
            pair::with_u1_i8_handle::<_, 18, _>(
                Ptr::new(rt::literal(b"x = 10; return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(10), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 32, _>(
                Ptr::new(rt::literal(b"'use strict'; x = 20; return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(20), TestWithIsolate::i_isolate(self)),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(lookup_slot) {
            {
                let mut script = rt::room!(string);
                {
                    rt::scoped!(string, t = string::with_value(function_prologue, rt::zeroed!(allocator<i8>)));
                    rt::scoped!(
                        string,
                        t_2 = string::with_value(
                            lookup_slot.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first,
                            rt::zeroed!(allocator<i8>)
                        )
                    );
                    rt::object!(string, t_3 = add_string_string(t.p(), t_2.p()));
                    rt::scoped!(string, t_4 = string::with_value(function_epilogue, rt::zeroed!(allocator<i8>)));
                    add_string_string(script.p(), t_3, t_4.p());
                }
                let _script = rt::guard(script.p());
                rt::object!(
                    tester = InterpreterTester::construct(TestWithIsolate::i_isolate(self), script.c_str(), c"t".p())
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        lookup_slot.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *lookup_slot[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOOKUP_SLOT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_lookup_slot_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOOKUP_SLOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLookupSlot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3769)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3769), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3769), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLookupSlotTest>(TestFactoryImpl::<InterpreterTestInterpreterLookupSlotTest>::new_interpreter_test_interpreter_lookup_slot_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLookupSlotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOOKUP_SLOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLookupSlotTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLookupSlotTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLookupSlotTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLookupSlotTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLookupSlotTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLookupSlotTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLookupSlotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOOKUP_SLOT_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLookupSlotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLookupSlotTestVtable {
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
pub struct InterpreterTestInterpreterLookupContextSlotTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLookupContextSlotTest, base: InterpreterTest);

impl InterpreterTestInterpreterLookupContextSlotTest {
    pub unsafe fn test_body(&self) {
        let inner_function_prologue = c"function inner() {".p();
        let inner_function_epilogue = c"};".p();
        let outer_function_epilogue = c"return inner();".p();
        // Eval in inner context.
        // Eval in outer context.
        let mut lookup_slot: [tuple<Ptr<i8>, Ptr<i8>, Handle<Object>>; 6] = [
            tuple::<Ptr<i8>, Ptr<i8>, Handle<Object>>::from_tuple(Ptr::to(&mut make_tuple_i8_smi::<11, 20>(
                Ptr::new(rt::literal(b"var x = 0;\0")),
                Ptr::new(rt::literal(b"eval(''); return x;\0")),
                handle(Smi::zero(), TestWithIsolate::i_isolate(self)),
            ))),
            tuple::<Ptr<i8>, Ptr<i8>, Handle<Object>>::from_tuple(Ptr::to(&mut make_tuple_i8_smi::<11, 29>(
                Ptr::new(rt::literal(b"var x = 0;\0")),
                Ptr::new(rt::literal(b"eval('var x = 1'); return x;\0")),
                handle(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            ))),
            tuple::<Ptr<i8>, Ptr<i8>, Handle<Object>>::from_tuple(Ptr::to(&mut make_tuple_i8_smi::<11, 43>(
                Ptr::new(rt::literal(b"var x = 0;\0")),
                Ptr::new(rt::literal(b"'use strict'; eval('var x = 1'); return x;\0")),
                handle(Smi::zero(), TestWithIsolate::i_isolate(self)),
            ))),
            tuple::<Ptr<i8>, Ptr<i8>, Handle<Object>>::from_tuple(Ptr::to(&mut make_tuple_i8_smi::<21, 10>(
                Ptr::new(rt::literal(b"var x = 0; eval('');\0")),
                Ptr::new(rt::literal(b"return x;\0")),
                handle(Smi::zero(), TestWithIsolate::i_isolate(self)),
            ))),
            tuple::<Ptr<i8>, Ptr<i8>, Handle<Object>>::from_tuple(Ptr::to(&mut make_tuple_i8_smi::<30, 10>(
                Ptr::new(rt::literal(b"var x = 0; eval('var x = 1');\0")),
                Ptr::new(rt::literal(b"return x;\0")),
                handle(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            ))),
            tuple::<Ptr<i8>, Ptr<i8>, Handle<Object>>::from_tuple(Ptr::to(&mut make_tuple_i8_smi::<44, 10>(
                Ptr::new(rt::literal(b"'use strict'; var x = 0; eval('var x = 1');\0")),
                Ptr::new(rt::literal(b"return x;\0")),
                handle(Smi::zero(), TestWithIsolate::i_isolate(self)),
            ))),
        ];
        let mut i: usize = 0;
        while i < arraysize!(lookup_slot) {
            {
                let mut body = rt::room!(string);
                {
                    rt::scoped!(
                        string,
                        t = string::with_value(
                            *get_mut_0(lookup_slot.p().cast::<tuple<Ptr<i8>, Ptr<i8>, Handle<Object>>>().add(i)),
                            rt::zeroed!(allocator<i8>)
                        )
                    );
                    rt::scoped!(string, t_4 = string::with_value(inner_function_prologue, rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_3 = add_string_string(t.p(), t_4.p()));
                    rt::scoped!(
                        string,
                        t_5 = string::with_value(
                            *get_mut_1(lookup_slot.p().cast::<tuple<Ptr<i8>, Ptr<i8>, Handle<Object>>>().add(i)),
                            rt::zeroed!(allocator<i8>)
                        )
                    );
                    rt::object!(string, t_2 = add_string_string(t_3, t_5.p()));
                    rt::scoped!(string, t_6 = string::with_value(inner_function_epilogue, rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_7 = add_string_string(t_2, t_6.p()));
                    rt::scoped!(string, t_8 = string::with_value(outer_function_epilogue, rt::zeroed!(allocator<i8>)));
                    add_string_string(body.p(), t_7, t_8.p());
                }
                let _body = rt::guard(body.p());
                rt::object!(string, script = InterpreterTester::source_for_body(body.c_str()));
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        script.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*get_mut_2_2(lookup_slot.p().cast::<tuple<Ptr<i8>, Ptr<i8>, Handle<Object>>>().add(i)))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *std::get<2>(lookup_slot[i]))"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOOKUP_CONTEXT_SLOT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_lookup_context_slot_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOOKUP_CONTEXT_SLOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLookupContextSlot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3805)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3805), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3805), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLookupContextSlotTest>(TestFactoryImpl::<InterpreterTestInterpreterLookupContextSlotTest>::new_interpreter_test_interpreter_lookup_context_slot_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLookupContextSlotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOOKUP_CONTEXT_SLOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLookupContextSlotTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLookupContextSlotTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLookupContextSlotTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLookupContextSlotTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLookupContextSlotTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLookupContextSlotTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLookupContextSlotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOOKUP_CONTEXT_SLOT_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLookupContextSlotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLookupContextSlotTestVtable {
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
pub struct InterpreterTestInterpreterLookupGlobalSlotTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLookupGlobalSlotTest, base: InterpreterTest);

impl InterpreterTestInterpreterLookupGlobalSlotTest {
    pub unsafe fn test_body(&self) {
        let inner_function_prologue = c"function inner() {".p();
        let inner_function_epilogue = c"};".p();
        let outer_function_epilogue = c"return inner();".p();
        // Eval in inner context.
        // Eval in outer context.
        let mut lookup_slot: [tuple<Ptr<i8>, Ptr<i8>, Handle<Object>>; 6] = [
            tuple::<Ptr<i8>, Ptr<i8>, Handle<Object>>::from_tuple(Ptr::to(&mut make_tuple_i8_smi::<7, 20>(
                Ptr::new(rt::literal(b"x = 0;\0")),
                Ptr::new(rt::literal(b"eval(''); return x;\0")),
                handle(Smi::zero(), TestWithIsolate::i_isolate(self)),
            ))),
            tuple::<Ptr<i8>, Ptr<i8>, Handle<Object>>::from_tuple(Ptr::to(&mut make_tuple_i8_smi::<7, 29>(
                Ptr::new(rt::literal(b"x = 0;\0")),
                Ptr::new(rt::literal(b"eval('var x = 1'); return x;\0")),
                handle(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            ))),
            tuple::<Ptr<i8>, Ptr<i8>, Handle<Object>>::from_tuple(Ptr::to(&mut make_tuple_i8_smi::<7, 43>(
                Ptr::new(rt::literal(b"x = 0;\0")),
                Ptr::new(rt::literal(b"'use strict'; eval('var x = 1'); return x;\0")),
                handle(Smi::zero(), TestWithIsolate::i_isolate(self)),
            ))),
            tuple::<Ptr<i8>, Ptr<i8>, Handle<Object>>::from_tuple(Ptr::to(&mut make_tuple_i8_smi::<17, 10>(
                Ptr::new(rt::literal(b"x = 0; eval('');\0")),
                Ptr::new(rt::literal(b"return x;\0")),
                handle(Smi::zero(), TestWithIsolate::i_isolate(self)),
            ))),
            tuple::<Ptr<i8>, Ptr<i8>, Handle<Object>>::from_tuple(Ptr::to(&mut make_tuple_i8_smi::<26, 10>(
                Ptr::new(rt::literal(b"x = 0; eval('var x = 1');\0")),
                Ptr::new(rt::literal(b"return x;\0")),
                handle(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            ))),
            tuple::<Ptr<i8>, Ptr<i8>, Handle<Object>>::from_tuple(Ptr::to(&mut make_tuple_i8_smi::<40, 10>(
                Ptr::new(rt::literal(b"'use strict'; x = 0; eval('var x = 1');\0")),
                Ptr::new(rt::literal(b"return x;\0")),
                handle(Smi::zero(), TestWithIsolate::i_isolate(self)),
            ))),
        ];
        let mut i: usize = 0;
        while i < arraysize!(lookup_slot) {
            {
                let mut body = rt::room!(string);
                {
                    rt::scoped!(
                        string,
                        t = string::with_value(
                            *get_mut_0(lookup_slot.p().cast::<tuple<Ptr<i8>, Ptr<i8>, Handle<Object>>>().add(i)),
                            rt::zeroed!(allocator<i8>)
                        )
                    );
                    rt::scoped!(string, t_4 = string::with_value(inner_function_prologue, rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_3 = add_string_string(t.p(), t_4.p()));
                    rt::scoped!(
                        string,
                        t_5 = string::with_value(
                            *get_mut_1(lookup_slot.p().cast::<tuple<Ptr<i8>, Ptr<i8>, Handle<Object>>>().add(i)),
                            rt::zeroed!(allocator<i8>)
                        )
                    );
                    rt::object!(string, t_2 = add_string_string(t_3, t_5.p()));
                    rt::scoped!(string, t_6 = string::with_value(inner_function_epilogue, rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_7 = add_string_string(t_2, t_6.p()));
                    rt::scoped!(string, t_8 = string::with_value(outer_function_epilogue, rt::zeroed!(allocator<i8>)));
                    add_string_string(body.p(), t_7, t_8.p());
                }
                let _body = rt::guard(body.p());
                rt::object!(string, script = InterpreterTester::source_for_body(body.c_str()));
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        script.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*get_mut_2_2(lookup_slot.p().cast::<tuple<Ptr<i8>, Ptr<i8>, Handle<Object>>>().add(i)))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *std::get<2>(lookup_slot[i]))"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOOKUP_GLOBAL_SLOT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_lookup_global_slot_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOOKUP_GLOBAL_SLOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLookupGlobalSlot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3844)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3844), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3844), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLookupGlobalSlotTest>(TestFactoryImpl::<InterpreterTestInterpreterLookupGlobalSlotTest>::new_interpreter_test_interpreter_lookup_global_slot_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLookupGlobalSlotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOOKUP_GLOBAL_SLOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLookupGlobalSlotTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLookupGlobalSlotTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLookupGlobalSlotTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLookupGlobalSlotTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLookupGlobalSlotTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLookupGlobalSlotTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLookupGlobalSlotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOOKUP_GLOBAL_SLOT_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLookupGlobalSlotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLookupGlobalSlotTestVtable {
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
pub struct InterpreterTestInterpreterCallLookupSlotTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterCallLookupSlotTest, base: InterpreterTest);

impl InterpreterTestInterpreterCallLookupSlotTest {
    pub unsafe fn test_body(&self) {
        let mut call_lookup: [pair<Ptr<i8>, Handle<Object>>; 3] = [
            pair::with_u1_i8_handle::<_, 50, _>(
                Ptr::new(rt::literal(b"g = function(){ return 2 }; eval(''); return g();\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(2), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 75, _>(
                Ptr::new(rt::literal(b"g = function(){ return 2 }; eval('g = function() {return 3}');\nreturn g();\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(3), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 92, _>(
                Ptr::new(rt::literal(
                    b"g = { x: function(){ return this.y }, y: 20 };\neval('g = { x: g.x, y: 30 }');\nreturn g.x();\0",
                )),
                handle::<_, Handle<Smi>>(Smi::from_int(30), TestWithIsolate::i_isolate(self)),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(call_lookup) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        call_lookup.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        call_lookup.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *call_lookup[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CALL_LOOKUP_SLOT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_call_lookup_slot_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CALL_LOOKUP_SLOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterCallLookupSlot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3882)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3882), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3882), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterCallLookupSlotTest>(TestFactoryImpl::<InterpreterTestInterpreterCallLookupSlotTest>::new_interpreter_test_interpreter_call_lookup_slot_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterCallLookupSlotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CALL_LOOKUP_SLOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCallLookupSlotTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterCallLookupSlotTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterCallLookupSlotTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterCallLookupSlotTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterCallLookupSlotTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterCallLookupSlotTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterCallLookupSlotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CALL_LOOKUP_SLOT_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterCallLookupSlotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterCallLookupSlotTestVtable {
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
pub struct InterpreterTestInterpreterLookupSlotWideTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLookupSlotWideTest, base: InterpreterTest);

impl InterpreterTestInterpreterLookupSlotWideTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let function_prologue = c"var f;var x = 1;function f1() {  eval(\"function t() {".p();
        let function_epilogue = c"        }; f = t;\");}f1();".p();
        rt::object!(str_ = ostringstream::construct());
        print_str(str_.cast(), c"var y = 2.3;".p());
        for i in 1..256i32 {
            print_str(print_str(str_.cast(), c"y = ".p()).shl_f64(2.3 + i as f64), c";".p());
        }
        rt::object!(string, mut init_function_body = str_.str());
        rt::scoped!(
            [pair<string, Handle<Object>>; 4],
            lookup_slot = {
                rt::object!(string, t = add_string_copy(init_function_body.p(), c"return x;".p()));
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_5, string);
                rt::temp!(t_4, string);
                [
                    pair::with_u1_string_move(
                        t,
                        Ptr::to(&mut handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self))),
                    ),
                    pair::with_u1_string_move(
                        {
                            add_string_copy(t_2.p(), init_function_body.p(), c"return typeof x;".p());
                            t_2.live()
                        },
                        Ptr::to(&mut factory.new_string_from_static_chars::<7>(
                            Ptr::new(rt::literal(b"number\0")),
                            AllocationType::Young,
                        )),
                    ),
                    pair::with_u1_string_move(
                        {
                            add_string_copy(t_3.p(), init_function_body.p(), c"return x = 10;".p());
                            t_3.live()
                        },
                        Ptr::to(&mut handle::<_, Handle<Smi>>(Smi::from_int(10), TestWithIsolate::i_isolate(self))),
                    ),
                    pair::with_u1_string_move(
                        {
                            add_str_copy(t_5.p(), c"'use strict';".p(), init_function_body.p());
                            add_string(t_4.p(), t_5.live(), c"x = 20; return x;".p());
                            t_4.live()
                        },
                        Ptr::to(&mut handle::<_, Handle<Smi>>(Smi::from_int(20), TestWithIsolate::i_isolate(self))),
                    ),
                ]
            }
        );
        let mut i: usize = 0;
        while i < arraysize!(lookup_slot) {
            {
                let mut script = rt::room!(string);
                {
                    rt::scoped!(string, t = string::with_value(function_prologue, rt::zeroed!(allocator<i8>)));
                    rt::object!(
                        string,
                        t_2 = add_string_string_copy(
                            t.p(),
                            lookup_slot.p().cast::<pair<string, Handle<Object>>>().add(i).first.p()
                        )
                    );
                    rt::scoped!(string, t_3 = string::with_value(function_epilogue, rt::zeroed!(allocator<i8>)));
                    add_string_string(script.p(), t_2, t_3.p());
                }
                let _script = rt::guard(script.p());
                rt::object!(
                    tester = InterpreterTester::construct(TestWithIsolate::i_isolate(self), script.c_str(), c"t".p())
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        lookup_slot.p().cast::<pair<string, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *lookup_slot[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOOKUP_SLOT_WIDE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_lookup_slot_wide_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOOKUP_SLOT_WIDE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLookupSlotWide".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3905)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3905), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3905), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLookupSlotWideTest>(TestFactoryImpl::<InterpreterTestInterpreterLookupSlotWideTest>::new_interpreter_test_interpreter_lookup_slot_wide_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLookupSlotWideTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOOKUP_SLOT_WIDE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLookupSlotWideTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLookupSlotWideTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLookupSlotWideTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLookupSlotWideTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLookupSlotWideTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLookupSlotWideTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterLookupSlotWideTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOOKUP_SLOT_WIDE_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLookupSlotWideTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLookupSlotWideTestVtable {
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
pub struct InterpreterTestInterpreterDeleteLookupSlotTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterDeleteLookupSlotTest, base: InterpreterTest);

impl InterpreterTestInterpreterDeleteLookupSlotTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        // TODO(mythria): Add more tests when we have support for eval/with.
        let function_prologue =
            c"var f;var x = 1;y = 10;var obj = {val:10};var z = 30;function f1() {  var z = 20;  eval(\"function t() {"
                .p();
        let function_epilogue = c"        }; f = t;\");}f1();".p();
        let mut delete_lookup_slot: [pair<Ptr<i8>, Handle<Object>>; 5] = [
            pair::with_u1_i8_handle::<_, 17, _>(Ptr::new(rt::literal(b"return delete x;\0")), factory.false_value()),
            pair::with_u1_i8_handle::<_, 17, _>(Ptr::new(rt::literal(b"return delete y;\0")), factory.true_value()),
            pair::with_u1_i8_handle::<_, 17, _>(Ptr::new(rt::literal(b"return delete z;\0")), factory.false_value()),
            pair::with_u1_i8_handle::<_, 23, _>(
                Ptr::new(rt::literal(b"return delete obj.val;\0")),
                factory.true_value(),
            ),
            pair::with_u1_i8_handle::<_, 37, _>(
                Ptr::new(rt::literal(b"'use strict'; return delete obj.val;\0")),
                factory.true_value(),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(delete_lookup_slot) {
            {
                let mut script = rt::room!(string);
                {
                    rt::scoped!(string, t = string::with_value(function_prologue, rt::zeroed!(allocator<i8>)));
                    rt::scoped!(
                        string,
                        t_2 = string::with_value(
                            delete_lookup_slot.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first,
                            rt::zeroed!(allocator<i8>)
                        )
                    );
                    rt::object!(string, t_3 = add_string_string(t.p(), t_2.p()));
                    rt::scoped!(string, t_4 = string::with_value(function_epilogue, rt::zeroed!(allocator<i8>)));
                    add_string_string(script.p(), t_3, t_4.p());
                }
                let _script = rt::guard(script.p());
                rt::object!(
                    tester = InterpreterTester::construct(TestWithIsolate::i_isolate(self), script.c_str(), c"t".p())
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        delete_lookup_slot.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *delete_lookup_slot[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_DELETE_LOOKUP_SLOT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_delete_lookup_slot_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_DELETE_LOOKUP_SLOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterDeleteLookupSlot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3946)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3946), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3946), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterDeleteLookupSlotTest>(TestFactoryImpl::<InterpreterTestInterpreterDeleteLookupSlotTest>::new_interpreter_test_interpreter_delete_lookup_slot_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterDeleteLookupSlotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_DELETE_LOOKUP_SLOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterDeleteLookupSlotTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterDeleteLookupSlotTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterDeleteLookupSlotTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterDeleteLookupSlotTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterDeleteLookupSlotTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterDeleteLookupSlotTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterDeleteLookupSlotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_DELETE_LOOKUP_SLOT_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterDeleteLookupSlotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterDeleteLookupSlotTestVtable {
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
pub struct InterpreterTestJumpWithConstantsAndWideConstantsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestJumpWithConstantsAndWideConstantsTest, base: InterpreterTest);

impl InterpreterTestJumpWithConstantsAndWideConstantsTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let step: i32 = 13;
        let mut constants: i32 = 11;
        while constants < 256 + 3 * step {
            {
                rt::object!(filler_os = ostringstream::construct());
                // Generate a string that consumes constant pool entries and
                // spread out branch distances in script below.
                for i in 0..constants {
                    print_str(print_str(filler_os.cast(), c"var x_ = 'x_".p()).shl_i32(i), c"';\n".p());
                }
                rt::object!(string, mut filler = filler_os.str());
                rt::object!(script_os = ostringstream::construct());
                {
                    let a = print_str(script_os.cast(), c"function ".p());
                    rt::object!(string, t = InterpreterTester::function_name());
                    print_str(print_string(a, t), c"(a) {\n".p());
                }
                print_string(print_str(script_os.cast(), c"  ".p()), filler.p());
                print_str(script_os.cast(), c"  for (var i = a; i < 2; i++) {\n".p());
                print_string(print_str(script_os.cast(), c"  ".p()), filler.p());
                print_str(
                    print_string(print_str(script_os.cast(), c"    if (i == 0) { ".p()), filler.p()),
                    c"i = 10; continue; }\n".p(),
                );
                print_str(
                    print_string(print_str(script_os.cast(), c"    else if (i == a) { ".p()), filler.p()),
                    c"i = 12; break; }\n".p(),
                );
                print_str(print_string(print_str(script_os.cast(), c"    else { ".p()), filler.p()), c" }\n".p());
                print_str(script_os.cast(), c"  }\n".p());
                print_str(script_os.cast(), c"  return i;\n".p());
                print_str(script_os.cast(), c"}\n".p());
                rt::object!(string, mut script = script_os.str());
                for a in 0..3i32 {
                    rt::object!(
                        tester = InterpreterTester::construct(
                            TestWithIsolate::i_isolate(self),
                            script.c_str(),
                            FUNCTION_NAME.p().cast()
                        )
                    );
                    rt::local!(InterpreterCallableUndefinedReceiverObject, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiverObject, 1>());
                    let argument = Handle::<Object>::from_handle_number(factory.new_number_from_int(a));
                    let return_val = DirectHandle::<Object, Handle<Object>>::from_handle(
                        callable.call(argument).to_handle_checked_2(),
                    );
                    check_eq!(
                        cast::<Smi, Object, _, TaggedSmi>(return_val.deref_object()).value(),
                        *TEST_BODY_RESULTS.p().cast::<i32>().offset(a as isize),
                        c"Cast<Smi>(*return_val).value() == results[a]"
                    );
                }
            }
            constants += step;
        }
    }
}

pub static INTERPRETER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_jump_with_constants_and_wide_constants_test_test_info() {
    *INTERPRETER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"JumpWithConstantsAndWideConstants".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3985)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3985), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 3985), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestJumpWithConstantsAndWideConstantsTest>(TestFactoryImpl::<InterpreterTestJumpWithConstantsAndWideConstantsTest>::new_interpreter_test_jump_with_constants_and_wide_constants_test())).0).release().cast())
    };
}

pub static TEST_BODY_RESULTS: rt::Const<[i32; 3]> = rt::Const::new([11, 12, 2]);

impl InterpreterTestJumpWithConstantsAndWideConstantsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestJumpWithConstantsAndWideConstantsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestJumpWithConstantsAndWideConstantsTest),
    pub delete: unsafe fn(*mut InterpreterTestJumpWithConstantsAndWideConstantsTest),
    pub set_up: unsafe fn(*mut InterpreterTestJumpWithConstantsAndWideConstantsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestJumpWithConstantsAndWideConstantsTest),
    pub test_body: unsafe fn(*mut InterpreterTestJumpWithConstantsAndWideConstantsTest),
    pub setup:
        unsafe fn(*mut InterpreterTestJumpWithConstantsAndWideConstantsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestJumpWithConstantsAndWideConstantsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestJumpWithConstantsAndWideConstantsTestVtable {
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
pub struct InterpreterTestInterpreterEvalTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterEvalTest, base: InterpreterTest);

impl InterpreterTestInterpreterEvalTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut eval: [pair<Ptr<i8>, Handle<Object>>; 16] = [
            pair::with_u1_i8_handle::<_, 19, _>(
                Ptr::new(rt::literal(b"return eval('1;');\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 26, _>(
                Ptr::new(rt::literal(b"return eval('100 * 20;');\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(2000), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 36, _>(
                Ptr::new(rt::literal(b"var x = 10; return eval('x + 20;');\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(30), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 39, _>(
                Ptr::new(rt::literal(b"var x = 10; eval('x = 33;'); return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(33), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 79, _>(
                Ptr::new(rt::literal(
                    b"'use strict'; var x = 20; var z = 0;\neval('var x = 33; z = x;'); return x + z;\0",
                )),
                handle::<_, Handle<Smi>>(Smi::from_int(53), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 59, _>(
                Ptr::new(rt::literal(b"eval('var x = 33;'); eval('var y = x + 20'); return x + y;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(86), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 64, _>(
                Ptr::new(rt::literal(b"var x = 1; eval('for(i = 0; i < 10; i++) x = x + 1;'); return x\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(11), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 43, _>(
                Ptr::new(rt::literal(b"var x = 10; eval('var x = 20;'); return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(20), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 55, _>(
                Ptr::new(rt::literal(b"var x = 1; eval('\"use strict\"; var x = 2;'); return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 55, _>(
                Ptr::new(rt::literal(b"'use strict'; var x = 1; eval('var x = 2;'); return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 46, _>(
                Ptr::new(rt::literal(b"var x = 10; eval('x + 20;'); return typeof x;\0")),
                factory.new_string_from_static_chars::<7>(Ptr::new(rt::literal(b"number\0")), AllocationType::Young),
            ),
            pair::with_u1_i8_handle::<_, 48, _>(
                Ptr::new(rt::literal(b"eval('var y = 10;'); return typeof unallocated;\0")),
                factory
                    .new_string_from_static_chars::<10>(Ptr::new(rt::literal(b"undefined\0")), AllocationType::Young),
            ),
            pair::with_u1_i8_handle::<_, 62, _>(
                Ptr::new(rt::literal(b"'use strict'; eval('var y = 10;'); return typeof unallocated;\0")),
                factory
                    .new_string_from_static_chars::<10>(Ptr::new(rt::literal(b"undefined\0")), AllocationType::Young),
            ),
            pair::with_u1_i8_handle::<_, 38, _>(
                Ptr::new(rt::literal(b"eval('var x = 10;'); return typeof x;\0")),
                factory.new_string_from_static_chars::<7>(Ptr::new(rt::literal(b"number\0")), AllocationType::Young),
            ),
            pair::with_u1_i8_handle::<_, 50, _>(
                Ptr::new(rt::literal(b"var x = {}; eval('var x = 10;'); return typeof x;\0")),
                factory.new_string_from_static_chars::<7>(Ptr::new(rt::literal(b"number\0")), AllocationType::Young),
            ),
            pair::with_u1_i8_handle::<_, 64, _>(
                Ptr::new(rt::literal(b"'use strict'; var x = {}; eval('var x = 10;'); return typeof x;\0")),
                factory.new_string_from_static_chars::<7>(Ptr::new(rt::literal(b"object\0")), AllocationType::Young),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(eval) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        eval.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        eval.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *eval[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_EVAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_eval_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_EVAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"InterpreterEval".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/interpreter/interpreter-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    4019,
                ))
                .0,
            ),
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".p(),
                4019,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".p(),
                4019,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterEvalTest>(
                    TestFactoryImpl::<InterpreterTestInterpreterEvalTest>::new_interpreter_test_interpreter_eval_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl InterpreterTestInterpreterEvalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_EVAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterEvalTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterEvalTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterEvalTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterEvalTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterEvalTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterEvalTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterEvalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_EVAL_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterEvalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterEvalTestVtable {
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
pub struct InterpreterTestInterpreterEvalParamsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterEvalParamsTest, base: InterpreterTest);

impl InterpreterTestInterpreterEvalParamsTest {
    pub unsafe fn test_body(&self) {
        let mut eval_params: [pair<Ptr<i8>, Handle<Object>>; 3] = [
            pair::with_u1_i8_handle::<_, 36, _>(
                Ptr::new(rt::literal(b"var x = 10; return eval('x + p1;');\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(30), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 40, _>(
                Ptr::new(rt::literal(b"var x = 10; eval('p1 = x;'); return p1;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(10), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 70, _>(
                Ptr::new(rt::literal(b"var a = 10;function inner() { return eval('a + p1;');}return inner();\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(30), TestWithIsolate::i_isolate(self)),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(eval_params) {
            {
                let mut source = rt::room!(string);
                {
                    rt::object!(string, t = InterpreterTester::function_name());
                    rt::object!(string, t_3 = add_str(c"function ".p(), t));
                    rt::object!(string, t_2 = add_string(t_3, c"(p1) {".p()));
                    rt::object!(
                        string,
                        t_4 = add_string(t_2, eval_params.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first)
                    );
                    add_string(source.p(), t_4, c"}".p());
                }
                let _source = rt::guard(source.p());
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiverObject, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiverObject, 1>());
                let return_value = DirectHandle::<Object, Handle<Object>>::from_handle(
                    callable
                        .call(Handle::from_handle_smi(handle(Smi::from_int(20), TestWithIsolate::i_isolate(self))))
                        .to_handle_checked_2(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        eval_params.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *eval_params[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_EVAL_PARAMS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_eval_params_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_EVAL_PARAMS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterEvalParams".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4065)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4065), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4065), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterEvalParamsTest>(TestFactoryImpl::<InterpreterTestInterpreterEvalParamsTest>::new_interpreter_test_interpreter_eval_params_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterEvalParamsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_EVAL_PARAMS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterEvalParamsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterEvalParamsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterEvalParamsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterEvalParamsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterEvalParamsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterEvalParamsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterEvalParamsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_EVAL_PARAMS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterEvalParamsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterEvalParamsTestVtable {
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
pub struct InterpreterTestInterpreterEvalGlobalTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterEvalGlobalTest, base: InterpreterTest);

impl InterpreterTestInterpreterEvalGlobalTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut eval_global: [pair<Ptr<i8>, Handle<Object>>; 2] = [pair::with_u1_i8_handle::<_, 118, _>(Ptr::new(rt::literal(b"function add_global() { eval('function test() { z = 33; }; test()'); };function f() { add_global(); return z; }; f();\0")), handle::<_, Handle<Smi>>(Smi::from_int(33), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 164, _>(Ptr::new(rt::literal(b"function add_global() {\n eval('\"use strict\"; function test() { y = 33; };      try { test() } catch(e) {}');\n}\nfunction f() { add_global(); return typeof y; } f();\0")), factory.new_string_from_static_chars::<10>(Ptr::new(rt::literal(b"undefined\0")), AllocationType::Young))];
        let mut i: usize = 0;
        while i < arraysize!(eval_global) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        eval_global.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first,
                        c"test".p()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        eval_global.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *eval_global[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_EVAL_GLOBAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_eval_global_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_EVAL_GLOBAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterEvalGlobal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4089)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4089), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4089), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterEvalGlobalTest>(TestFactoryImpl::<InterpreterTestInterpreterEvalGlobalTest>::new_interpreter_test_interpreter_eval_global_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterEvalGlobalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_EVAL_GLOBAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterEvalGlobalTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterEvalGlobalTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterEvalGlobalTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterEvalGlobalTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterEvalGlobalTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterEvalGlobalTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterEvalGlobalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_EVAL_GLOBAL_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterEvalGlobalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterEvalGlobalTestVtable {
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
pub struct InterpreterTestInterpreterEvalVariableDeclTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterEvalVariableDeclTest, base: InterpreterTest);

impl InterpreterTestInterpreterEvalVariableDeclTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        // TODO(mythria): Add tests with const declarations.
        let mut eval_global: [pair<Ptr<i8>, Handle<Object>>; 7] = [pair::with_u1_i8_handle::<_, 53, _>(Ptr::new(rt::literal(b"function f() { eval('var x = 10; x++;'); return x; }\0")), handle::<_, Handle<Smi>>(Smi::from_int(11), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 65, _>(Ptr::new(rt::literal(b"function f() { var x = 20; eval('var x = 10; x++;'); return x; }\0")), handle::<_, Handle<Smi>>(Smi::from_int(11), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 79, _>(Ptr::new(rt::literal(b"function f() { var x = 20; eval('\"use strict\"; var x = 10; x++;'); return x; }\0")), handle::<_, Handle<Smi>>(Smi::from_int(20), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 75, _>(Ptr::new(rt::literal(b"function f() { var y = 30; eval('var x = {1:20}; x[2]=y;'); return x[2]; }\0")), handle::<_, Handle<Smi>>(Smi::from_int(30), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 64, _>(Ptr::new(rt::literal(b"function f() { eval('var x = {name:\"test\"};'); return x.name; }\0")), factory.new_string_from_static_chars::<5>(Ptr::new(rt::literal(b"test\0")), AllocationType::Young)), pair::with_u1_i8_handle::<_, 94, _>(Ptr::new(rt::literal(b"function f() {  eval('var x = [{name:\"test\"}, {type:\"cc\"}];');  return x[1].type+x[0].name; }\0")), factory.new_string_from_static_chars::<7>(Ptr::new(rt::literal(b"cctest\0")), AllocationType::Young)), pair::with_u1_i8_handle::<_, 162, _>(Ptr::new(rt::literal(b"function f() {\n var x = 3;\n var get_eval_x;\n eval('\"use strict\";       var x = 20;       get_eval_x = function func() {return x;};');\n return get_eval_x() + x;\n}\0")), handle::<_, Handle<Smi>>(Smi::from_int(23), TestWithIsolate::i_isolate(self)))];
        let mut i: usize = 0;
        while i < arraysize!(eval_global) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        eval_global.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first,
                        c"*".p()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        eval_global.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *eval_global[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_EVAL_VARIABLE_DECL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_eval_variable_decl_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_EVAL_VARIABLE_DECL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterEvalVariableDecl".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4113)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4113), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4113), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterEvalVariableDeclTest>(TestFactoryImpl::<InterpreterTestInterpreterEvalVariableDeclTest>::new_interpreter_test_interpreter_eval_variable_decl_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterEvalVariableDeclTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_EVAL_VARIABLE_DECL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterEvalVariableDeclTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterEvalVariableDeclTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterEvalVariableDeclTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterEvalVariableDeclTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterEvalVariableDeclTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterEvalVariableDeclTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterEvalVariableDeclTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_EVAL_VARIABLE_DECL_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterEvalVariableDeclTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterEvalVariableDeclTestVtable {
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
pub struct InterpreterTestInterpreterEvalFunctionDeclTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterEvalFunctionDeclTest, base: InterpreterTest);

impl InterpreterTestInterpreterEvalFunctionDeclTest {
    pub unsafe fn test_body(&self) {
        let mut eval_func_decl: [pair<Ptr<i8>, Handle<Object>>; 1] = [pair::with_u1_i8_handle::<_, 108, _>(Ptr::new(rt::literal(b"function f() {\n var x = 3;\n eval('var x = 20;       function get_x() {return x;};');\n return get_x() + x;\n}\0")), handle::<_, Handle<Smi>>(Smi::from_int(40), TestWithIsolate::i_isolate(self)))];
        let mut i: usize = 0;
        while i < arraysize!(eval_func_decl) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        eval_func_decl.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first,
                        c"*".p()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        eval_func_decl.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *eval_func_decl[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_EVAL_FUNCTION_DECL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_eval_function_decl_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_EVAL_FUNCTION_DECL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterEvalFunctionDecl".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4160)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4160), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4160), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterEvalFunctionDeclTest>(TestFactoryImpl::<InterpreterTestInterpreterEvalFunctionDeclTest>::new_interpreter_test_interpreter_eval_function_decl_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterEvalFunctionDeclTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_EVAL_FUNCTION_DECL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterEvalFunctionDeclTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterEvalFunctionDeclTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterEvalFunctionDeclTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterEvalFunctionDeclTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterEvalFunctionDeclTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterEvalFunctionDeclTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterEvalFunctionDeclTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_EVAL_FUNCTION_DECL_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterEvalFunctionDeclTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterEvalFunctionDeclTestVtable {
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
pub struct InterpreterTestInterpreterWideRegisterArithmeticTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterWideRegisterArithmeticTest, base: InterpreterTest);

impl InterpreterTestInterpreterWideRegisterArithmeticTest {
    pub unsafe fn test_body(&self) {
        rt::object!(os = ostringstream::construct());
        {
            let a = print_str(os.cast(), c"function ".p());
            rt::object!(string, t = InterpreterTester::function_name());
            print_str(print_string(a, t), c"(arg) {\n".p());
        }
        print_str(os.cast(), c"  var retval = -77;\n".p());
        for i in 0..MAX_REGISTER_FOR_TEST {
            print_str(
                print_str(print_str(os.cast(), c"  var x".p()).shl_usize(i), c" = ".p()).shl_usize(i),
                c";\n".p(),
            );
        }
        for i in 0..MAX_REGISTER_FOR_TEST / 2 {
            let j = MAX_REGISTER_FOR_TEST - i - 1;
            print_str(print_str(os.cast(), c"  var tmp = x".p()).shl_usize(j), c";\n".p());
            print_str(
                print_str(print_str(os.cast(), c"  var x".p()).shl_usize(j), c" = x".p()).shl_usize(i),
                c";\n".p(),
            );
            print_str(print_str(os.cast(), c"  var x".p()).shl_usize(i), c" = tmp;\n".p());
        }
        for i in 0..MAX_REGISTER_FOR_TEST / 2 {
            let j = MAX_REGISTER_FOR_TEST - i - 1;
            print_str(print_str(os.cast(), c"  var tmp = x".p()).shl_usize(j), c";\n".p());
            print_str(
                print_str(print_str(os.cast(), c"  var x".p()).shl_usize(j), c" = x".p()).shl_usize(i),
                c";\n".p(),
            );
            print_str(print_str(os.cast(), c"  var x".p()).shl_usize(i), c" = tmp;\n".p());
        }
        for i in 0..MAX_REGISTER_FOR_TEST {
            //
            //
            print_str(
                print_str(
                    print_str(
                        print_str(print_str(os.cast(), c"  if (arg == ".p()).shl_usize(i), c") {\n".p()),
                        c"    retval = x".p(),
                    )
                    .shl_usize(i),
                    c";\n".p(),
                ),
                c"  }\n".p(),
            ); //
        }
        print_str(os.cast(), c"  return retval;\n".p());
        print_str(os.cast(), c"}\n".p());
        rt::object!(string, mut source = os.str());
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(self),
                source.c_str(),
                FUNCTION_NAME.p().cast()
            )
        );
        rt::local!(InterpreterCallableUndefinedReceiverObject, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiverObject, 1>());
        for i in 0..MAX_REGISTER_FOR_TEST {
            let arg =
                Handle::<Object>::from_handle_smi(handle(Smi::from_int(i as i32), TestWithIsolate::i_isolate(self)));
            let return_value =
                DirectHandle::<Object, Handle<Object>>::from_handle(callable.call(arg).to_handle_checked_2());
            check!(
                Object::same_value(return_value.deref_object(), arg.deref_object()),
                c"Object::SameValue(*return_value, *arg)"
            );
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_WIDE_REGISTER_ARITHMETIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_wide_register_arithmetic_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_WIDE_REGISTER_ARITHMETIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterWideRegisterArithmetic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4180)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4180), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4180), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterWideRegisterArithmeticTest>(TestFactoryImpl::<InterpreterTestInterpreterWideRegisterArithmeticTest>::new_interpreter_test_interpreter_wide_register_arithmetic_test())).0).release().cast())
    };
}

pub const MAX_REGISTER_FOR_TEST: usize = 150;

impl InterpreterTestInterpreterWideRegisterArithmeticTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_WIDE_REGISTER_ARITHMETIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterWideRegisterArithmeticTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterWideRegisterArithmeticTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterWideRegisterArithmeticTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterWideRegisterArithmeticTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterWideRegisterArithmeticTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterWideRegisterArithmeticTest),
    pub setup:
        unsafe fn(*mut InterpreterTestInterpreterWideRegisterArithmeticTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_WIDE_REGISTER_ARITHMETIC_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterWideRegisterArithmeticTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterWideRegisterArithmeticTestVtable {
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
pub struct InterpreterTestInterpreterCallWideRegistersTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterCallWideRegistersTest, base: InterpreterTest);

impl InterpreterTestInterpreterCallWideRegistersTest {
    pub unsafe fn test_body(&self) {
        let mut pass: i32 = 0;
        while pass < 3 {
            {
                rt::object!(os = ostringstream::construct());
                let mut i: i32 = 0;
                while i < pass.wrapping_mul(97) {
                    print_str(
                        print_str(print_str(os.cast(), c"var x".p()).shl_i32(i), c" = ".p()).shl_i32(i),
                        c"\n".p(),
                    );
                    i += 1;
                }
                print_str(os.cast(), c"return String.fromCharCode(".p());
                os.cast::<ostream>().shl_i32(START_CHAR);
                let mut i: i32 = 1;
                while i < TEST_BODY_LENGTH {
                    print_str(os.cast(), c",".p()).shl_i32(START_CHAR + i % TEST_BODY_PERIOD);
                    i += 1;
                }
                print_str(os.cast(), c");".p());
                rt::local!(source, string);
                {
                    rt::object!(string, t = os.str());
                    InterpreterTester::source_for_body(source, t.c_str());
                }
                let _source = rt::guard(source);
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_val =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                let return_string = cast::<String, Object, _, DirectHandle<String>>(return_val);
                let _cmp = cmp_eq_impl_i32_lhs(return_string.length(), TEST_BODY_LENGTH);
                rt::check!(_cmp, v8_fatal, c"return_string->length() == kLength");
                let mut i: i32 = 0;
                while i < TEST_BODY_LENGTH {
                    let _cmp = cmp_eq_impl_u16(return_string.get(i as u32), 65 + i % TEST_BODY_PERIOD);
                    rt::check!(_cmp, v8_fatal, c"return_string->Get(i) == 65 + (i % kPeriod)");
                    i += 1;
                }
            }
            pass += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CALL_WIDE_REGISTERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_call_wide_registers_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CALL_WIDE_REGISTERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterCallWideRegisters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4218)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4218), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4218), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterCallWideRegistersTest>(TestFactoryImpl::<InterpreterTestInterpreterCallWideRegistersTest>::new_interpreter_test_interpreter_call_wide_registers_test())).0).release().cast())
    };
}

pub const TEST_BODY_PERIOD: i32 = 25;

pub const TEST_BODY_LENGTH: i32 = 512;

pub const START_CHAR: i32 = 65;

impl InterpreterTestInterpreterCallWideRegistersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CALL_WIDE_REGISTERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCallWideRegistersTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterCallWideRegistersTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterCallWideRegistersTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterCallWideRegistersTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterCallWideRegistersTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterCallWideRegistersTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterCallWideRegistersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CALL_WIDE_REGISTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterCallWideRegistersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterCallWideRegistersTestVtable {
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
pub struct InterpreterTestInterpreterWideParametersPickOneTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterWideParametersPickOneTest, base: InterpreterTest);

impl InterpreterTestInterpreterWideParametersPickOneTest {
    pub unsafe fn test_body(&self) {
        for parameter in 0..10i32 {
            rt::object!(os = ostringstream::construct());
            {
                let a = print_str(os.cast(), c"function ".p());
                rt::object!(string, t = InterpreterTester::function_name());
                print_str(print_string(a, t), c"(arg) {\n".p());
            }
            print_str(os.cast(), c"  function selector(i".p());
            for i in 0..PARAMETER_COUNT {
                print_str(print_str(os.cast(), c",".p()), c"a".p()).shl_i32(i);
            }
            print_str(os.cast(), c") {\n".p());
            print_str(print_str(os.cast(), c"  return a".p()).shl_i32(parameter), c";\n".p());
            print_str(os.cast(), c"  };\n".p());
            print_str(os.cast(), c"  return selector(arg".p());
            for i in 0..PARAMETER_COUNT {
                print_str(os.cast(), c",".p()).shl_i32(i);
            }
            print_str(os.cast(), c");".p());
            print_str(os.cast(), c"}\n".p());
            rt::object!(string, mut source = os.str());
            rt::object!(
                tester = InterpreterTester::construct(TestWithIsolate::i_isolate(self), source.c_str(), c"*".p())
            );
            rt::local!(InterpreterCallableUndefinedReceiverObject, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiverObject, 1>());
            let arg =
                Handle::<Object>::from_handle_smi(handle(Smi::from_int(0xAA55), TestWithIsolate::i_isolate(self)));
            let return_value =
                DirectHandle::<Object, Handle<Object>>::from_handle(callable.call(arg).to_handle_checked_2());
            let actual = cast::<Smi, Object, _, TaggedSmi>(return_value.deref_object());
            check_eq!(actual.value(), parameter, c"actual.value() == parameter");
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_WIDE_PARAMETERS_PICK_ONE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_wide_parameters_pick_one_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_WIDE_PARAMETERS_PICK_ONE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterWideParametersPickOne".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4246)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4246), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4246), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterWideParametersPickOneTest>(TestFactoryImpl::<InterpreterTestInterpreterWideParametersPickOneTest>::new_interpreter_test_interpreter_wide_parameters_pick_one_test())).0).release().cast())
    };
}

pub const PARAMETER_COUNT: i32 = 130;

impl InterpreterTestInterpreterWideParametersPickOneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_WIDE_PARAMETERS_PICK_ONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterWideParametersPickOneTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterWideParametersPickOneTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterWideParametersPickOneTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterWideParametersPickOneTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterWideParametersPickOneTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterWideParametersPickOneTest),
    pub setup:
        unsafe fn(*mut InterpreterTestInterpreterWideParametersPickOneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_WIDE_PARAMETERS_PICK_ONE_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterWideParametersPickOneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterWideParametersPickOneTestVtable {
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
pub struct InterpreterTestInterpreterWideParametersSummationTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterWideParametersSummationTest, base: InterpreterTest);

impl InterpreterTestInterpreterWideParametersSummationTest {
    pub unsafe fn test_body(&self) {
        rt::object!(os = ostringstream::construct());
        {
            let a = print_str(os.cast(), c"function ".p());
            rt::object!(string, t = InterpreterTester::function_name());
            print_str(print_string(a, t), c"(arg) {\n".p());
        }
        print_str(os.cast(), c"  function summation(i".p());
        let mut i: i32 = 0;
        while i < *TEST_BODY_PARAMETER_COUNT.p() {
            print_str(print_str(os.cast(), c",".p()), c"a".p()).shl_i32(i);
            i += 1;
        }
        print_str(os.cast(), c") {\n".p());
        print_str(print_str(os.cast(), c"    var sum = ".p()).shl_i32(*BASE_VALUE.p()), c";\n".p());
        print_str(os.cast(), c"    switch(i) {\n".p());
        let mut i: i32 = 0;
        while i < *TEST_BODY_PARAMETER_COUNT.p() {
            let j = (*TEST_BODY_PARAMETER_COUNT.p()).wrapping_sub(i).wrapping_sub(1);
            print_str(
                print_str(print_str(os.cast(), c"      case ".p()).shl_i32(j), c": sum += a".p()).shl_i32(j),
                c";\n".p(),
            );
            i += 1;
        }
        print_str(os.cast(), c"  }\n".p());
        print_str(os.cast(), c"    return sum;\n".p());
        print_str(os.cast(), c"  };\n".p());
        print_str(os.cast(), c"  return summation(arg".p());
        let mut i: i32 = 0;
        while i < *TEST_BODY_PARAMETER_COUNT.p() {
            print_str(os.cast(), c",".p()).shl_i32(i);
            i += 1;
        }
        print_str(os.cast(), c");".p());
        print_str(os.cast(), c"}\n".p());
        rt::object!(string, mut source = os.str());
        rt::object!(tester = InterpreterTester::construct(TestWithIsolate::i_isolate(self), source.c_str(), c"*".p()));
        rt::local!(InterpreterCallableUndefinedReceiverObject, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiverObject, 1>());
        let mut i: i32 = 0;
        while i < *TEST_BODY_PARAMETER_COUNT.p() {
            let arg = Handle::<Object>::from_handle_smi(handle(Smi::from_int(i), TestWithIsolate::i_isolate(self)));
            let return_value =
                DirectHandle::<Object, Handle<Object>>::from_handle(callable.call(arg).to_handle_checked_2());
            let expected = (*BASE_VALUE.p()).wrapping_add(i.wrapping_mul(i + 1) / 2);
            let actual = cast::<Smi, Object, _, TaggedSmi>(return_value.deref_object());
            check_eq!(actual.value(), expected, c"actual.value() == expected");
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_WIDE_PARAMETERS_SUMMATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_wide_parameters_summation_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_WIDE_PARAMETERS_SUMMATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterWideParametersSummation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4276)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4276), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4276), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterWideParametersSummationTest>(TestFactoryImpl::<InterpreterTestInterpreterWideParametersSummationTest>::new_interpreter_test_interpreter_wide_parameters_summation_test())).0).release().cast())
    };
}

pub static TEST_BODY_PARAMETER_COUNT: rt::Global<i32> = rt::Global::new(200);

pub static BASE_VALUE: rt::Global<i32> = rt::Global::new(17000);

impl InterpreterTestInterpreterWideParametersSummationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_WIDE_PARAMETERS_SUMMATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterWideParametersSummationTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterWideParametersSummationTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterWideParametersSummationTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterWideParametersSummationTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterWideParametersSummationTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterWideParametersSummationTest),
    pub setup:
        unsafe fn(*mut InterpreterTestInterpreterWideParametersSummationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_WIDE_PARAMETERS_SUMMATION_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterWideParametersSummationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterWideParametersSummationTestVtable {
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
pub struct InterpreterTestInterpreterWithStatementTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterWithStatementTest, base: InterpreterTest);

impl InterpreterTestInterpreterWithStatementTest {
    pub unsafe fn test_body(&self) {
        let mut with_stmt: [pair<Ptr<i8>, Handle<Object>>; 4] = [
            pair::with_u1_i8_handle::<_, 23, _>(
                Ptr::new(rt::literal(b"with({x:42}) return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(42), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 34, _>(
                Ptr::new(rt::literal(b"with({}) { var y = 10; return y;}\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(10), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 85, _>(
                Ptr::new(rt::literal(
                    b"var y = {x:42}; function inner() {   var x = 20;   with(y) return x;}return inner();\0",
                )),
                handle::<_, Handle<Smi>>(Smi::from_int(42), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 87, _>(
                Ptr::new(rt::literal(
                    b"var y = {x:42}; function inner(o) {   var x = 20;   with(o) return x;}return inner(y);\0",
                )),
                handle::<_, Handle<Smi>>(Smi::from_int(42), TestWithIsolate::i_isolate(self)),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(with_stmt) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        with_stmt.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        with_stmt.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *with_stmt[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_WITH_STATEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_with_statement_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_WITH_STATEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterWithStatement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4316)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4316), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4316), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterWithStatementTest>(TestFactoryImpl::<InterpreterTestInterpreterWithStatementTest>::new_interpreter_test_interpreter_with_statement_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterWithStatementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_WITH_STATEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterWithStatementTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterWithStatementTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterWithStatementTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterWithStatementTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterWithStatementTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterWithStatementTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterWithStatementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_WITH_STATEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterWithStatementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterWithStatementTestVtable {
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
pub struct InterpreterTestInterpreterClassLiteralsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterClassLiteralsTest, base: InterpreterTest);

impl InterpreterTestInterpreterClassLiteralsTest {
    pub unsafe fn test_body(&self) {
        let mut examples: [pair<Ptr<i8>, Handle<Object>>; 7] = [pair::with_u1_i8_handle::<_, 104, _>(Ptr::new(rt::literal(b"class C {\n  constructor(x) { this.x_ = x; }\n  method() { return this.x_; }\n}\nreturn new C(99).method();\0")), handle::<_, Handle<Smi>>(Smi::from_int(99), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 115, _>(Ptr::new(rt::literal(b"class C {\n  constructor(x) { this.x_ = x; }\n  static static_method(x) { return x; }\n}\nreturn C.static_method(101);\0")), handle::<_, Handle<Smi>>(Smi::from_int(101), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 55, _>(Ptr::new(rt::literal(b"class C {\n  get x() { return 102; }\n}\nreturn new C().x\0")), handle::<_, Handle<Smi>>(Smi::from_int(102), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 56, _>(Ptr::new(rt::literal(b"class C {\n  static get x() { return 103; }\n}\nreturn C.x\0")), handle::<_, Handle<Smi>>(Smi::from_int(103), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 148, _>(Ptr::new(rt::literal(b"class C {\n  constructor() { this.x_ = 0; }  set x(value) { this.x_ = value; }\n  get x() { return this.x_; }\n}\nvar c = new C();c.x = 104;return c.x;\0")), handle::<_, Handle<Smi>>(Smi::from_int(104), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 112, _>(Ptr::new(rt::literal(b"var x = 0;class C {\n  static set x(value) { x = value; }\n  static get x() { return x; }\n}\nC.x = 105;return C.x;\0")), handle::<_, Handle<Smi>>(Smi::from_int(105), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 78, _>(Ptr::new(rt::literal(b"var method = 'f';class C {\n  [method]() { return 106; }\n}\nreturn new C().f();\0")), handle::<_, Handle<Smi>>(Smi::from_int(106), TestWithIsolate::i_isolate(self)))];
        let mut i: usize = 0;
        while i < arraysize!(examples) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        examples.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(TestWithIsolate::i_isolate(self), source.c_str(), c"*".p())
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        examples.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *examples[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CLASS_LITERALS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_class_literals_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CLASS_LITERALS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterClassLiterals".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4347)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4347), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4347), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterClassLiteralsTest>(TestFactoryImpl::<InterpreterTestInterpreterClassLiteralsTest>::new_interpreter_test_interpreter_class_literals_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterClassLiteralsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CLASS_LITERALS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterClassLiteralsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterClassLiteralsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterClassLiteralsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterClassLiteralsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterClassLiteralsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterClassLiteralsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterClassLiteralsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CLASS_LITERALS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterClassLiteralsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterClassLiteralsTestVtable {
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
pub struct InterpreterTestInterpreterClassAndSuperClassTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterClassAndSuperClassTest, base: InterpreterTest);

impl InterpreterTestInterpreterClassAndSuperClassTest {
    pub unsafe fn test_body(&self) {
        let mut examples: [pair<Ptr<i8>, Handle<Object>>; 5] = [pair::with_u1_i8_handle::<_, 222, _>(Ptr::new(rt::literal(b"class A {\n  constructor(x) { this.x_ = x; }\n  method() { return this.x_; }\n}\nclass B extends A {\n   constructor(x, y) { super(x); this.y_ = y; }\n   method() { return super.method() + 1; }\n}\nreturn new B(998, 0).method();\n\0")), handle::<_, Handle<Smi>>(Smi::from_int(999), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 197, _>(Ptr::new(rt::literal(b"class A {\n  constructor() { this.x_ = 2; this.y_ = 3; }\n}\nclass B extends A {\n  constructor() { super(); }  method() { this.x_++; this.y_++; return this.x_ + this.y_; }\n}\nreturn new B().method();\n\0")), handle::<_, Handle<Smi>>(Smi::from_int(7), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 138, _>(Ptr::new(rt::literal(b"var calls = 0;\nclass B {}\nB.prototype.x = 42;\nclass C extends B {\n  constructor() {\n    super();\n    calls++;\n  }\n}\nnew C;\nreturn calls;\n\0")), handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 168, _>(Ptr::new(rt::literal(b"class A {\n  method() { return 1; }\n  get x() { return 2; }\n}\nclass B extends A {\n  method() { return super.x === 2 ? super.method() : -1; }\n}\nreturn new B().method();\n\0")), handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithIsolate::i_isolate(self))), pair::with_u1_i8_handle::<_, 77, _>(Ptr::new(rt::literal(b"var object = { setY(v) { super.y = v; }};\nobject.setY(10);\nreturn object.y;\n\0")), handle::<_, Handle<Smi>>(Smi::from_int(10), TestWithIsolate::i_isolate(self)))];
        let mut i: usize = 0;
        while i < arraysize!(examples) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        examples.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(TestWithIsolate::i_isolate(self), source.c_str(), c"*".p())
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        examples.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *examples[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CLASS_AND_SUPER_CLASS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_class_and_super_class_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CLASS_AND_SUPER_CLASS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterClassAndSuperClass".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4406)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4406), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4406), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterClassAndSuperClassTest>(TestFactoryImpl::<InterpreterTestInterpreterClassAndSuperClassTest>::new_interpreter_test_interpreter_class_and_super_class_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterClassAndSuperClassTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CLASS_AND_SUPER_CLASS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterClassAndSuperClassTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterClassAndSuperClassTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterClassAndSuperClassTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterClassAndSuperClassTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterClassAndSuperClassTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterClassAndSuperClassTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterClassAndSuperClassTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CLASS_AND_SUPER_CLASS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterClassAndSuperClassTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterClassAndSuperClassTestVtable {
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
pub struct InterpreterTestInterpreterConstDeclarationTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterConstDeclarationTest, base: InterpreterTest);

impl InterpreterTestInterpreterConstDeclarationTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        // const declarations are block scoped.
        let mut const_decl: [pair<Ptr<i8>, Handle<Object>>; 12] = [
            pair::with_u1_i8_handle::<_, 23, _>(
                Ptr::new(rt::literal(b"const x = 3; return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(3), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 34, _>(
                Ptr::new(rt::literal(b"let x = 10; x = x + 20; return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(30), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 30, _>(
                Ptr::new(rt::literal(b"let x = 10; x = 20; return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(20), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 25, _>(
                Ptr::new(rt::literal(b"let x; x = 20; return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(20), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 17, _>(
                Ptr::new(rt::literal(b"let x; return x;\0")),
                factory.undefined_value(),
            ),
            pair::with_u1_i8_handle::<_, 38, _>(
                Ptr::new(rt::literal(b"var x = 10; { let x = 30; } return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(10), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 38, _>(
                Ptr::new(rt::literal(b"let x = 10; { let x = 20; } return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(10), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 43, _>(
                Ptr::new(rt::literal(b"var x = 10; eval('let x = 20;'); return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(10), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 45, _>(
                Ptr::new(rt::literal(b"var x = 10; eval('const x = 20;'); return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(10), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 40, _>(
                Ptr::new(rt::literal(b"var x = 10; { const x = 20; } return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(10), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 50, _>(
                Ptr::new(rt::literal(b"var x = 10; { const x = 20; return x;} return -1;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(20), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 82, _>(
                Ptr::new(rt::literal(
                    b"var a = 10;\nfor (var i = 0; i < 10; ++i) {\n const x = i;\n a = a + x;\n}\nreturn a;\n\0",
                )),
                handle::<_, Handle<Smi>>(Smi::from_int(55), TestWithIsolate::i_isolate(self)),
            ),
        ];
        // Tests for sloppy mode.
        let mut i: usize = 0;
        while i < arraysize!(const_decl) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        const_decl.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        const_decl.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *const_decl[i].second)"
                );
            }
            i += 1;
        }
        // Tests for strict mode.
        let mut i: usize = 0;
        while i < arraysize!(const_decl) {
            {
                rt::object!(string, mut strict_body = add_str(c"'use strict'; ".p(), Ptr::to(&mut rt::scoped(string::with_value(const_decl.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first, rt::zeroed!(allocator<i8>))).0)));
                rt::object!(string, source = InterpreterTester::source_for_body(strict_body.c_str()));
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        const_decl.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *const_decl[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONST_DECLARATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_const_declaration_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONST_DECLARATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterConstDeclaration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4463)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4463), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4463), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterConstDeclarationTest>(TestFactoryImpl::<InterpreterTestInterpreterConstDeclarationTest>::new_interpreter_test_interpreter_const_declaration_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterConstDeclarationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CONST_DECLARATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConstDeclarationTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterConstDeclarationTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterConstDeclarationTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterConstDeclarationTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterConstDeclarationTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterConstDeclarationTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterConstDeclarationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CONST_DECLARATION_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterConstDeclarationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterConstDeclarationTestVtable {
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
pub struct InterpreterTestInterpreterConstDeclarationLookupSlotsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterConstDeclarationLookupSlotsTest, base: InterpreterTest);

impl InterpreterTestInterpreterConstDeclarationLookupSlotsTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut const_decl: [pair<Ptr<i8>, Handle<Object>>; 4] = [
            pair::with_u1_i8_handle::<_, 50, _>(
                Ptr::new(rt::literal(b"const x = 3; function f1() {return x;}; return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(3), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 61, _>(
                Ptr::new(rt::literal(b"let x = 10; x = x + 20; function f1() {return x;}; return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(30), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 52, _>(
                Ptr::new(rt::literal(b"let x; x = 20; function f1() {return x;}; return x;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(20), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 44, _>(
                Ptr::new(rt::literal(b"let x; function f1() {return x;}; return x;\0")),
                factory.undefined_value(),
            ),
        ];
        // Tests for sloppy mode.
        let mut i: usize = 0;
        while i < arraysize!(const_decl) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        const_decl.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        const_decl.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *const_decl[i].second)"
                );
            }
            i += 1;
        }
        // Tests for strict mode.
        let mut i: usize = 0;
        while i < arraysize!(const_decl) {
            {
                rt::object!(string, mut strict_body = add_str(c"'use strict'; ".p(), Ptr::to(&mut rt::scoped(string::with_value(const_decl.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first, rt::zeroed!(allocator<i8>))).0)));
                rt::object!(string, source = InterpreterTester::source_for_body(strict_body.c_str()));
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        const_decl.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *const_decl[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONST_DECLARATION_LOOKUP_SLOTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_const_declaration_lookup_slots_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONST_DECLARATION_LOOKUP_SLOTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterConstDeclarationLookupSlots".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4517)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4517), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4517), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterConstDeclarationLookupSlotsTest>(TestFactoryImpl::<InterpreterTestInterpreterConstDeclarationLookupSlotsTest>::new_interpreter_test_interpreter_const_declaration_lookup_slots_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterConstDeclarationLookupSlotsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CONST_DECLARATION_LOOKUP_SLOTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConstDeclarationLookupSlotsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterConstDeclarationLookupSlotsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterConstDeclarationLookupSlotsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterConstDeclarationLookupSlotsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterConstDeclarationLookupSlotsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterConstDeclarationLookupSlotsTest),
    pub setup:
        unsafe fn(*mut InterpreterTestInterpreterConstDeclarationLookupSlotsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CONST_DECLARATION_LOOKUP_SLOTS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterConstDeclarationLookupSlotsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterConstDeclarationLookupSlotsTestVtable {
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
pub struct InterpreterTestInterpreterConstInLookupContextChainTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterConstInLookupContextChainTest, base: InterpreterTest);

impl InterpreterTestInterpreterConstInLookupContextChainTest {
    pub unsafe fn test_body(&self) {
        let prologue = c"function OuterMost() {\n  const outerConst = 10;\n  let outerLet = 20;\n  function Outer() {\n    function Inner() {\n      this.innerFunc = function() { ".p();
        let epilogue = c"      }\n    }\n    this.getInnerFunc =         function() {return new Inner().innerFunc;}\n  }\n  this.getOuterFunc =     function() {return new Outer().getInnerFunc();}}\nvar f = new OuterMost().getOuterFunc();\nf();\n".p();
        let mut const_decl: [pair<Ptr<i8>, Handle<Object>>; 6] = [
            pair::with_u1_i8_handle::<_, 19, _>(
                Ptr::new(rt::literal(b"return outerConst;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(10), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 17, _>(
                Ptr::new(rt::literal(b"return outerLet;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(20), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 32, _>(
                Ptr::new(rt::literal(b"outerLet = 30; return outerLet;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(30), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 36, _>(
                Ptr::new(rt::literal(b"var outerLet = 40; return outerLet;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(40), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 40, _>(
                Ptr::new(rt::literal(b"var outerConst = 50; return outerConst;\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(50), TestWithIsolate::i_isolate(self)),
            ),
            pair::with_u1_i8_handle::<_, 48, _>(
                Ptr::new(rt::literal(b"try { outerConst = 30 } catch(e) { return -1; }\0")),
                handle::<_, Handle<Smi>>(Smi::from_int(-1), TestWithIsolate::i_isolate(self)),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(const_decl) {
            {
                let mut script = rt::room!(string);
                {
                    rt::scoped!(string, t = string::with_value(prologue, rt::zeroed!(allocator<i8>)));
                    rt::scoped!(
                        string,
                        t_2 = string::with_value(
                            const_decl.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first,
                            rt::zeroed!(allocator<i8>)
                        )
                    );
                    rt::object!(string, t_3 = add_string_string(t.p(), t_2.p()));
                    rt::scoped!(string, t_4 = string::with_value(epilogue, rt::zeroed!(allocator<i8>)));
                    add_string_string(script.p(), t_3, t_4.p());
                }
                let _script = rt::guard(script.p());
                rt::object!(
                    tester = InterpreterTester::construct(TestWithIsolate::i_isolate(self), script.c_str(), c"*".p())
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        const_decl.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *const_decl[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONST_IN_LOOKUP_CONTEXT_CHAIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_const_in_lookup_context_chain_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONST_IN_LOOKUP_CONTEXT_CHAIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterConstInLookupContextChain".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4554)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4554), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4554), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterConstInLookupContextChainTest>(TestFactoryImpl::<InterpreterTestInterpreterConstInLookupContextChainTest>::new_interpreter_test_interpreter_const_in_lookup_context_chain_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterConstInLookupContextChainTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_CONST_IN_LOOKUP_CONTEXT_CHAIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConstInLookupContextChainTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterConstInLookupContextChainTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterConstInLookupContextChainTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterConstInLookupContextChainTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterConstInLookupContextChainTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterConstInLookupContextChainTest),
    pub setup:
        unsafe fn(*mut InterpreterTestInterpreterConstInLookupContextChainTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_CONST_IN_LOOKUP_CONTEXT_CHAIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterConstInLookupContextChainTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterConstInLookupContextChainTestVtable {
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
pub struct InterpreterTestInterpreterIllegalConstDeclarationTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterIllegalConstDeclarationTest, base: InterpreterTest);

impl InterpreterTestInterpreterIllegalConstDeclarationTest {
    pub unsafe fn test_body(&self) {
        let mut const_decl: [pair<Ptr<i8>, Ptr<i8>>; 6] = [
            pair::<Ptr<i8>, Ptr<i8>>::with_t1(
                c"const x = x = 10 + 3; return x;".p(),
                c"Uncaught ReferenceError: Cannot access 'x' before initialization".p(),
            ),
            pair::<Ptr<i8>, Ptr<i8>>::with_t1(
                c"const x = 10; x = 20; return x;".p(),
                c"Uncaught TypeError: Assignment to constant variable.".p(),
            ),
            pair::<Ptr<i8>, Ptr<i8>>::with_t1(
                c"const x = 10; { x = 20; } return x;".p(),
                c"Uncaught TypeError: Assignment to constant variable.".p(),
            ),
            pair::<Ptr<i8>, Ptr<i8>>::with_t1(
                c"const x = 10; eval('x = 20;'); return x;".p(),
                c"Uncaught TypeError: Assignment to constant variable.".p(),
            ),
            pair::<Ptr<i8>, Ptr<i8>>::with_t1(
                c"let x = x + 10; return x;".p(),
                c"Uncaught ReferenceError: Cannot access 'x' before initialization".p(),
            ),
            pair::<Ptr<i8>, Ptr<i8>>::with_t1(
                c"'use strict'; (function f1() { f1 = 123; })() ".p(),
                c"Uncaught TypeError: Assignment to constant variable.".p(),
            ),
        ];
        // Tests for sloppy mode.
        let mut i: usize = 0;
        while i < arraysize!(const_decl) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        const_decl.p().cast::<pair<Ptr<i8>, Ptr<i8>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                let message = tester.check_throws_return_message().get();
                let expected_string =
                    TestWithIsolate::new_string(self, const_decl.p().cast::<pair<Ptr<i8>, Ptr<i8>>>().add(i).second);
                check!(
                    Ptr::to(&mut message.equals(self.context(), Local::from_local(expected_string))).from_just_move(),
                    c"message->Equals(context(), expected_string).FromJust()"
                );
            }
            i += 1;
        }
        // Tests for strict mode.
        let mut i: usize = 0;
        while i < arraysize!(const_decl) {
            {
                rt::object!(string, mut strict_body = add_str(c"'use strict'; ".p(), Ptr::to(&mut rt::scoped(string::with_value(const_decl.p().cast::<pair<Ptr<i8>, Ptr<i8>>>().add(i).first, rt::zeroed!(allocator<i8>))).0)));
                rt::object!(string, source = InterpreterTester::source_for_body(strict_body.c_str()));
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                let message = tester.check_throws_return_message().get();
                let expected_string =
                    TestWithIsolate::new_string(self, const_decl.p().cast::<pair<Ptr<i8>, Ptr<i8>>>().add(i).second);
                check!(
                    Ptr::to(&mut message.equals(self.context(), Local::from_local(expected_string))).from_just_move(),
                    c"message->Equals(context(), expected_string).FromJust()"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_ILLEGAL_CONST_DECLARATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_illegal_const_declaration_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_ILLEGAL_CONST_DECLARATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterIllegalConstDeclaration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4597)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4597), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4597), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterIllegalConstDeclarationTest>(TestFactoryImpl::<InterpreterTestInterpreterIllegalConstDeclarationTest>::new_interpreter_test_interpreter_illegal_const_declaration_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterIllegalConstDeclarationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_ILLEGAL_CONST_DECLARATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterIllegalConstDeclarationTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterIllegalConstDeclarationTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterIllegalConstDeclarationTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterIllegalConstDeclarationTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterIllegalConstDeclarationTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterIllegalConstDeclarationTest),
    pub setup:
        unsafe fn(*mut InterpreterTestInterpreterIllegalConstDeclarationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_ILLEGAL_CONST_DECLARATION_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterIllegalConstDeclarationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterIllegalConstDeclarationTestVtable {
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
pub struct InterpreterTestInterpreterGeneratorsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterGeneratorsTest, base: InterpreterTest);

impl InterpreterTestInterpreterGeneratorsTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let mut tests: [pair<Ptr<i8>, Handle<Object>>; 3] = [
            pair::with_u1_i8_handle::<_, 43, _>(
                Ptr::new(rt::literal(b"function* f() { }; return f().next().value\0")),
                factory.undefined_value(),
            ),
            pair::with_u1_i8_handle::<_, 52, _>(
                Ptr::new(rt::literal(b"function* f() { yield 42 }; return f().next().value\0")),
                factory.new_number_from_int(42),
            ),
            pair::with_u1_i8_handle::<_, 70, _>(
                Ptr::new(rt::literal(b"function* f() { for (let x of [42]) yield x}; return f().next().value\0")),
                factory.new_number_from_int(42),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(tests) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        tests.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(self),
                        source.c_str(),
                        FUNCTION_NAME.p().cast()
                    )
                );
                rt::local!(InterpreterCallableUndefinedReceiver, mut callable = tester.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
                let return_value =
                    DirectHandle::<Object, Handle<Object>>::from_handle(callable.call().to_handle_checked_2());
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        tests.p().cast::<pair<Ptr<i8>, Handle<Object>>>().add(i).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *tests[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_GENERATORS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_generators_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_GENERATORS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterGenerators".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4634)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4634), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4634), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterGeneratorsTest>(TestFactoryImpl::<InterpreterTestInterpreterGeneratorsTest>::new_interpreter_test_interpreter_generators_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterGeneratorsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_GENERATORS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterGeneratorsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterGeneratorsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterGeneratorsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterGeneratorsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterGeneratorsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterGeneratorsTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterGeneratorsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_GENERATORS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterGeneratorsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterGeneratorsTestVtable {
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
pub struct InterpreterTestInterpreterWithNativeStackTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterWithNativeStackTest, base: InterpreterTest);

impl InterpreterTestInterpreterWithNativeStackTest {
    pub unsafe fn test_body(&self) {
        // "Always sparkplug" messes with this test.
        if V8_FLAGS.always_sparkplug.to_value() {
            return;
        }
        rt::object!(code_event_logger = FakeCodeEventLogger::construct(TestWithIsolate::i_isolate(self)));
        V8_FLAGS.interpreted_frames_native_stack.set(true);
        check!(
            TestWithIsolate::i_isolate(self).logger().add_listener(code_event_logger.base.base.p()),
            c"i_isolate()->logger()->AddListener(&code_event_logger)"
        );
        let source_text = c"function testInterpreterWithNativeStack(a,b) { return a + b };".p();
        let o =
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_function(Utils::open_direct_handle_script(
                Ptr::to(&mut Script::compile(
                    self.context(),
                    Ptr::to(&mut v8_primitive::String::new_from_utf8(
                        InternalTestWithIsolate::isolate(self).cast(),
                        source_text,
                        NewStringType::Normal,
                        -1,
                    ))
                    .to_local_checked(),
                    Ptr::null(),
                ))
                .to_local_checked()
                .deref(),
            ));
        let f = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(o);
        check!(f.shared().has_bytecode_array(), c"f->shared()->HasBytecodeArray()");
        let code = f.shared().get_code(TestWithIsolate::i_isolate(self));
        let interpreter_entry_trampoline = <DirectHandle<Code>>::from_handle(
            TestWithIsolate::i_isolate(self).builtins().code_handle(builtin::InterpreterEntryTrampoline),
        );
        check!(is_code_heap_object(code.base), c"IsCode(code)");
        check!(code.is_interpreter_trampoline_builtin(), c"code->is_interpreter_trampoline_builtin()");
        check_ne!(
            code.base.address(),
            HeapObject::address(&interpreter_entry_trampoline),
            c"code.address() != interpreter_entry_trampoline->address()"
        );
        check!(
            TestWithIsolate::i_isolate(self).logger().remove_listener(code_event_logger.base.base.p()),
            c"i_isolate()->logger()->RemoveListener(&code_event_logger)"
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_WITH_NATIVE_STACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_with_native_stack_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_WITH_NATIVE_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterWithNativeStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4657)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4657), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4657), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterWithNativeStackTest>(TestFactoryImpl::<InterpreterTestInterpreterWithNativeStackTest>::new_interpreter_test_interpreter_with_native_stack_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterWithNativeStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_WITH_NATIVE_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterWithNativeStackTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterWithNativeStackTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterWithNativeStackTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterWithNativeStackTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterWithNativeStackTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterWithNativeStackTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterWithNativeStackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_WITH_NATIVE_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterWithNativeStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterWithNativeStackTestVtable {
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
pub struct InterpreterTestInterpreterGetBytecodeHandlerTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterGetBytecodeHandlerTest, base: InterpreterTest);

impl InterpreterTestInterpreterGetBytecodeHandlerTest {
    pub unsafe fn test_body(&self) {
        let interpreter = TestWithIsolate::i_isolate(self).interpreter();
        // Test that single-width bytecode handlers deserializer correctly.
        let wide_handler = interpreter.get_bytecode_handler(Bytecode::Wide, operand_scale::SINGLE);
        check_eq!(
            wide_handler.builtin_id(),
            builtin::WideHandler,
            c"wide_handler->builtin_id() == Builtin::kWideHandler"
        );
        let add_handler = interpreter.get_bytecode_handler(Bytecode::Add, operand_scale::SINGLE);
        check_eq!(add_handler.builtin_id(), builtin::AddHandler, c"add_handler->builtin_id() == Builtin::kAddHandler");
        // Test that double-width bytecode handlers deserializer correctly, including
        // an illegal bytecode handler since there is no Wide.Wide handler.
        let wide_wide_handler = interpreter.get_bytecode_handler(Bytecode::Wide, operand_scale::DOUBLE);
        check_eq!(
            wide_wide_handler.builtin_id(),
            builtin::IllegalHandler,
            c"wide_wide_handler->builtin_id() == Builtin::kIllegalHandler"
        );
        let add_wide_handler = interpreter.get_bytecode_handler(Bytecode::Add, operand_scale::DOUBLE);
        check_eq!(
            add_wide_handler.builtin_id(),
            builtin::AddWideHandler,
            c"add_wide_handler->builtin_id() == Builtin::kAddWideHandler"
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_GET_BYTECODE_HANDLER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_get_bytecode_handler_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_GET_BYTECODE_HANDLER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterGetBytecodeHandler".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4691)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4691), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4691), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterGetBytecodeHandlerTest>(TestFactoryImpl::<InterpreterTestInterpreterGetBytecodeHandlerTest>::new_interpreter_test_interpreter_get_bytecode_handler_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterGetBytecodeHandlerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_GET_BYTECODE_HANDLER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterGetBytecodeHandlerTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterGetBytecodeHandlerTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterGetBytecodeHandlerTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterGetBytecodeHandlerTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterGetBytecodeHandlerTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterGetBytecodeHandlerTest),
    pub setup: unsafe fn(*mut InterpreterTestInterpreterGetBytecodeHandlerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_GET_BYTECODE_HANDLER_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterGetBytecodeHandlerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterGetBytecodeHandlerTestVtable {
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
pub struct InterpreterTestInterpreterCollectSourcePositionsTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterCollectSourcePositionsTest, base: InterpreterTest);

impl InterpreterTestInterpreterCollectSourcePositionsTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.enable_lazy_source_positions.set(true);
        V8_FLAGS.stress_lazy_source_positions.set(false);
        let source = c"(function () {\n  return 1;\n})".p();
        let function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
            Local::<Function>::cast(compile_run(source)).deref(),
        ));
        let sfi = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), TestWithIsolate::i_isolate(self));
        let bytecode_array = <DirectHandle<BytecodeArray>>::with_object(
            sfi.get_bytecode_array_isolate(TestWithIsolate::i_isolate(self)),
            TestWithIsolate::i_isolate(self),
        );
        check!(!bytecode_array.has_source_position_table(), c"!bytecode_array->HasSourcePositionTable()");
        Compiler::collect_source_positions(TestWithIsolate::i_isolate(self), sfi);
        let source_position_table = bytecode_array.source_position_table();
        check!(bytecode_array.has_source_position_table(), c"bytecode_array->HasSourcePositionTable()");
        check_gt!(
            *Ptr::to(&mut source_position_table.length()).value_move(),
            0,
            c"source_position_table->length().value() > 0u"
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_collect_source_positions_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterCollectSourcePositions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4718)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4718), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4718), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterCollectSourcePositionsTest>(TestFactoryImpl::<InterpreterTestInterpreterCollectSourcePositionsTest>::new_interpreter_test_interpreter_collect_source_positions_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterCollectSourcePositionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCollectSourcePositionsTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsTest),
    pub setup:
        unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterCollectSourcePositionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterCollectSourcePositionsTestVtable {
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
pub struct InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest, base: InterpreterTest);

impl InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.enable_lazy_source_positions.set(true);
        V8_FLAGS.stress_lazy_source_positions.set(false);
        let source = c"(function () {\n  return 1;\n})".p();
        let function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
            Local::<Function>::cast(compile_run(source)).deref(),
        ));
        let sfi = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), TestWithIsolate::i_isolate(self));
        let bytecode_array = <DirectHandle<BytecodeArray>>::with_object(
            sfi.get_bytecode_array_isolate(TestWithIsolate::i_isolate(self)),
            TestWithIsolate::i_isolate(self),
        );
        check!(!bytecode_array.has_source_position_table(), c"!bytecode_array->HasSourcePositionTable()");
        // Make the stack limit the same as the current position so recompilation
        // overflows.
        let previous_limit = TestWithIsolate::i_isolate(self).stack_guard().real_climit();
        TestWithIsolate::i_isolate(self).stack_guard().set_stack_limit(get_current_stack_position());
        Compiler::collect_source_positions(TestWithIsolate::i_isolate(self), sfi);
        // Stack overflowed so source position table can be returned but is empty.
        let mut source_position_table = bytecode_array.source_position_table();
        check!(!bytecode_array.has_source_position_table(), c"!bytecode_array->HasSourcePositionTable()");
        check_eq!(
            *Ptr::to(&mut source_position_table.length()).value_move(),
            0,
            c"source_position_table->length().value() == 0u"
        );
        // Reset the stack limit and try again.
        TestWithIsolate::i_isolate(self).stack_guard().set_stack_limit(previous_limit);
        Compiler::collect_source_positions(TestWithIsolate::i_isolate(self), sfi);
        source_position_table = bytecode_array.source_position_table();
        check!(bytecode_array.has_source_position_table(), c"bytecode_array->HasSourcePositionTable()");
        check_gt!(
            *Ptr::to(&mut source_position_table.length()).value_move(),
            0,
            c"source_position_table->length().value() > 0u"
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_STACK_OVERFLOW_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_collect_source_positions_stack_overflow_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_STACK_OVERFLOW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterCollectSourcePositions_StackOverflow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4744)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4744), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4744), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterCollectSourcePositionsStackOverflowTest>(TestFactoryImpl::<InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest>::new_interpreter_test_interpreter_collect_source_positions_stack_overflow_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_STACK_OVERFLOW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCollectSourcePositionsStackOverflowTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest),
    pub setup: unsafe fn(
        *mut InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_STACK_OVERFLOW_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterCollectSourcePositionsStackOverflowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterCollectSourcePositionsStackOverflowTestVtable {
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
pub struct InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest, base: InterpreterTest);

impl InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.enable_lazy_source_positions.set(true);
        V8_FLAGS.stress_lazy_source_positions.set(false);
        let source = c"\n      (function () {\n        throw new Error();\n      });\n      ".p();
        let function =
            <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, JSReceiver, _, Handle_2<JSFunction>>(
                Utils::open_handle_function(Local::<Function>::cast(compile_run(source)).deref()),
            ));
        let sfi = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), TestWithIsolate::i_isolate(self));
        // This is the bytecode for the top-level iife.
        let bytecode_array = <DirectHandle<BytecodeArray>>::with_object(
            sfi.get_bytecode_array_isolate(TestWithIsolate::i_isolate(self)),
            TestWithIsolate::i_isolate(self),
        );
        check!(!bytecode_array.has_source_position_table(), c"!bytecode_array->HasSourcePositionTable()");
        {
            rt::object!(try_catch = TryCatch::construct(TestWithIsolate::i_isolate(self).cast()));
            let result = MaybeDirectHandle::from_maybe_handle(Execution::call(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_function(function),
                DirectHandle::from_handle_undefined(TestWithIsolate::i_isolate(self).factory().undefined_value()),
                Vector::new(),
            ));
            check!(result.is_null(), c"result.is_null()");
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        }
        // The exception was caught but source positions were not retrieved from it so
        // there should be no source position table.
        check!(!bytecode_array.has_source_position_table(), c"!bytecode_array->HasSourcePositionTable()");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_THROW_FROM1ST_FRAME_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_collect_source_positions_throw_from1st_frame_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_THROW_FROM1ST_FRAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterCollectSourcePositions_ThrowFrom1stFrame".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4781)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4781), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4781), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest>(TestFactoryImpl::<InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest>::new_interpreter_test_interpreter_collect_source_positions_throw_from1st_frame_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_THROW_FROM1ST_FRAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest),
    pub setup: unsafe fn(
        *mut InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_THROW_FROM1ST_FRAME_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTestVtable {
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
pub struct InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest, base: InterpreterTest);

impl InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.enable_lazy_source_positions.set(true);
        V8_FLAGS.stress_lazy_source_positions.set(false);
        let source = c"\n      (function () {\n        (function () {\n          throw new Error();\n        })();\n      });\n      ".p();
        let function =
            <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, JSReceiver, _, Handle_2<JSFunction>>(
                Utils::open_handle_function(Local::<Function>::cast(compile_run(source)).deref()),
            ));
        let sfi = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), TestWithIsolate::i_isolate(self));
        // This is the bytecode for the top-level iife.
        let bytecode_array = <DirectHandle<BytecodeArray>>::with_object(
            sfi.get_bytecode_array_isolate(TestWithIsolate::i_isolate(self)),
            TestWithIsolate::i_isolate(self),
        );
        check!(!bytecode_array.has_source_position_table(), c"!bytecode_array->HasSourcePositionTable()");
        {
            rt::object!(try_catch = TryCatch::construct(TestWithIsolate::i_isolate(self).cast()));
            let result = MaybeDirectHandle::from_maybe_handle(Execution::call(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_function(function),
                DirectHandle::from_handle_undefined(TestWithIsolate::i_isolate(self).factory().undefined_value()),
                Vector::new(),
            ));
            check!(result.is_null(), c"result.is_null()");
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        }
        // The exception was caught but source positions were not retrieved from it so
        // there should be no source position table.
        check!(!bytecode_array.has_source_position_table(), c"!bytecode_array->HasSourcePositionTable()");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_THROW_FROM2ND_FRAME_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_collect_source_positions_throw_from2nd_frame_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_THROW_FROM2ND_FRAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterCollectSourcePositions_ThrowFrom2ndFrame".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4814)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4814), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4814), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest>(TestFactoryImpl::<InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest>::new_interpreter_test_interpreter_collect_source_positions_throw_from2nd_frame_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_THROW_FROM2ND_FRAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest),
    pub setup: unsafe fn(
        *mut InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_THROW_FROM2ND_FRAME_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTestVtable {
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

pub unsafe fn check_string_equal(expected_ptr: Ptr<i8>, actual_ptr: Ptr<i8>) {
    check_not_null!(expected_ptr, c"(expected_ptr) != nullptr");
    check_not_null!(actual_ptr, c"(actual_ptr) != nullptr");
    rt::scoped!(string, expected = string::with_value(expected_ptr, rt::zeroed!(allocator<i8>)));
    rt::scoped!(string, actual = string::with_value(actual_ptr, rt::zeroed!(allocator<i8>)));
    let _cmp = cmp_eq_impl_string_2(expected.p(), actual.p());
    rt::check!(_cmp, v8_fatal, c"expected == actual");
}

pub unsafe fn check_string_equal_object(expected_ptr: Ptr<i8>, actual_handle: DirectHandle<Object, Handle<Object>>) {
    rt::object!(
        utf8 = Utf8Value::construct(
            Isolate::get_current(),
            Local::from_local(Utils::to_local_string(cast::<String, Object, _, _>(actual_handle)))
        )
    );
    check_string_equal(expected_ptr, (*utf8).deref_mut());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest, base: InterpreterTest);

impl InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.enable_lazy_source_positions.set(true);
        V8_FLAGS.stress_lazy_source_positions.set(false);
        let source = c"\n      (function () {\n        try {\n          throw new Error();\n        } catch (e) {\n          return e.stack;\n        }\n      });\n      ".p();
        let function =
            <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, JSReceiver, _, Handle_2<JSFunction>>(
                Utils::open_handle_function(Local::<Function>::cast(compile_run(source)).deref()),
            ));
        let sfi = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), TestWithIsolate::i_isolate(self));
        let bytecode_array = <DirectHandle<BytecodeArray>>::with_object(
            sfi.get_bytecode_array_isolate(TestWithIsolate::i_isolate(self)),
            TestWithIsolate::i_isolate(self),
        );
        check!(!bytecode_array.has_source_position_table(), c"!bytecode_array->HasSourcePositionTable()");
        let result = DirectHandle::<Object, Handle<Object>>::from_handle(
            Execution::call(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_function(function),
                DirectHandle::from_handle_undefined(TestWithIsolate::i_isolate(self).factory().undefined_value()),
                Vector::new(),
            )
            .to_handle_checked_2(),
        );
        check_string_equal_object(c"Error\n    at <anonymous>:4:17".p(), result);
        check!(bytecode_array.has_source_position_table(), c"bytecode_array->HasSourcePositionTable()");
        let source_position_table = bytecode_array.source_position_table();
        check_gt!(
            *Ptr::to(&mut source_position_table.length()).value_move(),
            0,
            c"source_position_table->length().value() > 0u"
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_GENERATE_STACK_TRACE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_collect_source_positions_generate_stack_trace_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_GENERATE_STACK_TRACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterCollectSourcePositions_GenerateStackTrace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4868)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4868), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4868), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest>(TestFactoryImpl::<InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest>::new_interpreter_test_interpreter_collect_source_positions_generate_stack_trace_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_GENERATE_STACK_TRACE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest),
    pub setup: unsafe fn(
        *mut InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_GENERATE_STACK_TRACE_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTestVtable {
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
pub struct InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest, base: InterpreterTest);

impl InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest {
    pub unsafe fn test_body(&self) {
        let interpreter = TestWithIsolate::i_isolate(self).interpreter();
        let lda_lookup_slot = interpreter.get_bytecode_handler(Bytecode::LdaLookupSlot, operand_scale::SINGLE);
        check_string_equal(c"LdaLookupSlotHandler".p(), Builtins::name(lda_lookup_slot.builtin_id()));
        let wide_lda_lookup_slot = interpreter.get_bytecode_handler(Bytecode::LdaLookupSlot, operand_scale::DOUBLE);
        check_string_equal(c"LdaLookupSlotWideHandler".p(), Builtins::name(wide_lda_lookup_slot.builtin_id()));
        let extra_wide_lda_lookup_slot =
            interpreter.get_bytecode_handler(Bytecode::LdaLookupSlot, operand_scale::QUADRUPLE);
        check_string_equal(
            c"LdaLookupSlotExtraWideHandler".p(),
            Builtins::name(extra_wide_lda_lookup_slot.builtin_id()),
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOOKUP_NAME_OF_BYTECODE_HANDLER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_lookup_name_of_bytecode_handler_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOOKUP_NAME_OF_BYTECODE_HANDLER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterpreterLookupNameOfBytecodeHandler".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4905)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4905), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4905), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestInterpreterLookupNameOfBytecodeHandlerTest>(TestFactoryImpl::<InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest>::new_interpreter_test_interpreter_lookup_name_of_bytecode_handler_test())).0).release().cast())
    };
}

impl InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_INTERPRETER_LOOKUP_NAME_OF_BYTECODE_HANDLER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLookupNameOfBytecodeHandlerTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest),
    pub delete: unsafe fn(*mut InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest),
    pub set_up: unsafe fn(*mut InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest),
    pub tear_down: unsafe fn(*mut InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest),
    pub test_body: unsafe fn(*mut InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest),
    pub setup:
        unsafe fn(*mut InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_INTERPRETER_LOOKUP_NAME_OF_BYTECODE_HANDLER_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestInterpreterLookupNameOfBytecodeHandlerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestInterpreterLookupNameOfBytecodeHandlerTestVtable {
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
pub struct InterpreterTestUnoptimizedFrameSlotAlignmentTest {
    pub base: InterpreterTest,
}

rt::derives!(InterpreterTestUnoptimizedFrameSlotAlignmentTest, base: InterpreterTest);

impl InterpreterTestUnoptimizedFrameSlotAlignmentTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.jitless.to_value() {
            return;
        }
        rt::object!(save_flags = SaveFlags::construct());
        V8_FLAGS.always_sparkplug.set(false);
        V8_FLAGS.sparkplug.set(true);
        *CALLBACK_COUNT.p().m() = 0;
        let v8_isolate = TestWithIsolate::i_isolate(self).cast::<Isolate>();
        let check_frame_tmpl = FunctionTemplate::make(
            v8_isolate,
            Some(move |info: *const FunctionCallbackInfo<Value>| {
                let info = Ptr::new(info);
                let isolate = info.get_isolate().cast::<isolate::Isolate>();
                rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
                check!(!it.done(), c"!it.done()");
                let frame = it.frame();
                check_eq!(frame.type_(), *EXPECTED_FRAME_TYPE.p(), c"frame->type() == expected_frame_type");
                // Between the caller's register file and frame->sp() (which is the
                // API_CALLBACK_EXIT frame's caller_sp()) are:
                // - 2 outgoing JS argument slots (receiver + 1 argument)
                // - 4 FunctionCallbackInfo implicit argument slots pushed by
                //   CallApiCallback before enter_exit_frame.
                let outgoing_call_slots: i32 =
                    2 + ApiCallbackExitFrameConstants::FUNCTION_CALLBACK_INFO_API_ARGS_LENGTH;
                let slots_below_fp = (frame.fp().wrapping_sub(frame.sp()) / SYSTEM_POINTER_SIZE as usize) as i32;
                let fixed_and_register_slots_below_fp = slots_below_fp.wrapping_sub(outgoing_call_slots);
                let align_register_slots = false;
                let expected_register_slots: i32 = if align_register_slots {
                    round_up_value_i32(*EXPECTED_REGISTER_COUNT.p(), 2)
                } else {
                    *EXPECTED_REGISTER_COUNT.p()
                };
                check_eq!(fixed_and_register_slots_below_fp, UnoptimizedFrameConstants::FIXED_SLOT_COUNT_FROM_FP.wrapping_add(expected_register_slots), c"fixed_and_register_slots_below_fp == InterpreterFrameConstants::kFixedSlotCountFromFp + expected_register_slots");
                if align_register_slots {
                    check_eq!(
                        UnoptimizedFrameConstants::FIXED_SLOT_COUNT.wrapping_add(expected_register_slots) % 2,
                        0,
                        c"(InterpreterFrameConstants::kFixedSlotCount + expected_register_slots) % 2 == 0"
                    );
                    check_eq!(fixed_and_register_slots_below_fp % 2, 0, c"fixed_and_register_slots_below_fp % 2 == 0");
                    if *EXPECTED_REGISTER_COUNT.p() % 2 == 1 {
                        // Verify the register-file padding slot is initialized to
                        // undefined.
                        let padding_addr = frame
                            .fp()
                            .wrapping_sub(fixed_and_register_slots_below_fp.wrapping_mul(SYSTEM_POINTER_SIZE) as usize);
                        check_eq!(
                            *memory::<usize>(padding_addr),
                            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base.ptr(),
                            c"base::Memory<Address>(padding_addr) == ReadOnlyRoots(isolate).undefined_value().ptr()"
                        );
                    }
                }
                Ptr::to(&mut info.get_return_value()).set_local(info.index(0));
                *CALLBACK_COUNT.p().m() = (*CALLBACK_COUNT.p()).wrapping_add(1);
            }),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        Ptr::to(
            &mut self.context().global().set(
                self.context(),
                Local::from_local(
                    Ptr::to(&mut v8_primitive::String::new_from_utf8(
                        v8_isolate,
                        c"check_frame".p(),
                        NewStringType::Normal,
                        -1,
                    ))
                    .to_local_checked(),
                ),
                Local::from_local_function(
                    Ptr::to(&mut check_frame_tmpl.get_function(self.context())).to_local_checked(),
                ),
            ),
        )
        .from_just_move();
        // Include functions with:
        // - small register counts (< 16, unrolled prologue_fill_frame path), even & odd
        // - incoming new.target register, even & odd
        // - large register counts (>= 16, looped prologue_fill_frame path), even & odd
        let mut sources: [Ptr<i8>; 7] = [c"(function(a) { return check_frame(a); })".p(), c"(function(a) { let x = a + 1; return check_frame(x); })".p(), c"(function(a) { let x = a + 1, y = x + 2; return check_frame(x + y); })".p(), c"(function(a) { let x = new.target ? 1 : a; return check_frame(x); })".p(), c"(function(a) { let x = new.target ? 1 : a, y = x + 1;  return check_frame(y); })".p(), c"(function(a) {  let r0 = a, r1 = a + 1, r2 = a + 2, r3 = a + 3,      r4 = a + 4, r5 = a + 5, r6 = a + 6, r7 = a + 7,      r8 = a + 8, r9 = a + 9, r10 = a + 10, r11 = a + 11,      r12 = a + 12, r13 = a + 13, r14 = a + 14, r15 = a + 15;  return check_frame(r0 + r15);})".p(), c"(function(a) {  let r0 = a, r1 = a + 1, r2 = a + 2, r3 = a + 3,      r4 = a + 4, r5 = a + 5, r6 = a + 6, r7 = a + 7,      r8 = a + 8, r9 = a + 9, r10 = a + 10, r11 = a + 11,      r12 = a + 12, r13 = a + 13, r14 = a + 14, r15 = a + 15,      r16 = a + 16;  return check_frame(r0 + r16);})".p()];
        for src in rt::values_in(sources.p()) {
            let func = cast::<JSFunction, JSReceiver, _, Handle_2<JSFunction>>(Utils::open_handle_function(
                Local::<Function>::cast(compile_run(src)).deref(),
            ));
            *EXPECTED_REGISTER_COUNT.p().m() =
                func.shared().get_bytecode_array_isolate(TestWithIsolate::i_isolate(self)).register_count();
            let mut args: [DirectHandle<Object, Handle<Object>>; 1] =
                [DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                    Smi::from_int(41),
                    TestWithIsolate::i_isolate(self),
                ))];
            // 1. Call in Ignition (func starts with InterpreterEntryTrampoline).
            *EXPECTED_FRAME_TYPE.p().m() = StackFrame::INTERPRETED;
            Execution::call(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle_js_function(func),
                DirectHandle::from_handle_undefined(TestWithIsolate::i_isolate(self).factory().undefined_value()),
                vector_of_with_size::<DirectHandle<Object, Handle<Object>>>(args.p().cast(), 1).to_vector(),
            )
            .to_handle_checked_2();
            // 2. Compile to Sparkplug and call again (func now has BASELINE code).
            let mut is_compiled_scope = func.shared().is_compiled_scope_isolate(TestWithIsolate::i_isolate(self));
            JSFunction::ensure_feedback_vector(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle(func),
                is_compiled_scope.p(),
            );
            check!(
                Compiler::compile_baseline(
                    TestWithIsolate::i_isolate(self),
                    DirectHandle::from_handle(func),
                    ClearExceptionFlag::CLEAR_EXCEPTION,
                    is_compiled_scope.p()
                ),
                c"Compiler::CompileBaseline( i_isolate(), func, Compiler::CLEAR_EXCEPTION, &is_compiled_scope)"
            );
            *EXPECTED_FRAME_TYPE.p().m() = StackFrame::BASELINE;
            Execution::call(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle_js_function(func),
                DirectHandle::from_handle_undefined(TestWithIsolate::i_isolate(self).factory().undefined_value()),
                vector_of_with_size::<DirectHandle<Object, Handle<Object>>>(args.p().cast(), 1).to_vector(),
            )
            .to_handle_checked_2();
        }
        check_eq!(
            *CALLBACK_COUNT.p(),
            (rt::len(sources.p()) * 2) as i32,
            c"callback_count == static_cast<int>((sizeof(ArraySizeHelper(sources))) * 2)"
        );
    }
}

pub static INTERPRETER_TEST_UNOPTIMIZED_FRAME_SLOT_ALIGNMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_unoptimized_frame_slot_alignment_test_test_info() {
    *INTERPRETER_TEST_UNOPTIMIZED_FRAME_SLOT_ALIGNMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnoptimizedFrameSlotAlignment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 4922)).0), get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4922), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".p(), 4922), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterTestUnoptimizedFrameSlotAlignmentTest>(TestFactoryImpl::<InterpreterTestUnoptimizedFrameSlotAlignmentTest>::new_interpreter_test_unoptimized_frame_slot_alignment_test())).0).release().cast())
    };
}

pub static EXPECTED_FRAME_TYPE: rt::Global<StackFrameType> = rt::Global::new(StackFrame::INTERPRETED);

pub static EXPECTED_REGISTER_COUNT: rt::Global<i32> = rt::Global::new(0);

pub static CALLBACK_COUNT: rt::Global<i32> = rt::Global::new(0);

impl InterpreterTestUnoptimizedFrameSlotAlignmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_TEST_UNOPTIMIZED_FRAME_SLOT_ALIGNMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestUnoptimizedFrameSlotAlignmentTestVtable {
    pub destroy: unsafe fn(*mut InterpreterTestUnoptimizedFrameSlotAlignmentTest),
    pub delete: unsafe fn(*mut InterpreterTestUnoptimizedFrameSlotAlignmentTest),
    pub set_up: unsafe fn(*mut InterpreterTestUnoptimizedFrameSlotAlignmentTest),
    pub tear_down: unsafe fn(*mut InterpreterTestUnoptimizedFrameSlotAlignmentTest),
    pub test_body: unsafe fn(*mut InterpreterTestUnoptimizedFrameSlotAlignmentTest),
    pub setup: unsafe fn(*mut InterpreterTestUnoptimizedFrameSlotAlignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_TEST_UNOPTIMIZED_FRAME_SLOT_ALIGNMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterTestUnoptimizedFrameSlotAlignmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterTestUnoptimizedFrameSlotAlignmentTestVtable {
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
