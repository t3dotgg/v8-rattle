// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/interpreter-unittest.cc

use crate::builtin_definitions::builtin;
use crate::imports::strcmp;
use crate::include::{v8_isolate, v8_object, v8_primitive};
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::{NewStringType, Utf8Value};
use crate::include::v8_script::Script;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, Signature};
use crate::include::v8_value::Value;
use crate::lib::compare::{CmpUnspecifiedParam, ge, gt_strong_ordering_2, le_2, lt_strong_ordering_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrArray_2, UniquePtrInterpreterTestInterpreterArrayLiteralsTest,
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
use crate::lib::string::{add, add_copy, add_copy_copy_str, add_str, add_str_copy, add_str_string, cmp, eq, string};
use crate::lib::string_view::string_view;
use crate::lib::tuple::{get_mut_0, get_mut_1, get_mut_2_2, make_tuple_i8_smi, tuple};
use crate::lib::utility::{make_pair, make_pair_3, make_pair_i8, make_pair_i8_i8, pair};
use crate::src::api::api::Utils;
use crate::src::ast::ast_value_factory::{AstBigInt, AstRawString, AstValueFactory};
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_3, check_eq_4, check_lt, check_not_null, cmp_eq_impl_i32_lhs,
    cmp_ne_impl_usize, unreachable, v8_fatal,
};
use crate::src::base::macros::arraysize;
use crate::src::base::memory::memory;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{ConstVector, Vector, vector_of_with_size};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler};
use crate::src::codegen::source_position_table::RecordingMode;
use crate::src::common::globals::{
    AllocationType, BinaryOperationFeedbackType, CompareOperationFeedbackType, FEEDBACK_IS_EMBEDDED, LanguageMode,
    MAX_INT, MAX_INT8, MIN_INT, NewJSObjectType, SYSTEM_POINTER_SIZE,
};
use crate::src::copies::base::logging::{cmp_eq_impl_u16, cmp_gt_impl_lhs_u32};
use crate::src::copies::base::macros::round_up_x_i32;
use crate::src::copies::base::overflowing_math::{divide_f64, shl_with_wraparound_i32};
use crate::src::execution::execution::Execution;
use crate::src::execution::frame_constants::{ApiCallbackExitFrameConstants, UnoptimizedFrameConstants};
use crate::src::execution::frames::{JavaScriptFrame, JavaScriptStackFrameIterator, StackFrame, StackFrameType};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::interpreter::bytecode_array_builder::{BytecodeArrayBuilder, ToBooleanMode};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLoopHeader};
use crate::src::interpreter::bytecode_operands::operand_scale;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::interpreter::interpreter::Interpreter;
use crate::src::logging::code_events::Logger;
use crate::src::numbers::conversions::{ConversionFlag, double_to_int32, double_to_uint32, string_to_double};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::{FeedbackMetadata, FeedbackVector, FeedbackVectorSpec};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_bigint, is_code_heap_object};
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::name::{Name, Symbol};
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
use crate::test_::common::copies::src::base::logging::cmp_eq_impl_f64;
use crate::test_::shared::copies::src::base::logging::{cmp_eq_impl_smi_smi, cmp_eq_impl_string_2};
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_binary_operation_feedback_type, cmp_eq_impl_binary_operation_feedback_type_2, cmp_eq_impl_builtin,
    cmp_eq_impl_compare_operation_feedback_type, cmp_eq_impl_string_type, cmp_eq_impl_which_side_string,
};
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTest {
    pub base: WithContextMixin<TestWithIsolateAndZone>,
}

impl InterpreterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixin::<TestWithIsolateAndZone>::construct_test_with_isolate_and_zone(
            this as *mut WithContextMixin<TestWithIsolateAndZone>,
        );
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixin::<TestWithIsolateAndZone>::destroy_test_with_isolate_and_zone(
            this as *mut WithContextMixin<TestWithIsolateAndZone>,
        );
    }

    #[inline]
    pub unsafe fn run_bytecode(
        this: *mut Self,
        bytecode_array: Handle<BytecodeArray>,
        feedback_metadata: MaybeHandle<FeedbackMetadata>,
    ) -> DirectHandle<Object> {
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                bytecode_array,
                feedback_metadata,
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
        DirectHandle::from_handle(InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked())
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
    type_info: std::ptr::null(),
    slots: InterpreterTestVtable {
        destroy: InterpreterTest::destroy,
        delete: |p0| unsafe {
            InterpreterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn get_index(slot: FeedbackSlot) -> i32 { FeedbackVector::get_index(slot) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterReturnTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterReturnTest {
    pub unsafe fn test_body(this: *mut Self) {
        let undefined_value = Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)) as *mut FactoryBase<Factory>,
        ));
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                0,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        BytecodeArrayBuilder::return_(builder);
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let return_val = InterpreterTest::run_bytecode(
            this as *mut InterpreterTest,
            bytecode_array,
            MaybeHandle::<FeedbackMetadata>::new(),
        );
        check!(return_val.is_identical_to::<Object>(undefined_value), c"return_val.is_identical_to(undefined_value)");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterReturn".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 49)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 49), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 49), UniquePtrInterpreterTestInterpreterReturnTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterReturnTest>, UniquePtrInterpreterTestInterpreterReturnTest>(TestFactoryImpl::<InterpreterTestInterpreterReturnTest>::new_interpreter_test_interpreter_return_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterReturnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_RETURN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterReturnTestVtable {
        destroy: InterpreterTestInterpreterReturnTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterReturnTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterReturnTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadUndefinedTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLoadUndefinedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let undefined_value = Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)) as *mut FactoryBase<Factory>,
        ));
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                0,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_undefined(builder));
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let return_val = InterpreterTest::run_bytecode(
            this as *mut InterpreterTest,
            bytecode_array,
            MaybeHandle::<FeedbackMetadata>::new(),
        );
        check!(return_val.is_identical_to::<Object>(undefined_value), c"return_val.is_identical_to(undefined_value)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_UNDEFINED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_undefined_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_UNDEFINED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLoadUndefined".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 60)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 60), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 60), UniquePtrInterpreterTestInterpreterLoadUndefinedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLoadUndefinedTest>, UniquePtrInterpreterTestInterpreterLoadUndefinedTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadUndefinedTest>::new_interpreter_test_interpreter_load_undefined_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLoadUndefinedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_UNDEFINED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLoadUndefinedTestVtable {
        destroy: InterpreterTestInterpreterLoadUndefinedTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLoadUndefinedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLoadUndefinedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadNullTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLoadNullTest {
    pub unsafe fn test_body(this: *mut Self) {
        let null_value = Handle::<Object>::from_handle::<Null>(FactoryBase::<Factory>::null_value(Isolate::factory(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        )
            as *mut FactoryBase<Factory>));
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                0,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_null(builder));
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let return_val = InterpreterTest::run_bytecode(
            this as *mut InterpreterTest,
            bytecode_array,
            MaybeHandle::<FeedbackMetadata>::new(),
        );
        check!(return_val.is_identical_to::<Object>(null_value), c"return_val.is_identical_to(null_value)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_NULL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_null_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_NULL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLoadNull".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 71)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 71), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 71), UniquePtrInterpreterTestInterpreterLoadNullTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLoadNullTest>, UniquePtrInterpreterTestInterpreterLoadNullTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadNullTest>::new_interpreter_test_interpreter_load_null_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLoadNullTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_NULL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLoadNullTestVtable {
        destroy: InterpreterTestInterpreterLoadNullTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLoadNullTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLoadNullTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadTheHoleTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLoadTheHoleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let the_hole_value = Handle::<Object>::from_handle::<TheHole>(FactoryBase::<Factory>::the_hole_value(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)) as *mut FactoryBase<Factory>,
        ));
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                0,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_the_hole(builder));
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let return_val = InterpreterTest::run_bytecode(
            this as *mut InterpreterTest,
            bytecode_array,
            MaybeHandle::<FeedbackMetadata>::new(),
        );
        check!(return_val.is_identical_to::<Object>(the_hole_value), c"return_val.is_identical_to(the_hole_value)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_THE_HOLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_the_hole_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_THE_HOLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLoadTheHole".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 82)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 82), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 82), UniquePtrInterpreterTestInterpreterLoadTheHoleTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLoadTheHoleTest>, UniquePtrInterpreterTestInterpreterLoadTheHoleTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadTheHoleTest>::new_interpreter_test_interpreter_load_the_hole_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLoadTheHoleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_THE_HOLE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLoadTheHoleTestVtable {
        destroy: InterpreterTestInterpreterLoadTheHoleTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLoadTheHoleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLoadTheHoleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadTrueTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLoadTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let true_value = Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(Isolate::factory(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        )
            as *mut FactoryBase<Factory>));
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                0,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_true(builder));
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let return_val = InterpreterTest::run_bytecode(
            this as *mut InterpreterTest,
            bytecode_array,
            MaybeHandle::<FeedbackMetadata>::new(),
        );
        check!(return_val.is_identical_to::<Object>(true_value), c"return_val.is_identical_to(true_value)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_TRUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_true_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_TRUE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLoadTrue".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 93)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 93), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 93), UniquePtrInterpreterTestInterpreterLoadTrueTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLoadTrueTest>, UniquePtrInterpreterTestInterpreterLoadTrueTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadTrueTest>::new_interpreter_test_interpreter_load_true_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLoadTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_TRUE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLoadTrueTestVtable {
        destroy: InterpreterTestInterpreterLoadTrueTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLoadTrueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLoadTrueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadFalseTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLoadFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let false_value = Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)) as *mut FactoryBase<Factory>,
        ));
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                0,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_false(builder));
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let return_val = InterpreterTest::run_bytecode(
            this as *mut InterpreterTest,
            bytecode_array,
            MaybeHandle::<FeedbackMetadata>::new(),
        );
        check!(return_val.is_identical_to::<Object>(false_value), c"return_val.is_identical_to(false_value)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_FALSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_false_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_FALSE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLoadFalse".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 104)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 104), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 104), UniquePtrInterpreterTestInterpreterLoadFalseTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLoadFalseTest>, UniquePtrInterpreterTestInterpreterLoadFalseTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadFalseTest>::new_interpreter_test_interpreter_load_false_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLoadFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_FALSE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLoadFalseTestVtable {
        destroy: InterpreterTestInterpreterLoadFalseTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLoadFalseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLoadFalseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadLiteralTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLoadLiteralTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Small Smis.
        for i in -128..128i32 {
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    1,
                    0,
                    std::ptr::null_mut::<FeedbackVectorSpec>(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_literal(builder, Smi::from_int(i)));
            let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                builder,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            let return_val = InterpreterTest::run_bytecode(
                this as *mut InterpreterTest,
                bytecode_array,
                MaybeHandle::<FeedbackMetadata>::new(),
            );
            let _cmp = cmp_eq_impl_smi_smi(
                cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
                Smi::from_int(i),
            );
            rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(i)");
        }
        // Large Smis.
        {
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    1,
                    0,
                    std::ptr::null_mut::<FeedbackVectorSpec>(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_literal(builder, Smi::from_int(0x12345678)));
            let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                builder,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            let return_val = InterpreterTest::run_bytecode(
                this as *mut InterpreterTest,
                bytecode_array,
                MaybeHandle::<FeedbackMetadata>::new(),
            );
            let _cmp = cmp_eq_impl_smi_smi(
                cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
                Smi::from_int(0x12345678),
            );
            rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(0x12345678)");
        }
        // Heap numbers.
        {
            rt::object!(
                ast_factory = AstValueFactory::construct(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                    HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                )
            );
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    1,
                    0,
                    std::ptr::null_mut::<FeedbackVectorSpec>(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_literal_f64(builder, -2.1e19));
            AstValueFactory::internalize::<Isolate, Factory>(
                ast_factory,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                builder,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            let return_val = InterpreterTest::run_bytecode(
                this as *mut InterpreterTest,
                bytecode_array,
                MaybeHandle::<FeedbackMetadata>::new(),
            );
            let _cmp = cmp_eq_impl_f64(
                HeapNumber::value(
                    cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(return_val.deref_object()).arrow(),
                ),
                -2.1e19,
            );
            rt::check!(_cmp, v8_fatal, c"i::Cast<i::HeapNumber>(*return_val)->value() == -2.1e19");
        }
        // Strings.
        {
            rt::object!(
                ast_factory = AstValueFactory::construct(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                    HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                )
            );
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    1,
                    0,
                    std::ptr::null_mut::<FeedbackVectorSpec>(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            let raw_string = AstValueFactory::get_one_byte_string_str(ast_factory, c"String".as_ptr());
            BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_literal_ast_raw_string(builder, raw_string));
            AstValueFactory::internalize::<Isolate, Factory>(
                ast_factory,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                builder,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            let return_val = InterpreterTest::run_bytecode(
                this as *mut InterpreterTest,
                bytecode_array,
                MaybeHandle::<FeedbackMetadata>::new(),
            );
            check!(
                String::equals(
                    cast::<TaggedObject, Tagged<String>, String, Object>(return_val.deref_object()).arrow(),
                    <Tagged<String>>::from_tagged::<InternalizedString>(AstRawString::string(raw_string).deref())
                ),
                c"i::Cast<i::String>(*return_val)->Equals(*raw_string->string())"
            );
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_LITERAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_literal_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_LITERAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLoadLiteral".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 115)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 115), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 115), UniquePtrInterpreterTestInterpreterLoadLiteralTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLoadLiteralTest>, UniquePtrInterpreterTestInterpreterLoadLiteralTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadLiteralTest>::new_interpreter_test_interpreter_load_literal_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLoadLiteralTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_LITERAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLoadLiteralTestVtable {
        destroy: InterpreterTestInterpreterLoadLiteralTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLoadLiteralTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLoadLiteralTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadStoreRegistersTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLoadStoreRegistersTest {
    pub unsafe fn test_body(this: *mut Self) {
        let true_value = Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(Isolate::factory(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        )
            as *mut FactoryBase<Factory>));
        let mut i: i32 = 0;
        while i <= MAX_INT8 {
            {
                rt::object!(
                    builder = BytecodeArrayBuilder::construct_with_zone(
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        1,
                        i + 1,
                        std::ptr::null_mut::<FeedbackVectorSpec>(),
                        RecordingMode::RECORD_SOURCE_POSITIONS
                    )
                );
                let reg = Register::new(i);
                BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_accumulator_with_register(
                    BytecodeArrayBuilder::load_false(BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_true(builder),
                        reg,
                    )),
                    reg,
                ));
                let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                    builder,
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                );
                let return_val = InterpreterTest::run_bytecode(
                    this as *mut InterpreterTest,
                    bytecode_array,
                    MaybeHandle::<FeedbackMetadata>::new(),
                );
                check!(return_val.is_identical_to::<Object>(true_value), c"return_val.is_identical_to(true_value)");
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_STORE_REGISTERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_store_registers_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_STORE_REGISTERS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLoadStoreRegisters".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 171)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 171), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 171), UniquePtrInterpreterTestInterpreterLoadStoreRegistersTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLoadStoreRegistersTest>, UniquePtrInterpreterTestInterpreterLoadStoreRegistersTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadStoreRegistersTest>::new_interpreter_test_interpreter_load_store_registers_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLoadStoreRegistersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_STORE_REGISTERS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLoadStoreRegistersTestVtable {
        destroy: InterpreterTestInterpreterLoadStoreRegistersTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLoadStoreRegistersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLoadStoreRegistersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl InterpreterTestInterpreterShiftOpsSmiTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut lhs_inputs: [i32; 5] = [0, -17, -182, 1073741823, -1];
        let mut rhs_inputs: [i32; 11] = [5, 2, 1, -1, -2, 0, 31, 32, -32, 64, 37];
        let mut l: usize = 0;
        while l < arraysize!(lhs_inputs) {
            let mut r: usize = 0;
            while r < arraysize!(rhs_inputs) {
                let mut o: usize = 0;
                while o < rt::len(SHIFT_OPERATORS.p()) {
                    {
                        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
                        rt::object!(
                            builder = BytecodeArrayBuilder::construct_with_zone(
                                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                                1,
                                1,
                                std::ptr::null_mut::<FeedbackVectorSpec>(),
                                RecordingMode::RECORD_SOURCE_POSITIONS
                            )
                        );
                        let reg = Register::new(0);
                        let lhs = *(&raw mut lhs_inputs as *mut i32).add(l);
                        let rhs = *(&raw mut rhs_inputs as *mut i32).add(r);
                        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::binary_operation(
                            BytecodeArrayBuilder::load_literal(
                                BytecodeArrayBuilder::store_accumulator_in_register(
                                    BytecodeArrayBuilder::load_literal(builder, Smi::from_int(lhs)),
                                    reg,
                                ),
                                Smi::from_int(rhs),
                            ),
                            *(SHIFT_OPERATORS.p() as *const TokenValue).add(o),
                            reg,
                            FEEDBACK_IS_EMBEDDED,
                        ));
                        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                            builder,
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        );
                        rt::object!(
                            tester = InterpreterTester::construct_with_bytecode(
                                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                                bytecode_array,
                                MaybeHandle::<FeedbackMetadata>::new(),
                                FUNCTION_NAME.p() as *const i8
                            )
                        );
                        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(
                            &raw mut callable,
                            tester,
                        );
                        let return_value = DirectHandle::<Object>::from_handle(
                            InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                        );
                        let expected_value =
                            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                                factory as *mut FactoryBase<Factory>,
                                binary_op_c(*(SHIFT_OPERATORS.p() as *const TokenValue).add(o), lhs as f64, rhs as f64),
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

pub static INTERPRETER_TEST_INTERPRETER_SHIFT_OPS_SMI_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_shift_ops_smi_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_SHIFT_OPS_SMI_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterShiftOpsSmi".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 238)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 238), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 238), UniquePtrInterpreterTestInterpreterShiftOpsSmiTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterShiftOpsSmiTest>, UniquePtrInterpreterTestInterpreterShiftOpsSmiTest>(TestFactoryImpl::<InterpreterTestInterpreterShiftOpsSmiTest>::new_interpreter_test_interpreter_shift_ops_smi_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterShiftOpsSmiTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_SHIFT_OPS_SMI_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterShiftOpsSmiTestVtable {
        destroy: InterpreterTestInterpreterShiftOpsSmiTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterShiftOpsSmiTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterShiftOpsSmiTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBinaryOpsSmiTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterBinaryOpsSmiTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut lhs_inputs: [i32; 5] = [3266, 1024, 0, -17, -18000];
        let mut rhs_inputs: [i32; 8] = [3266, 5, 4, 3, 2, 1, -1, -2];
        let mut l: usize = 0;
        while l < arraysize!(lhs_inputs) {
            let mut r: usize = 0;
            while r < arraysize!(rhs_inputs) {
                let mut o: usize = 0;
                while o < rt::len(ARITHMETIC_OPERATORS.p()) {
                    {
                        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
                        rt::object!(
                            builder = BytecodeArrayBuilder::construct_with_zone(
                                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                                1,
                                1,
                                std::ptr::null_mut::<FeedbackVectorSpec>(),
                                RecordingMode::RECORD_SOURCE_POSITIONS
                            )
                        );
                        let reg = Register::new(0);
                        let lhs = *(&raw mut lhs_inputs as *mut i32).add(l);
                        let rhs = *(&raw mut rhs_inputs as *mut i32).add(r);
                        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::binary_operation(
                            BytecodeArrayBuilder::load_literal(
                                BytecodeArrayBuilder::store_accumulator_in_register(
                                    BytecodeArrayBuilder::load_literal(builder, Smi::from_int(lhs)),
                                    reg,
                                ),
                                Smi::from_int(rhs),
                            ),
                            *(ARITHMETIC_OPERATORS.p() as *const TokenValue).add(o),
                            reg,
                            FEEDBACK_IS_EMBEDDED,
                        ));
                        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                            builder,
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        );
                        rt::object!(
                            tester = InterpreterTester::construct_with_bytecode(
                                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                                bytecode_array,
                                MaybeHandle::<FeedbackMetadata>::new(),
                                FUNCTION_NAME.p() as *const i8
                            )
                        );
                        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(
                            &raw mut callable,
                            tester,
                        );
                        let return_value = DirectHandle::<Object>::from_handle(
                            InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                        );
                        let expected_value =
                            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                                factory as *mut FactoryBase<Factory>,
                                binary_op_c(
                                    *(ARITHMETIC_OPERATORS.p() as *const TokenValue).add(o),
                                    lhs as f64,
                                    rhs as f64,
                                ),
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

pub static INTERPRETER_TEST_INTERPRETER_BINARY_OPS_SMI_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_binary_ops_smi_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_BINARY_OPS_SMI_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterBinaryOpsSmi".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 269)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 269), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 269), UniquePtrInterpreterTestInterpreterBinaryOpsSmiTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterBinaryOpsSmiTest>, UniquePtrInterpreterTestInterpreterBinaryOpsSmiTest>(TestFactoryImpl::<InterpreterTestInterpreterBinaryOpsSmiTest>::new_interpreter_test_interpreter_binary_ops_smi_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterBinaryOpsSmiTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_BINARY_OPS_SMI_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterBinaryOpsSmiTestVtable {
        destroy: InterpreterTestInterpreterBinaryOpsSmiTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterBinaryOpsSmiTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterBinaryOpsSmiTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBinaryOpsHeapNumberTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterBinaryOpsHeapNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut lhs_inputs: [f64; 6] = [3266.101, 1024.12, 0.01, -17.99, -18000.833, 9.1e17];
        let mut rhs_inputs: [f64; 9] = [3266.101, 5.999, 4.778, 3.331, 2.643, 1.1, -1.8, -2.9, 8.3e-27];
        let mut l: usize = 0;
        while l < arraysize!(lhs_inputs) {
            let mut r: usize = 0;
            while r < arraysize!(rhs_inputs) {
                let mut o: usize = 0;
                while o < rt::len(ARITHMETIC_OPERATORS.p()) {
                    {
                        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
                        rt::object!(
                            builder = BytecodeArrayBuilder::construct_with_zone(
                                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                                1,
                                1,
                                std::ptr::null_mut::<FeedbackVectorSpec>(),
                                RecordingMode::RECORD_SOURCE_POSITIONS
                            )
                        );
                        let reg = Register::new(0);
                        let lhs = *(&raw mut lhs_inputs as *mut f64).add(l);
                        let rhs = *(&raw mut rhs_inputs as *mut f64).add(r);
                        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::binary_operation(
                            BytecodeArrayBuilder::load_literal_f64(
                                BytecodeArrayBuilder::store_accumulator_in_register(
                                    BytecodeArrayBuilder::load_literal_f64(builder, lhs),
                                    reg,
                                ),
                                rhs,
                            ),
                            *(ARITHMETIC_OPERATORS.p() as *const TokenValue).add(o),
                            reg,
                            FEEDBACK_IS_EMBEDDED,
                        ));
                        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                            builder,
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        );
                        rt::object!(
                            tester = InterpreterTester::construct_with_bytecode(
                                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                                bytecode_array,
                                MaybeHandle::<FeedbackMetadata>::new(),
                                FUNCTION_NAME.p() as *const i8
                            )
                        );
                        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(
                            &raw mut callable,
                            tester,
                        );
                        let return_value = DirectHandle::<Object>::from_handle(
                            InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                        );
                        let expected_value =
                            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                                factory as *mut FactoryBase<Factory>,
                                binary_op_c(*(ARITHMETIC_OPERATORS.p() as *const TokenValue).add(o), lhs, rhs),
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

pub static INTERPRETER_TEST_INTERPRETER_BINARY_OPS_HEAP_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_binary_ops_heap_number_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_BINARY_OPS_HEAP_NUMBER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterBinaryOpsHeapNumber".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 300)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 300), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 300), UniquePtrInterpreterTestInterpreterBinaryOpsHeapNumberTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterBinaryOpsHeapNumberTest>, UniquePtrInterpreterTestInterpreterBinaryOpsHeapNumberTest>(TestFactoryImpl::<InterpreterTestInterpreterBinaryOpsHeapNumberTest>::new_interpreter_test_interpreter_binary_ops_heap_number_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterBinaryOpsHeapNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_BINARY_OPS_HEAP_NUMBER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterBinaryOpsHeapNumberTestVtable {
        destroy: InterpreterTestInterpreterBinaryOpsHeapNumberTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterBinaryOpsHeapNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterBinaryOpsHeapNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBinaryOpsBigIntTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterBinaryOpsBigIntTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This test only checks that the recorded type feedback is BigInt.
        let mut inputs: [AstBigInt; 3] =
            [AstBigInt::new(c"1".as_ptr()), AstBigInt::new(c"-42".as_ptr()), AstBigInt::new(c"0xFFFF".as_ptr())];
        let mut l: usize = 0;
        while l < arraysize!(inputs) {
            let mut r: usize = 0;
            while r < arraysize!(inputs) {
                let mut o: usize = 0;
                while o < rt::len(ARITHMETIC_OPERATORS.p()) {
                    'next: {
                        // Skip over unsigned right shift.
                        if matches!(*(ARITHMETIC_OPERATORS.p() as *const TokenValue).add(o), TokenValue::Shr) {
                            break 'next;
                        }
                        rt::object!(
                            builder = BytecodeArrayBuilder::construct_with_zone(
                                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                                1,
                                1,
                                std::ptr::null_mut::<FeedbackVectorSpec>(),
                                RecordingMode::RECORD_SOURCE_POSITIONS
                            )
                        );
                        let reg = Register::new(0);
                        let lhs = *(&raw mut inputs as *mut AstBigInt).add(l);
                        let rhs = *(&raw mut inputs as *mut AstBigInt).add(r);
                        BytecodeArrayBuilder::load_literal_ast_bigint(
                            BytecodeArrayBuilder::store_accumulator_in_register(
                                BytecodeArrayBuilder::load_literal_ast_bigint(builder, lhs),
                                reg,
                            ),
                            rhs,
                        );
                        let bytecode_offset = BytecodeArrayBuilder::current_bytecode_size(builder);
                        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::binary_operation(
                            builder,
                            *(ARITHMETIC_OPERATORS.p() as *const TokenValue).add(o),
                            reg,
                            FEEDBACK_IS_EMBEDDED,
                        ));
                        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                            builder,
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        );
                        rt::object!(
                            tester = InterpreterTester::construct_with_bytecode(
                                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                                bytecode_array,
                                MaybeHandle::<FeedbackMetadata>::new(),
                                FUNCTION_NAME.p() as *const i8
                            )
                        );
                        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(
                            &raw mut callable,
                            tester,
                        );
                        let return_value = DirectHandle::<Object>::from_handle(
                            InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                        );
                        check!(is_bigint(return_value.deref_object()), c"IsBigInt(*return_value)");
                        let embedded_feedback = InterpreterTester::get_embedded_feedback_binary_operation_feedback(
                            tester,
                            *(ARITHMETIC_OPERATORS.p() as *const TokenValue).add(o),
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

pub static INTERPRETER_TEST_INTERPRETER_BINARY_OPS_BIGINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_binary_ops_bigint_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_BINARY_OPS_BIGINT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterBinaryOpsBigInt".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 332)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 332), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 332), UniquePtrInterpreterTestInterpreterBinaryOpsBigIntTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterBinaryOpsBigIntTest>, UniquePtrInterpreterTestInterpreterBinaryOpsBigIntTest>(TestFactoryImpl::<InterpreterTestInterpreterBinaryOpsBigIntTest>::new_interpreter_test_interpreter_binary_ops_bigint_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterBinaryOpsBigIntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_BINARY_OPS_BIGINT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterBinaryOpsBigIntTestVtable {
        destroy: InterpreterTestInterpreterBinaryOpsBigIntTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterBinaryOpsBigIntTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterBinaryOpsBigIntTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiteralForTest {
    pub type_: LiteralForTestType,
    pub string: *const AstRawString,
}

impl LiteralForTest {
    #[inline(always)]
    pub unsafe fn number(&self) -> *mut f64 { &raw const self.string as *mut f64 }

    #[inline(always)]
    pub unsafe fn smi(&self) -> *mut i32 { &raw const self.string as *mut i32 }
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
    pub unsafe fn new(string: *const AstRawString) -> Self { Self { type_: LiteralForTestType::String, string } }

    #[inline]
    pub unsafe fn from_f64(number: f64) -> Self {
        let mut this = Self { type_: LiteralForTestType::HeapNumber, string: std::ptr::null::<AstRawString>() };
        *this.number() = number;
        this
    }

    #[inline]
    pub unsafe fn from_i32(smi: i32) -> Self {
        let mut this = Self { type_: LiteralForTestType::Smi, string: std::ptr::null::<AstRawString>() };
        *this.smi() = smi;
        this
    }

    #[inline]
    pub unsafe fn from_literal_for_test_type(type_: LiteralForTestType) -> Self {
        Self { type_, string: std::ptr::null::<AstRawString>() }
    }
}

pub unsafe fn load_literal_for_test(builder: *mut BytecodeArrayBuilder, value: *const LiteralForTest) {
    match (*value).type_ {
        LiteralForTestType::String => {
            BytecodeArrayBuilder::load_literal_ast_raw_string(builder, (*value).string);
        }
        LiteralForTestType::HeapNumber => {
            BytecodeArrayBuilder::load_literal_f64(builder, *(*value).number());
        }
        LiteralForTestType::Smi => {
            BytecodeArrayBuilder::load_literal(builder, Smi::from_int(*(*value).smi()));
        }
        LiteralForTestType::True => {
            BytecodeArrayBuilder::load_true(builder);
        }
        LiteralForTestType::False => {
            BytecodeArrayBuilder::load_false(builder);
        }
        LiteralForTestType::Undefined => {
            BytecodeArrayBuilder::load_undefined(builder);
        }
        LiteralForTestType::Null => {
            BytecodeArrayBuilder::load_null(builder);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterStringAddTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterStringAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        rt::object!(
            ast_factory = AstValueFactory::construct(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
            )
        );
        let mut test_cases: [InterpreterTestInterpreterStringAddTestTestBodyTestCase; 8] = [
            InterpreterTestInterpreterStringAddTestTestBodyTestCase {
                lhs: AstValueFactory::get_one_byte_string_str(ast_factory, c"a".as_ptr()),
                rhs: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"b".as_ptr())),
                expected_value: Handle::<Object>::from_handle::<String>(Factory::new_string_from_static_chars::<3>(
                    factory,
                    rt::literal(b"ab\0"),
                    AllocationType::Young,
                )),
                expected_feedback: BinaryOperationFeedbackType::String as i32,
            },
            InterpreterTestInterpreterStringAddTestTestBodyTestCase {
                lhs: AstValueFactory::get_one_byte_string_str(ast_factory, c"aaaaaa".as_ptr()),
                rhs: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"b".as_ptr())),
                expected_value: Handle::<Object>::from_handle::<String>(Factory::new_string_from_static_chars::<8>(
                    factory,
                    rt::literal(b"aaaaaab\0"),
                    AllocationType::Young,
                )),
                expected_feedback: BinaryOperationFeedbackType::String as i32,
            },
            InterpreterTestInterpreterStringAddTestTestBodyTestCase {
                lhs: AstValueFactory::get_one_byte_string_str(ast_factory, c"aaa".as_ptr()),
                rhs: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"bbbbb".as_ptr())),
                expected_value: Handle::<Object>::from_handle::<String>(Factory::new_string_from_static_chars::<9>(
                    factory,
                    rt::literal(b"aaabbbbb\0"),
                    AllocationType::Young,
                )),
                expected_feedback: BinaryOperationFeedbackType::String as i32,
            },
            InterpreterTestInterpreterStringAddTestTestBodyTestCase {
                lhs: AstValueFactory::get_one_byte_string_str(ast_factory, rt::EMPTY.as_ptr()),
                rhs: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"b".as_ptr())),
                expected_value: Handle::<Object>::from_handle::<String>(Factory::new_string_from_static_chars::<2>(
                    factory,
                    rt::literal(b"b\0"),
                    AllocationType::Young,
                )),
                expected_feedback: BinaryOperationFeedbackType::String as i32,
            },
            InterpreterTestInterpreterStringAddTestTestBodyTestCase {
                lhs: AstValueFactory::get_one_byte_string_str(ast_factory, c"a".as_ptr()),
                rhs: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, rt::EMPTY.as_ptr())),
                expected_value: Handle::<Object>::from_handle::<String>(Factory::new_string_from_static_chars::<2>(
                    factory,
                    rt::literal(b"a\0"),
                    AllocationType::Young,
                )),
                expected_feedback: BinaryOperationFeedbackType::String as i32,
            },
            InterpreterTestInterpreterStringAddTestTestBodyTestCase {
                lhs: AstValueFactory::get_one_byte_string_str(ast_factory, c"1.11".as_ptr()),
                rhs: LiteralForTest::from_f64(2.5),
                expected_value: Handle::<Object>::from_handle::<String>(Factory::new_string_from_static_chars::<8>(
                    factory,
                    rt::literal(b"1.112.5\0"),
                    AllocationType::Young,
                )),
                expected_feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterStringAddTestTestBodyTestCase {
                lhs: AstValueFactory::get_one_byte_string_str(ast_factory, c"-1.11".as_ptr()),
                rhs: LiteralForTest::from_f64(2.56),
                expected_value: Handle::<Object>::from_handle::<String>(Factory::new_string_from_static_chars::<10>(
                    factory,
                    rt::literal(b"-1.112.56\0"),
                    AllocationType::Young,
                )),
                expected_feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterStringAddTestTestBodyTestCase {
                lhs: AstValueFactory::get_one_byte_string_str(ast_factory, rt::EMPTY.as_ptr()),
                rhs: LiteralForTest::from_f64(2.5),
                expected_value: Handle::<Object>::from_handle::<String>(Factory::new_string_from_static_chars::<4>(
                    factory,
                    rt::literal(b"2.5\0"),
                    AllocationType::Young,
                )),
                expected_feedback: BinaryOperationFeedbackType::Any as i32,
            },
        ];
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let mut i: usize = 0;
        while i < arraysize!(test_cases) {
            {
                rt::object!(
                    builder = BytecodeArrayBuilder::construct_with_zone(
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        1,
                        1,
                        std::ptr::null_mut::<FeedbackVectorSpec>(),
                        RecordingMode::RECORD_SOURCE_POSITIONS
                    )
                );
                let reg = Register::new(0);
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_literal_ast_raw_string(
                        builder,
                        (*(&raw mut test_cases as *mut InterpreterTestInterpreterStringAddTestTestBodyTestCase).add(i))
                            .lhs,
                    ),
                    reg,
                );
                load_literal_for_test(
                    builder,
                    &raw const (*(&raw mut test_cases as *mut InterpreterTestInterpreterStringAddTestTestBodyTestCase)
                        .add(i))
                    .rhs,
                );
                let bytecode_offset = BytecodeArrayBuilder::current_bytecode_size(builder);
                BytecodeArrayBuilder::return_(BytecodeArrayBuilder::binary_operation(
                    builder,
                    TokenValue::Add,
                    reg,
                    FEEDBACK_IS_EMBEDDED,
                ));
                let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                    builder,
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                );
                rt::object!(
                    tester = InterpreterTester::construct_with_bytecode(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        bytecode_array,
                        MaybeHandle::<FeedbackMetadata>::new(),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut test_cases as *mut InterpreterTestInterpreterStringAddTestTestBodyTestCase).add(i))
                            .expected_value
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *test_cases[i].expected_value)"
                );
                let embedded_feedback = InterpreterTester::get_embedded_feedback_binary_operation_feedback(
                    tester,
                    TokenValue::Add,
                    bytecode_offset,
                    /* feedback_value_offset= */ 2,
                );
                let _cmp = cmp_eq_impl_binary_operation_feedback_type_2(
                    (*(&raw mut test_cases as *mut InterpreterTestInterpreterStringAddTestTestBodyTestCase).add(i))
                        .expected_feedback,
                    embedded_feedback,
                );
                rt::check!(_cmp, v8_fatal, c"test_cases[i].expected_feedback == embedded_feedback");
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_STRING_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_string_add_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_STRING_ADD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterStringAdd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 421)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 421), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 421), UniquePtrInterpreterTestInterpreterStringAddTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterStringAddTest>, UniquePtrInterpreterTestInterpreterStringAddTest>(TestFactoryImpl::<InterpreterTestInterpreterStringAddTest>::new_interpreter_test_interpreter_string_add_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterStringAddTestTestBodyTestCase {
    pub lhs: *const AstRawString,
    pub rhs: LiteralForTest,
    pub expected_value: Handle<Object>,
    pub expected_feedback: i32,
}

impl InterpreterTestInterpreterStringAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_STRING_ADD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterStringAddTestVtable {
        destroy: InterpreterTestInterpreterStringAddTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterStringAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterStringAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterReceiverParameterTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterReceiverParameterTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                0,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_accumulator_with_register(
            builder,
            BytecodeArrayBuilder::receiver(builder),
        ));
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let object = InterpreterTester::new_object(c"({ val : 123 })".as_ptr());
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                bytecode_array,
                MaybeHandle::<FeedbackMetadata>::new(),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableWithReceiver);
        InterpreterTester::get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>(&raw mut callable, tester);
        let return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableWithReceiver::call(
                &raw mut callable,
                DirectHandle::<Object>::from_handle_js_any(object),
            )
            .to_handle_checked(),
        );
        check!(return_val.is_identical_to::<JSAny>(object), c"return_val.is_identical_to(object)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_RECEIVER_PARAMETER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_receiver_parameter_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_RECEIVER_PARAMETER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterReceiverParameter".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 485)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 485), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 485), UniquePtrInterpreterTestInterpreterReceiverParameterTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterReceiverParameterTest>, UniquePtrInterpreterTestInterpreterReceiverParameterTest>(TestFactoryImpl::<InterpreterTestInterpreterReceiverParameterTest>::new_interpreter_test_interpreter_receiver_parameter_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterReceiverParameterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_RECEIVER_PARAMETER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterReceiverParameterTestVtable {
        destroy: InterpreterTestInterpreterReceiverParameterTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterReceiverParameterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterReceiverParameterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterParameter0Test {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterParameter0Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                2,
                0,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_accumulator_with_register(
            builder,
            BytecodeArrayBuilder::parameter(builder, 0),
        ));
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                bytecode_array,
                MaybeHandle::<FeedbackMetadata>::new(),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiverObject);
        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiverObject, 1>(&raw mut callable, tester);
        // Check for heap objects.
        let true_value = Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(Isolate::factory(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        )
            as *mut FactoryBase<Factory>));
        let mut return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableUndefinedReceiverObject::call(&raw mut callable, true_value).to_handle_checked(),
        );
        check!(return_val.is_identical_to::<Object>(true_value), c"return_val.is_identical_to(true_value)");
        // Check for Smis.
        return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableUndefinedReceiverObject::call(
                &raw mut callable,
                Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(3),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
            )
            .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(3),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(3)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_PARAMETER0_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_parameter0_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_PARAMETER0_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterParameter0".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 500)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 500), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 500), UniquePtrInterpreterTestInterpreterParameter0Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterParameter0Test>, UniquePtrInterpreterTestInterpreterParameter0Test>(TestFactoryImpl::<InterpreterTestInterpreterParameter0Test>::new_interpreter_test_interpreter_parameter0_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterParameter0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_PARAMETER0_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterParameter0TestVtable {
        destroy: InterpreterTestInterpreterParameter0Test::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterParameter0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterParameter0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterParameter8Test {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterParameter8Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
            )
        );
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                8,
                0,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::binary_operation(
            BytecodeArrayBuilder::binary_operation(
                BytecodeArrayBuilder::binary_operation(
                    BytecodeArrayBuilder::binary_operation(
                        BytecodeArrayBuilder::binary_operation(
                            BytecodeArrayBuilder::binary_operation(
                                BytecodeArrayBuilder::binary_operation(
                                    BytecodeArrayBuilder::load_accumulator_with_register(
                                        builder,
                                        BytecodeArrayBuilder::receiver(builder),
                                    ),
                                    TokenValue::Add,
                                    BytecodeArrayBuilder::parameter(builder, 0),
                                    FEEDBACK_IS_EMBEDDED,
                                ),
                                TokenValue::Add,
                                BytecodeArrayBuilder::parameter(builder, 1),
                                FEEDBACK_IS_EMBEDDED,
                            ),
                            TokenValue::Add,
                            BytecodeArrayBuilder::parameter(builder, 2),
                            FEEDBACK_IS_EMBEDDED,
                        ),
                        TokenValue::Add,
                        BytecodeArrayBuilder::parameter(builder, 3),
                        FEEDBACK_IS_EMBEDDED,
                    ),
                    TokenValue::Add,
                    BytecodeArrayBuilder::parameter(builder, 4),
                    FEEDBACK_IS_EMBEDDED,
                ),
                TokenValue::Add,
                BytecodeArrayBuilder::parameter(builder, 5),
                FEEDBACK_IS_EMBEDDED,
            ),
            TokenValue::Add,
            BytecodeArrayBuilder::parameter(builder, 6),
            FEEDBACK_IS_EMBEDDED,
        ));
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                bytecode_array,
                MaybeHandle::<FeedbackMetadata>::new(),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableWithReceiverObject);
        InterpreterTester::get_callable_with_receiver::<InterpreterCallableWithReceiverObject, 7>(
            &raw mut callable,
            tester,
        );
        let arg1 = DirectHandle::<Smi>::with_object_smi(
            Smi::from_int(1),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let arg2 = Handle::<Smi>::with_object_smi(
            Smi::from_int(2),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let arg3 = Handle::<Smi>::with_object_smi(
            Smi::from_int(3),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let arg4 = Handle::<Smi>::with_object_smi(
            Smi::from_int(4),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let arg5 = Handle::<Smi>::with_object_smi(
            Smi::from_int(5),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let arg6 = Handle::<Smi>::with_object_smi(
            Smi::from_int(6),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let arg7 = Handle::<Smi>::with_object_smi(
            Smi::from_int(7),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let arg8 = Handle::<Smi>::with_object_smi(
            Smi::from_int(8),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // Check for Smis.
        let return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableWithReceiverObject::call(
                &raw mut callable,
                DirectHandle::<Object>::from_direct_handle_smi(arg1),
                Handle::<Object>::from_handle::<Smi>(arg2),
                Handle::<Object>::from_handle::<Smi>(arg3),
                Handle::<Object>::from_handle::<Smi>(arg4),
                Handle::<Object>::from_handle::<Smi>(arg5),
                Handle::<Object>::from_handle::<Smi>(arg6),
                Handle::<Object>::from_handle::<Smi>(arg7),
                Handle::<Object>::from_handle::<Smi>(arg8),
            )
            .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(36),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(36)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_PARAMETER8_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_parameter8_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_PARAMETER8_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterParameter8".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 520)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 520), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 520), UniquePtrInterpreterTestInterpreterParameter8Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterParameter8Test>, UniquePtrInterpreterTestInterpreterParameter8Test>(TestFactoryImpl::<InterpreterTestInterpreterParameter8Test>::new_interpreter_test_interpreter_parameter8_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterParameter8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_PARAMETER8_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterParameter8TestVtable {
        destroy: InterpreterTestInterpreterParameter8Test::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterParameter8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterParameter8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBinaryOpTypeFeedbackTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterBinaryOpTypeFeedbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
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
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(5),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::from_i32(Smi::MAX_VALUE),
                arg2: LiteralForTest::from_i32(1),
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    Smi::MAX_VALUE as f64 + 1.0,
                )),
                feedback: if V8_FLAGS.additive_safe_int_feedback.to_bool() {
                    BinaryOperationFeedbackType::AdditiveSafeInteger
                } else {
                    BinaryOperationFeedbackType::Number
                } as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    3.1415 + 3.0,
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_f64(1.4142),
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    3.1415 + 1.4142,
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"foo".as_ptr())),
                arg2: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"bar".as_ptr())),
                result: Handle::<Object>::from_handle::<String>(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    c"foobar".as_ptr(),
                    AllocationType::Young,
                )),
                feedback: BinaryOperationFeedbackType::String as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::from_i32(2),
                arg2: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"2".as_ptr())),
                result: Handle::<Object>::from_handle::<String>(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    c"22".as_ptr(),
                    AllocationType::Young,
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::from_i32(2),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(-1),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::from_i32(Smi::MIN_VALUE),
                arg2: LiteralForTest::from_i32(1),
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    Smi::MIN_VALUE as f64 - 1.0,
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    3.1415 - 3.0,
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_f64(1.4142),
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    3.1415 - 1.4142,
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::from_i32(2),
                arg2: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"1".as_ptr())),
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(1),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mul,
                arg1: LiteralForTest::from_i32(2),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(6),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mul,
                arg1: LiteralForTest::from_i32(Smi::MIN_VALUE),
                arg2: LiteralForTest::from_i32(2),
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    Smi::MIN_VALUE as f64 * 2.0,
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mul,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    3.0 * 3.1415,
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mul,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_f64(1.4142),
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    3.1415 * 1.4142,
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mul,
                arg1: LiteralForTest::from_i32(2),
                arg2: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"1".as_ptr())),
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(2),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Div,
                arg1: LiteralForTest::from_i32(6),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(2),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Div,
                arg1: LiteralForTest::from_i32(3),
                arg2: LiteralForTest::from_i32(2),
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    3.0 / 2.0,
                )),
                feedback: BinaryOperationFeedbackType::SignedSmallInputs as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Div,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    3.1415 / 3.0,
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Div,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_f64(-f64::INFINITY),
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    -0.0,
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Div,
                arg1: LiteralForTest::from_i32(2),
                arg2: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"1".as_ptr())),
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(2),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mod,
                arg1: LiteralForTest::from_i32(5),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(2),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mod,
                arg1: LiteralForTest::from_i32(-4),
                arg2: LiteralForTest::from_i32(2),
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    -0.0,
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mod,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: LiteralForTest::from_i32(3),
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    rt::math::fmod(3.1415f64, 3.0f64),
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mod,
                arg1: LiteralForTest::from_f64(-3.1415),
                arg2: LiteralForTest::from_f64(-1.4142),
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    rt::math::fmod(-3.1415f64, -1.4142f64),
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Mod,
                arg1: LiteralForTest::from_i32(3),
                arg2: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"-2".as_ptr())),
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(1),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
        ];
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        for test_case in rt::each_in(&raw const test_cases) {
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    1,
                    1,
                    std::ptr::null_mut::<FeedbackVectorSpec>(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            let reg = Register::new(0);
            load_literal_for_test(builder, &raw const (*test_case).arg1);
            BytecodeArrayBuilder::store_accumulator_in_register(builder, reg);
            load_literal_for_test(builder, &raw const (*test_case).arg2);
            let bytecode_offset = BytecodeArrayBuilder::current_bytecode_size(builder);
            BytecodeArrayBuilder::return_(BytecodeArrayBuilder::binary_operation(
                builder,
                (*test_case).op,
                reg,
                FEEDBACK_IS_EMBEDDED,
            ));
            let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                builder,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            rt::object!(
                tester = InterpreterTester::construct_with_bytecode(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    bytecode_array,
                    MaybeHandle::<FeedbackMetadata>::new(),
                    FUNCTION_NAME.p() as *const i8
                )
            );
            let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
            InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
            let return_val = DirectHandle::<Object>::from_handle(
                InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
            );
            let embedded_feedback = InterpreterTester::get_embedded_feedback_binary_operation_feedback(
                tester,
                (*test_case).op,
                bytecode_offset,
                /* feedback_value_offset= */ 2,
            );
            let _cmp = cmp_eq_impl_binary_operation_feedback_type_2((*test_case).feedback, embedded_feedback);
            rt::check!(_cmp, v8_fatal, c"test_case.feedback == embedded_feedback");
            check!(
                Maybe::<bool>::to_checked(&Object::equals(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    DirectHandle::<Object>::from_handle((*test_case).result),
                    return_val
                )),
                c"Object::Equals(i_isolate(), test_case.result, return_val).ToChecked()"
            );
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_BINARY_OP_TYPE_FEEDBACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_binary_op_type_feedback_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_BINARY_OP_TYPE_FEEDBACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterBinaryOpTypeFeedback".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 556)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 556), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 556), UniquePtrInterpreterTestInterpreterBinaryOpTypeFeedbackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterBinaryOpTypeFeedbackTest>, UniquePtrInterpreterTestInterpreterBinaryOpTypeFeedbackTest>(TestFactoryImpl::<InterpreterTestInterpreterBinaryOpTypeFeedbackTest>::new_interpreter_test_interpreter_binary_op_type_feedback_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_BINARY_OP_TYPE_FEEDBACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterBinaryOpTypeFeedbackTestVtable {
        destroy: InterpreterTestInterpreterBinaryOpTypeFeedbackTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterBinaryOpTypeFeedbackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterBinaryOpTypeFeedbackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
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
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(44),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::from_i32(2),
                arg2: Smi::MAX_VALUE,
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    Smi::MAX_VALUE as f64 + 2.0,
                )),
                feedback: if V8_FLAGS.additive_safe_int_feedback.to_bool() {
                    BinaryOperationFeedbackType::AdditiveSafeInteger
                } else {
                    BinaryOperationFeedbackType::Number
                } as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: 2,
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    3.1415 + 2.0,
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Add,
                arg1: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"2".as_ptr())),
                arg2: 2,
                result: Handle::<Object>::from_handle::<String>(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    c"22".as_ptr(),
                    AllocationType::Young,
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::from_i32(2),
                arg2: 42,
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(-40),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::from_i32(Smi::MIN_VALUE),
                arg2: 1,
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    Smi::MIN_VALUE as f64 - 1.0,
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: 2,
                result: Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                    3.1415 - 2.0,
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sub,
                arg1: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"2".as_ptr())),
                arg2: 2,
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::zero(),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::BitOr,
                arg1: LiteralForTest::from_i32(4),
                arg2: 1,
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(5),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::BitOr,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: 8,
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(11),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::BitOr,
                arg1: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"2".as_ptr())),
                arg2: 1,
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(3),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::BitAnd,
                arg1: LiteralForTest::from_i32(3),
                arg2: 1,
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(1),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::BitAnd,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: 2,
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(2),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::BitAnd,
                arg1: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"2".as_ptr())),
                arg2: 1,
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::zero(),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Shl,
                arg1: LiteralForTest::from_i32(3),
                arg2: 1,
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(6),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Shl,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: 2,
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(12),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Shl,
                arg1: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"2".as_ptr())),
                arg2: 1,
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(4),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sar,
                arg1: LiteralForTest::from_i32(3),
                arg2: 1,
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(1),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::SignedSmall as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sar,
                arg1: LiteralForTest::from_f64(3.1415),
                arg2: 2,
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::zero(),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::Number as i32,
            },
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestTestBodyBinaryOpExpectation {
                op: TokenValue::Sar,
                arg1: LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"2".as_ptr())),
                arg2: 1,
                result: Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(1),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                feedback: BinaryOperationFeedbackType::Any as i32,
            },
        ];
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        for test_case in rt::each_in(&raw const test_cases) {
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    1,
                    1,
                    std::ptr::null_mut::<FeedbackVectorSpec>(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            let reg = Register::new(0);
            load_literal_for_test(builder, &raw const (*test_case).arg1);
            BytecodeArrayBuilder::load_literal(
                BytecodeArrayBuilder::store_accumulator_in_register(builder, reg),
                Smi::from_int((*test_case).arg2),
            );
            let bytecode_offset = BytecodeArrayBuilder::current_bytecode_size(builder);
            BytecodeArrayBuilder::return_(BytecodeArrayBuilder::binary_operation(
                builder,
                (*test_case).op,
                reg,
                FEEDBACK_IS_EMBEDDED,
            ));
            let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                builder,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            rt::object!(
                tester = InterpreterTester::construct_with_bytecode(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    bytecode_array,
                    MaybeHandle::<FeedbackMetadata>::new(),
                    FUNCTION_NAME.p() as *const i8
                )
            );
            let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
            InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
            let return_val = DirectHandle::<Object>::from_handle(
                InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
            );
            let embedded_feedback = InterpreterTester::get_embedded_feedback_binary_operation_feedback(
                tester,
                (*test_case).op,
                bytecode_offset,
                /* feedback_value_offset= */ 2,
            );
            let _cmp = cmp_eq_impl_binary_operation_feedback_type_2((*test_case).feedback, embedded_feedback);
            rt::check!(_cmp, v8_fatal, c"test_case.feedback == embedded_feedback");
            check!(
                Maybe::<bool>::to_checked(&Object::equals(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    DirectHandle::<Object>::from_handle((*test_case).result),
                    return_val
                )),
                c"Object::Equals(i_isolate(), test_case.result, return_val).ToChecked()"
            );
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_BINARY_OP_SMI_TYPE_FEEDBACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_binary_op_smi_type_feedback_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_BINARY_OP_SMI_TYPE_FEEDBACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterBinaryOpSmiTypeFeedback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                688,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                688,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                688,
            ),
            UniquePtrInterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest>,
                    UniquePtrInterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest,
                >(TestFactoryImpl::<
                    InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest,
                >::new_interpreter_test_interpreter_binary_op_smi_type_feedback_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_BINARY_OP_SMI_TYPE_FEEDBACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTestVtable {
        destroy: InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterBinaryOpSmiTypeFeedbackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterUnaryOpFeedbackTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterUnaryOpFeedbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        let smi_one = Handle::<Smi>::with_object_smi(
            Smi::from_int(1),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let smi_max = Handle::<Smi>::with_object_smi(
            Smi::from_int(Smi::MAX_VALUE),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let smi_min = Handle::<Smi>::with_object_smi(
            Smi::from_int(Smi::MIN_VALUE),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let number = FactoryBase::<Factory>::new_heap_number_young(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)) as *mut FactoryBase<Factory>,
            2.1,
        );
        let bigint = BigInt::from_number(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            DirectHandle::<Object>::from_handle_smi(smi_max),
        )
        .to_handle_checked();
        let str_ = FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)) as *mut FactoryBase<Factory>,
            c"42".as_ptr(),
            AllocationType::Young,
        );
        // Testing ADD and BIT_NOT would require generalizing the test setup.
        let test_cases: [InterpreterTestInterpreterUnaryOpFeedbackTestTestBodyTestCase; 3] = [
            InterpreterTestInterpreterUnaryOpFeedbackTestTestBodyTestCase {
                op: TokenValue::Sub,
                smi_feedback_value: smi_one,
                smi_to_number_feedback_value: smi_min,
                number_feedback_value: number,
                bigint_feedback_value: bigint,
                any_feedback_value: Handle::<Object>::from_handle::<String>(str_),
            },
            InterpreterTestInterpreterUnaryOpFeedbackTestTestBodyTestCase {
                op: TokenValue::Inc,
                smi_feedback_value: smi_one,
                smi_to_number_feedback_value: smi_max,
                number_feedback_value: number,
                bigint_feedback_value: bigint,
                any_feedback_value: Handle::<Object>::from_handle::<String>(str_),
            },
            InterpreterTestInterpreterUnaryOpFeedbackTestTestBodyTestCase {
                op: TokenValue::Dec,
                smi_feedback_value: smi_one,
                smi_to_number_feedback_value: smi_min,
                number_feedback_value: number,
                bigint_feedback_value: bigint,
                any_feedback_value: Handle::<Object>::from_handle::<String>(str_),
            },
        ];
        for test_case in rt::each_in(&raw const test_cases) {
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    6,
                    0,
                    std::ptr::null_mut::<FeedbackVectorSpec>(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            BytecodeArrayBuilder::return_(BytecodeArrayBuilder::unary_operation(
                BytecodeArrayBuilder::load_accumulator_with_register(
                    BytecodeArrayBuilder::unary_operation(
                        BytecodeArrayBuilder::load_accumulator_with_register(
                            BytecodeArrayBuilder::unary_operation(
                                BytecodeArrayBuilder::load_accumulator_with_register(
                                    BytecodeArrayBuilder::unary_operation(
                                        BytecodeArrayBuilder::load_accumulator_with_register(
                                            BytecodeArrayBuilder::unary_operation(
                                                BytecodeArrayBuilder::load_accumulator_with_register(
                                                    builder,
                                                    BytecodeArrayBuilder::parameter(builder, 0),
                                                ),
                                                (*test_case).op,
                                                FEEDBACK_IS_EMBEDDED,
                                            ),
                                            BytecodeArrayBuilder::parameter(builder, 1),
                                        ),
                                        (*test_case).op,
                                        FEEDBACK_IS_EMBEDDED,
                                    ),
                                    BytecodeArrayBuilder::parameter(builder, 2),
                                ),
                                (*test_case).op,
                                FEEDBACK_IS_EMBEDDED,
                            ),
                            BytecodeArrayBuilder::parameter(builder, 3),
                        ),
                        (*test_case).op,
                        FEEDBACK_IS_EMBEDDED,
                    ),
                    BytecodeArrayBuilder::parameter(builder, 4),
                ),
                (*test_case).op,
                FEEDBACK_IS_EMBEDDED,
            ));
            let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                builder,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            // Walk the built bytecode array to recover the exact unary-op offsets;
            // the register optimizer may defer Ldar emissions so
            // `current_bytecode_size()` at build time doesn't always match the final
            // layout.
            rt::local!(unary_bytecode_offsets, [usize; 5]);
            let mut unary_bytecode_count: i32 = 0;
            {
                rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, 0));
                while !BytecodeArrayIterator::done(it) {
                    if Bytecodes::is_unary_op_with_embedded_feedback(BytecodeArrayIterator::current_bytecode(it)) {
                        check_lt!(unary_bytecode_count, 5, c"unary_bytecode_count < 5");
                        let v = unary_bytecode_count;
                        unary_bytecode_count = v.wrapping_add(1);
                        *(unary_bytecode_offsets as *mut usize).offset(v as isize) =
                            BytecodeArrayIterator::current_offset(it) as usize;
                    }
                    BytecodeArrayIterator::advance(it);
                }
            }
            check_eq!(unary_bytecode_count, 5, c"unary_bytecode_count == 5");
            rt::object!(
                tester = InterpreterTester::construct_with_bytecode(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    bytecode_array,
                    MaybeHandle::<FeedbackMetadata>::new(),
                    FUNCTION_NAME.p() as *const i8
                )
            );
            let mut callable = rt::room!(InterpreterCallableUndefinedReceiverObjectHandleObjectHandle);
            InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiverObjectHandleObjectHandle, 5>(
                &raw mut callable,
                tester,
            );
            InterpreterCallableUndefinedReceiverObjectHandleObjectHandle::call(
                &raw mut callable,
                Handle::<Object>::from_handle::<Smi>((*test_case).smi_feedback_value),
                Handle::<Object>::from_handle::<Smi>((*test_case).smi_to_number_feedback_value),
                Handle::<Object>::from_handle::<HeapNumber>((*test_case).number_feedback_value),
                Handle::<Object>::from_handle::<BigInt>((*test_case).bigint_feedback_value),
                (*test_case).any_feedback_value,
            )
            .to_handle_checked();
            let feedback0 = InterpreterTester::get_embedded_feedback_binary_operation_feedback(
                tester,
                (*test_case).op,
                (*unary_bytecode_offsets)[0],
                /* feedback_value_offset= */ 1,
            );
            let _cmp = cmp_eq_impl_binary_operation_feedback_type(BinaryOperationFeedbackType::SignedSmall, feedback0);
            rt::check!(_cmp, v8_fatal, c"BinaryOperationFeedback::kSignedSmall == feedback0");
            let feedback1 = InterpreterTester::get_embedded_feedback_binary_operation_feedback(
                tester,
                (*test_case).op,
                (*unary_bytecode_offsets)[1],
                /* feedback_value_offset= */ 1,
            );
            let _cmp = cmp_eq_impl_binary_operation_feedback_type(BinaryOperationFeedbackType::Number, feedback1);
            rt::check!(_cmp, v8_fatal, c"BinaryOperationFeedback::kNumber == feedback1");
            let feedback2 = InterpreterTester::get_embedded_feedback_binary_operation_feedback(
                tester,
                (*test_case).op,
                (*unary_bytecode_offsets)[2],
                /* feedback_value_offset= */ 1,
            );
            let _cmp = cmp_eq_impl_binary_operation_feedback_type(BinaryOperationFeedbackType::Number, feedback2);
            rt::check!(_cmp, v8_fatal, c"BinaryOperationFeedback::kNumber == feedback2");
            let feedback3 = InterpreterTester::get_embedded_feedback_binary_operation_feedback(
                tester,
                (*test_case).op,
                (*unary_bytecode_offsets)[3],
                /* feedback_value_offset= */ 1,
            );
            let _cmp = cmp_eq_impl_binary_operation_feedback_type(BinaryOperationFeedbackType::BigInt, feedback3);
            rt::check!(_cmp, v8_fatal, c"BinaryOperationFeedback::kBigInt == feedback3");
            let feedback4 = InterpreterTester::get_embedded_feedback_binary_operation_feedback(
                tester,
                (*test_case).op,
                (*unary_bytecode_offsets)[4],
                /* feedback_value_offset= */ 1,
            );
            let _cmp = cmp_eq_impl_binary_operation_feedback_type(BinaryOperationFeedbackType::Any, feedback4);
            rt::check!(_cmp, v8_fatal, c"BinaryOperationFeedback::kAny == feedback4");
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_UNARY_OP_FEEDBACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_unary_op_feedback_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_UNARY_OP_FEEDBACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterUnaryOpFeedback".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 793)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 793), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 793), UniquePtrInterpreterTestInterpreterUnaryOpFeedbackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterUnaryOpFeedbackTest>, UniquePtrInterpreterTestInterpreterUnaryOpFeedbackTest>(TestFactoryImpl::<InterpreterTestInterpreterUnaryOpFeedbackTest>::new_interpreter_test_interpreter_unary_op_feedback_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterUnaryOpFeedbackTestTestBodyTestCase {
    pub op: TokenValue,
    pub smi_feedback_value: Handle<Smi>,
    pub smi_to_number_feedback_value: Handle<Smi>,
    pub number_feedback_value: Handle<HeapNumber>,
    pub bigint_feedback_value: Handle<BigInt>,
    pub any_feedback_value: Handle<Object>,
}

impl InterpreterTestInterpreterUnaryOpFeedbackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_UNARY_OP_FEEDBACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterUnaryOpFeedbackTestVtable {
        destroy: InterpreterTestInterpreterUnaryOpFeedbackTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterUnaryOpFeedbackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterUnaryOpFeedbackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBitwiseTypeFeedbackTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterBitwiseTypeFeedbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        for op in rt::values_in(BITWISE_BINARY_OPERATORS.p()) {
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    5,
                    0,
                    std::ptr::null_mut::<FeedbackVectorSpec>(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            BytecodeArrayBuilder::return_(BytecodeArrayBuilder::binary_operation(
                BytecodeArrayBuilder::binary_operation(
                    BytecodeArrayBuilder::binary_operation(
                        BytecodeArrayBuilder::load_accumulator_with_register(
                            builder,
                            BytecodeArrayBuilder::parameter(builder, 0),
                        ),
                        op,
                        BytecodeArrayBuilder::parameter(builder, 1),
                        FEEDBACK_IS_EMBEDDED,
                    ),
                    op,
                    BytecodeArrayBuilder::parameter(builder, 2),
                    FEEDBACK_IS_EMBEDDED,
                ),
                op,
                BytecodeArrayBuilder::parameter(builder, 3),
                FEEDBACK_IS_EMBEDDED,
            ));
            let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                builder,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            // Walk the built bytecode array to recover the exact binop offsets; the
            // register optimizer may defer Ldar emissions so `current_bytecode_size()`
            // at build time doesn't always match the final layout.
            let mut offsets = rt::room!([usize; 3]);
            let mut found: i32 = 0;
            {
                rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, 0));
                while !BytecodeArrayIterator::done(it) {
                    if Bytecodes::is_binary_op_with_embedded_feedback(BytecodeArrayIterator::current_bytecode(it)) {
                        check_lt!(found, 3, c"found < 3");
                        let v = found;
                        found = v.wrapping_add(1);
                        *(&raw mut offsets as *mut usize).offset(v as isize) =
                            BytecodeArrayIterator::current_offset(it) as usize;
                    }
                    BytecodeArrayIterator::advance(it);
                }
            }
            check_eq!(found, 3, c"found == 3");
            rt::object!(
                tester = InterpreterTester::construct_with_bytecode(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    bytecode_array,
                    MaybeHandle::<FeedbackMetadata>::new(),
                    FUNCTION_NAME.p() as *const i8
                )
            );
            let mut callable = rt::room!(InterpreterCallableUndefinedReceiverObjectHandleObjectHandle_2);
            InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiverObjectHandleObjectHandle_2, 4>(
                &raw mut callable,
                tester,
            );
            let arg1 = Handle::<Smi>::with_object_smi(
                Smi::from_int(2),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            let arg2 = Handle::<Smi>::with_object_smi(
                Smi::from_int(2),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            let arg3 = FactoryBase::<Factory>::new_heap_number_young(
                Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                    as *mut FactoryBase<Factory>,
                2.2,
            );
            let arg4 = FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                    as *mut FactoryBase<Factory>,
                c"2".as_ptr(),
                AllocationType::Young,
            );
            InterpreterCallableUndefinedReceiverObjectHandleObjectHandle_2::call(
                &raw mut callable,
                Handle::<Object>::from_handle::<Smi>(arg1),
                Handle::<Object>::from_handle::<Smi>(arg2),
                Handle::<Object>::from_handle::<HeapNumber>(arg3),
                Handle::<Object>::from_handle::<String>(arg4),
            )
            .to_handle_checked();
            let feedback0 = InterpreterTester::get_embedded_feedback_binary_operation_feedback(
                tester, op, offsets[0], /* feedback_value_offset= */ 2,
            );
            let _cmp = cmp_eq_impl_binary_operation_feedback_type(BinaryOperationFeedbackType::SignedSmall, feedback0);
            rt::check!(_cmp, v8_fatal, c"BinaryOperationFeedback::kSignedSmall == feedback0");
            let feedback1 = InterpreterTester::get_embedded_feedback_binary_operation_feedback(
                tester, op, offsets[1], /* feedback_value_offset= */ 2,
            );
            let _cmp = cmp_eq_impl_binary_operation_feedback_type(BinaryOperationFeedbackType::Number, feedback1);
            rt::check!(_cmp, v8_fatal, c"BinaryOperationFeedback::kNumber == feedback1");
            let feedback2 = InterpreterTester::get_embedded_feedback_binary_operation_feedback(
                tester, op, offsets[2], /* feedback_value_offset= */ 2,
            );
            let _cmp = cmp_eq_impl_binary_operation_feedback_type(BinaryOperationFeedbackType::Any, feedback2);
            rt::check!(_cmp, v8_fatal, c"BinaryOperationFeedback::kAny == feedback2");
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_BITWISE_TYPE_FEEDBACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_bitwise_type_feedback_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_BITWISE_TYPE_FEEDBACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterBitwiseTypeFeedback".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 879)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 879), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 879), UniquePtrInterpreterTestInterpreterBitwiseTypeFeedbackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterBitwiseTypeFeedbackTest>, UniquePtrInterpreterTestInterpreterBitwiseTypeFeedbackTest>(TestFactoryImpl::<InterpreterTestInterpreterBitwiseTypeFeedbackTest>::new_interpreter_test_interpreter_bitwise_type_feedback_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_BITWISE_TYPE_FEEDBACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterBitwiseTypeFeedbackTestVtable {
        destroy: InterpreterTestInterpreterBitwiseTypeFeedbackTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterBitwiseTypeFeedbackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterBitwiseTypeFeedbackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterParameter1AssignTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterParameter1AssignTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                0,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_accumulator_with_register(
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_literal(builder, Smi::from_int(5)),
                BytecodeArrayBuilder::receiver(builder),
            ),
            BytecodeArrayBuilder::receiver(builder),
        ));
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                bytecode_array,
                MaybeHandle::<FeedbackMetadata>::new(),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableWithReceiver);
        InterpreterTester::get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>(&raw mut callable, tester);
        let return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableWithReceiver::call(
                &raw mut callable,
                DirectHandle::<Object>::from_direct_handle_smi(DirectHandle::<Smi>::with_object_smi(
                    Smi::from_int(3),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
            )
            .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(5),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(5)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_PARAMETER1_ASSIGN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_parameter1_assign_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_PARAMETER1_ASSIGN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterParameter1Assign".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 935)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 935), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 935), UniquePtrInterpreterTestInterpreterParameter1AssignTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterParameter1AssignTest>, UniquePtrInterpreterTestInterpreterParameter1AssignTest>(TestFactoryImpl::<InterpreterTestInterpreterParameter1AssignTest>::new_interpreter_test_interpreter_parameter1_assign_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterParameter1AssignTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_PARAMETER1_ASSIGN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterParameter1AssignTestVtable {
        destroy: InterpreterTestInterpreterParameter1AssignTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterParameter1AssignTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterParameter1AssignTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadGlobalTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLoadGlobalTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test loading a global.
        let mut source = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str(t_2.p(), c"var global = 321;\nfunction ".as_ptr(), {
                InterpreterTester::function_name(t.p());
                t.live()
            });
            add_str_string(&raw mut source, t_2.live(), c"() {\n  return global;\n}".as_ptr());
        }
        let _source = rt::guard(&raw mut source);
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                string::c_str(&raw const source),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
        let return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(321),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(321)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_GLOBAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_global_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_GLOBAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLoadGlobal".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 953)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 953), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 953), UniquePtrInterpreterTestInterpreterLoadGlobalTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLoadGlobalTest>, UniquePtrInterpreterTestInterpreterLoadGlobalTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadGlobalTest>::new_interpreter_test_interpreter_load_global_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLoadGlobalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_GLOBAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLoadGlobalTestVtable {
        destroy: InterpreterTestInterpreterLoadGlobalTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLoadGlobalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLoadGlobalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterStoreGlobalTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterStoreGlobalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        // Test storing to a global.
        let mut source = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str(t_2.p(), c"var global = 321;\nfunction ".as_ptr(), {
                InterpreterTester::function_name(t.p());
                t.live()
            });
            add_str_string(&raw mut source, t_2.live(), c"() {\n  global = 999;\n}".as_ptr());
        }
        let _source = rt::guard(&raw mut source);
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                string::c_str(&raw const source),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
        InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked();
        let name =
            DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(factory, string_view::of(c"global")));
        let global_obj = DirectHandle::<Object>::from_handle(
            Object::get_property_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                DirectHandle::<JSAny>::from_handle_js_global_object(Isolate::global_object(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                DirectHandle::<Name>::from_direct_handle(name),
            )
            .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(global_obj.deref_object()),
            Smi::from_int(999),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*global_obj) == Smi::FromInt(999)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_STORE_GLOBAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_store_global_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_STORE_GLOBAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterStoreGlobal".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 969)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 969), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 969), UniquePtrInterpreterTestInterpreterStoreGlobalTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterStoreGlobalTest>, UniquePtrInterpreterTestInterpreterStoreGlobalTest>(TestFactoryImpl::<InterpreterTestInterpreterStoreGlobalTest>::new_interpreter_test_interpreter_store_global_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterStoreGlobalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_STORE_GLOBAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterStoreGlobalTestVtable {
        destroy: InterpreterTestInterpreterStoreGlobalTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterStoreGlobalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterStoreGlobalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCallGlobalTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterCallGlobalTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test calling a global function.
        let mut source = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str(t_2.p(), c"function g_add(a, b) { return a + b; }\nfunction ".as_ptr(), {
                InterpreterTester::function_name(t.p());
                t.live()
            });
            add_str_string(&raw mut source, t_2.live(), c"() {\n  return g_add(5, 10);\n}".as_ptr());
        }
        let _source = rt::guard(&raw mut source);
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                string::c_str(&raw const source),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
        let return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(15),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(15)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CALL_GLOBAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_call_global_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CALL_GLOBAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterCallGlobal".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 991)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 991), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 991), UniquePtrInterpreterTestInterpreterCallGlobalTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterCallGlobalTest>, UniquePtrInterpreterTestInterpreterCallGlobalTest>(TestFactoryImpl::<InterpreterTestInterpreterCallGlobalTest>::new_interpreter_test_interpreter_call_global_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterCallGlobalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_CALL_GLOBAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterCallGlobalTestVtable {
        destroy: InterpreterTestInterpreterCallGlobalTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterCallGlobalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterCallGlobalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadUnallocatedTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLoadUnallocatedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test loading an unallocated global.
        let mut source = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str(t_2.p(), c"unallocated = 123;\nfunction ".as_ptr(), {
                InterpreterTester::function_name(t.p());
                t.live()
            });
            add_str_string(&raw mut source, t_2.live(), c"() {\n  return unallocated;\n}".as_ptr());
        }
        let _source = rt::guard(&raw mut source);
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                string::c_str(&raw const source),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
        let return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(123),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(123)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_UNALLOCATED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_unallocated_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_UNALLOCATED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLoadUnallocated".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1007)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1007), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1007), UniquePtrInterpreterTestInterpreterLoadUnallocatedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLoadUnallocatedTest>, UniquePtrInterpreterTestInterpreterLoadUnallocatedTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadUnallocatedTest>::new_interpreter_test_interpreter_load_unallocated_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLoadUnallocatedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_UNALLOCATED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLoadUnallocatedTestVtable {
        destroy: InterpreterTestInterpreterLoadUnallocatedTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLoadUnallocatedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLoadUnallocatedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterStoreUnallocatedTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterStoreUnallocatedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        // Test storing to an unallocated global.
        let mut source = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str(t_2.p(), c"unallocated = 321;\nfunction ".as_ptr(), {
                InterpreterTester::function_name(t.p());
                t.live()
            });
            add_str_string(&raw mut source, t_2.live(), c"() {\n  unallocated = 999;\n}".as_ptr());
        }
        let _source = rt::guard(&raw mut source);
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                string::c_str(&raw const source),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
        InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked();
        let name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            string_view::of(c"unallocated"),
        ));
        let global_obj = DirectHandle::<Object>::from_handle(
            Object::get_property_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                DirectHandle::<JSAny>::from_handle_js_global_object(Isolate::global_object(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
                DirectHandle::<Name>::from_direct_handle(name),
            )
            .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(global_obj.deref_object()),
            Smi::from_int(999),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*global_obj) == Smi::FromInt(999)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_STORE_UNALLOCATED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_store_unallocated_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_STORE_UNALLOCATED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterStoreUnallocated".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1023)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1023), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1023), UniquePtrInterpreterTestInterpreterStoreUnallocatedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterStoreUnallocatedTest>, UniquePtrInterpreterTestInterpreterStoreUnallocatedTest>(TestFactoryImpl::<InterpreterTestInterpreterStoreUnallocatedTest>::new_interpreter_test_interpreter_store_unallocated_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterStoreUnallocatedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_STORE_UNALLOCATED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterStoreUnallocatedTestVtable {
        destroy: InterpreterTestInterpreterStoreUnallocatedTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterStoreUnallocatedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterStoreUnallocatedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadNamedPropertyTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLoadNamedPropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
            )
        );
        rt::local!(
            feedback_spec =
                FeedbackVectorSpec::construct(TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone))
        );
        let slot = FeedbackVectorSpec::add_load_ic_slot(feedback_spec);
        let metadata = FeedbackMetadata::make::<Isolate, Factory>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            feedback_spec,
        );
        let name = AstValueFactory::get_one_byte_string_str(ast_factory, c"val".as_ptr());
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                0,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_named_property(
            builder,
            BytecodeArrayBuilder::receiver(builder),
            name,
            get_index(slot),
        ));
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                bytecode_array,
                MaybeHandle::<FeedbackMetadata>::from_handle::<FeedbackMetadata>(metadata),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableWithReceiver);
        InterpreterTester::get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>(&raw mut callable, tester);
        let object = DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(c"({ val : 123 })".as_ptr()));
        // Test IC miss.
        let mut return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableWithReceiver::call(
                &raw mut callable,
                DirectHandle::<Object>::from_direct_handle_js_any(object),
            )
            .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(123),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(123)");
        // Test transition to monomorphic IC.
        return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableWithReceiver::call(
                &raw mut callable,
                DirectHandle::<Object>::from_direct_handle_js_any(object),
            )
            .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(123),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(123)");
        // Test transition to polymorphic IC.
        let object2 =
            DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(c"({ val : 456, other : 123 })".as_ptr()));
        return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableWithReceiver::call(
                &raw mut callable,
                DirectHandle::<Object>::from_direct_handle_js_any(object2),
            )
            .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(456),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(456)");
        // Test transition to megamorphic IC.
        let object3 =
            DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(c"({ val : 789, val2 : 123 })".as_ptr()));
        InterpreterCallableWithReceiver::call(
            &raw mut callable,
            DirectHandle::<Object>::from_direct_handle_js_any(object3),
        )
        .to_handle_checked();
        let object4 =
            DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(c"({ val : 789, val3 : 123 })".as_ptr()));
        InterpreterCallableWithReceiver::call(
            &raw mut callable,
            DirectHandle::<Object>::from_direct_handle_js_any(object4),
        )
        .to_handle_checked();
        let object5 =
            DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(c"({ val : 789, val4 : 123 })".as_ptr()));
        return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableWithReceiver::call(
                &raw mut callable,
                DirectHandle::<Object>::from_direct_handle_js_any(object5),
            )
            .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(789),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(789)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_NAMED_PROPERTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_named_property_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_NAMED_PROPERTY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLoadNamedProperty".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1045)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1045), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1045), UniquePtrInterpreterTestInterpreterLoadNamedPropertyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLoadNamedPropertyTest>, UniquePtrInterpreterTestInterpreterLoadNamedPropertyTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadNamedPropertyTest>::new_interpreter_test_interpreter_load_named_property_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLoadNamedPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_NAMED_PROPERTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLoadNamedPropertyTestVtable {
        destroy: InterpreterTestInterpreterLoadNamedPropertyTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLoadNamedPropertyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLoadNamedPropertyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLoadKeyedPropertyTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLoadKeyedPropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
            )
        );
        rt::local!(
            feedback_spec =
                FeedbackVectorSpec::construct(TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone))
        );
        let slot = FeedbackVectorSpec::add_keyed_load_ic_slot(feedback_spec);
        let metadata = FeedbackMetadata::make::<Isolate, Factory>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            feedback_spec,
        );
        let key = AstValueFactory::get_one_byte_string_str(ast_factory, c"key".as_ptr());
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                1,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_keyed_property(
            BytecodeArrayBuilder::load_literal_ast_raw_string(builder, key),
            BytecodeArrayBuilder::receiver(builder),
            get_index(slot),
        ));
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                bytecode_array,
                MaybeHandle::<FeedbackMetadata>::from_handle::<FeedbackMetadata>(metadata),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableWithReceiver);
        InterpreterTester::get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>(&raw mut callable, tester);
        let object = DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(c"({ key : 123 })".as_ptr()));
        // Test IC miss.
        let mut return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableWithReceiver::call(
                &raw mut callable,
                DirectHandle::<Object>::from_direct_handle_js_any(object),
            )
            .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(123),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(123)");
        // Test transition to monomorphic IC.
        return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableWithReceiver::call(
                &raw mut callable,
                DirectHandle::<Object>::from_direct_handle_js_any(object),
            )
            .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(123),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(123)");
        // Test transition to megamorphic IC.
        let object3 =
            DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(c"({ key : 789, val2 : 123 })".as_ptr()));
        return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableWithReceiver::call(
                &raw mut callable,
                DirectHandle::<Object>::from_direct_handle_js_any(object3),
            )
            .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(789),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(789)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOAD_KEYED_PROPERTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_load_keyed_property_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOAD_KEYED_PROPERTY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLoadKeyedProperty".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1094)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1094), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1094), UniquePtrInterpreterTestInterpreterLoadKeyedPropertyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLoadKeyedPropertyTest>, UniquePtrInterpreterTestInterpreterLoadKeyedPropertyTest>(TestFactoryImpl::<InterpreterTestInterpreterLoadKeyedPropertyTest>::new_interpreter_test_interpreter_load_keyed_property_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLoadKeyedPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOAD_KEYED_PROPERTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLoadKeyedPropertyTestVtable {
        destroy: InterpreterTestInterpreterLoadKeyedPropertyTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLoadKeyedPropertyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLoadKeyedPropertyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterSetNamedPropertyTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterSetNamedPropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
            )
        );
        rt::local!(
            feedback_spec =
                FeedbackVectorSpec::construct(TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone))
        );
        let slot = FeedbackVectorSpec::add_store_ic_slot(feedback_spec, LanguageMode::Strict);
        let metadata = FeedbackMetadata::make::<Isolate, Factory>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            feedback_spec,
        );
        let name = AstValueFactory::get_one_byte_string_str(ast_factory, c"val".as_ptr());
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                0,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::set_named_property_ast_raw_string(
            BytecodeArrayBuilder::load_literal(builder, Smi::from_int(999)),
            BytecodeArrayBuilder::receiver(builder),
            name,
            get_index(slot),
            LanguageMode::Strict,
        ));
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                bytecode_array,
                MaybeHandle::<FeedbackMetadata>::from_handle::<FeedbackMetadata>(metadata),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableWithReceiver);
        InterpreterTester::get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>(&raw mut callable, tester);
        let object = DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(c"({ val : 123 })".as_ptr()));
        // Test IC miss.
        let mut result = DirectHandle::<Object>::new();
        InterpreterCallableWithReceiver::call(
            &raw mut callable,
            DirectHandle::<Object>::from_direct_handle_js_any(object),
        )
        .to_handle_checked();
        check!(
            Runtime::get_object_property(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                object,
                DirectHandle::<Object>::from_handle_internalized_string(AstRawString::string(name)),
                DirectHandle::<JSAny>::new(),
                std::ptr::null_mut::<bool>()
            )
            .to_handle(&raw mut result),
            c"Runtime::GetObjectProperty(i_isolate(), object, name->string()) .ToHandle(&result)"
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()),
            Smi::from_int(999),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*result) == Smi::FromInt(999)");
        // Test transition to monomorphic IC.
        InterpreterCallableWithReceiver::call(
            &raw mut callable,
            DirectHandle::<Object>::from_direct_handle_js_any(object),
        )
        .to_handle_checked();
        check!(
            Runtime::get_object_property(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                object,
                DirectHandle::<Object>::from_handle_internalized_string(AstRawString::string(name)),
                DirectHandle::<JSAny>::new(),
                std::ptr::null_mut::<bool>()
            )
            .to_handle(&raw mut result),
            c"Runtime::GetObjectProperty(i_isolate(), object, name->string()) .ToHandle(&result)"
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()),
            Smi::from_int(999),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*result) == Smi::FromInt(999)");
        // Test transition to polymorphic IC.
        let object2 =
            DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(c"({ val : 456, other : 123 })".as_ptr()));
        InterpreterCallableWithReceiver::call(
            &raw mut callable,
            DirectHandle::<Object>::from_direct_handle_js_any(object2),
        )
        .to_handle_checked();
        check!(
            Runtime::get_object_property(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                object2,
                DirectHandle::<Object>::from_handle_internalized_string(AstRawString::string(name)),
                DirectHandle::<JSAny>::new(),
                std::ptr::null_mut::<bool>()
            )
            .to_handle(&raw mut result),
            c"Runtime::GetObjectProperty(i_isolate(), object2, name->string()) .ToHandle(&result)"
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()),
            Smi::from_int(999),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*result) == Smi::FromInt(999)");
        // Test transition to megamorphic IC.
        let object3 =
            DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(c"({ val : 789, val2 : 123 })".as_ptr()));
        InterpreterCallableWithReceiver::call(
            &raw mut callable,
            DirectHandle::<Object>::from_direct_handle_js_any(object3),
        )
        .to_handle_checked();
        let object4 =
            DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(c"({ val : 789, val3 : 123 })".as_ptr()));
        InterpreterCallableWithReceiver::call(
            &raw mut callable,
            DirectHandle::<Object>::from_direct_handle_js_any(object4),
        )
        .to_handle_checked();
        let object5 =
            DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(c"({ val : 789, val4 : 123 })".as_ptr()));
        InterpreterCallableWithReceiver::call(
            &raw mut callable,
            DirectHandle::<Object>::from_direct_handle_js_any(object5),
        )
        .to_handle_checked();
        check!(
            Runtime::get_object_property(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                object5,
                DirectHandle::<Object>::from_handle_internalized_string(AstRawString::string(name)),
                DirectHandle::<JSAny>::new(),
                std::ptr::null_mut::<bool>()
            )
            .to_handle(&raw mut result),
            c"Runtime::GetObjectProperty(i_isolate(), object5, name->string()) .ToHandle(&result)"
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()),
            Smi::from_int(999),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*result) == Smi::FromInt(999)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_SET_NAMED_PROPERTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_set_named_property_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_SET_NAMED_PROPERTY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterSetNamedProperty".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1133)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1133), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1133), UniquePtrInterpreterTestInterpreterSetNamedPropertyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterSetNamedPropertyTest>, UniquePtrInterpreterTestInterpreterSetNamedPropertyTest>(TestFactoryImpl::<InterpreterTestInterpreterSetNamedPropertyTest>::new_interpreter_test_interpreter_set_named_property_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterSetNamedPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_SET_NAMED_PROPERTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterSetNamedPropertyTestVtable {
        destroy: InterpreterTestInterpreterSetNamedPropertyTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterSetNamedPropertyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterSetNamedPropertyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterSetKeyedPropertyTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterSetKeyedPropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
            )
        );
        rt::local!(
            feedback_spec =
                FeedbackVectorSpec::construct(TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone))
        );
        let slot = FeedbackVectorSpec::add_keyed_store_ic_slot(feedback_spec, LanguageMode::Sloppy);
        let metadata = FeedbackMetadata::make::<Isolate, Factory>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            feedback_spec,
        );
        let name = AstValueFactory::get_one_byte_string_str(ast_factory, c"val".as_ptr());
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                1,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::set_keyed_property(
            BytecodeArrayBuilder::load_literal(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_literal_ast_raw_string(builder, name),
                    Register::new(0),
                ),
                Smi::from_int(999),
            ),
            BytecodeArrayBuilder::receiver(builder),
            Register::new(0),
            get_index(slot),
            LanguageMode::Sloppy,
        ));
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        rt::object!(
            tester = InterpreterTester::construct_with_bytecode(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                bytecode_array,
                MaybeHandle::<FeedbackMetadata>::from_handle::<FeedbackMetadata>(metadata),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableWithReceiver);
        InterpreterTester::get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>(&raw mut callable, tester);
        let object = DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(c"({ val : 123 })".as_ptr()));
        // Test IC miss.
        let mut result = DirectHandle::<Object>::new();
        InterpreterCallableWithReceiver::call(
            &raw mut callable,
            DirectHandle::<Object>::from_direct_handle_js_any(object),
        )
        .to_handle_checked();
        check!(
            Runtime::get_object_property(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                object,
                DirectHandle::<Object>::from_handle_internalized_string(AstRawString::string(name)),
                DirectHandle::<JSAny>::new(),
                std::ptr::null_mut::<bool>()
            )
            .to_handle(&raw mut result),
            c"Runtime::GetObjectProperty(i_isolate(), object, name->string()) .ToHandle(&result)"
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()),
            Smi::from_int(999),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*result) == Smi::FromInt(999)");
        // Test transition to monomorphic IC.
        InterpreterCallableWithReceiver::call(
            &raw mut callable,
            DirectHandle::<Object>::from_direct_handle_js_any(object),
        )
        .to_handle_checked();
        check!(
            Runtime::get_object_property(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                object,
                DirectHandle::<Object>::from_handle_internalized_string(AstRawString::string(name)),
                DirectHandle::<JSAny>::new(),
                std::ptr::null_mut::<bool>()
            )
            .to_handle(&raw mut result),
            c"Runtime::GetObjectProperty(i_isolate(), object, name->string()) .ToHandle(&result)"
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()),
            Smi::from_int(999),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*result) == Smi::FromInt(999)");
        // Test transition to megamorphic IC.
        let object2 =
            DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(c"({ val : 456, other : 123 })".as_ptr()));
        InterpreterCallableWithReceiver::call(
            &raw mut callable,
            DirectHandle::<Object>::from_direct_handle_js_any(object2),
        )
        .to_handle_checked();
        check!(
            Runtime::get_object_property(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                object2,
                DirectHandle::<Object>::from_handle_internalized_string(AstRawString::string(name)),
                DirectHandle::<JSAny>::new(),
                std::ptr::null_mut::<bool>()
            )
            .to_handle(&raw mut result),
            c"Runtime::GetObjectProperty(i_isolate(), object2, name->string()) .ToHandle(&result)"
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()),
            Smi::from_int(999),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*result) == Smi::FromInt(999)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_SET_KEYED_PROPERTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_set_keyed_property_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_SET_KEYED_PROPERTY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterSetKeyedProperty".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1193)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1193), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1193), UniquePtrInterpreterTestInterpreterSetKeyedPropertyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterSetKeyedPropertyTest>, UniquePtrInterpreterTestInterpreterSetKeyedPropertyTest>(TestFactoryImpl::<InterpreterTestInterpreterSetKeyedPropertyTest>::new_interpreter_test_interpreter_set_keyed_property_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterSetKeyedPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_SET_KEYED_PROPERTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterSetKeyedPropertyTestVtable {
        destroy: InterpreterTestInterpreterSetKeyedPropertyTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterSetKeyedPropertyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterSetKeyedPropertyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCallTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        rt::local!(
            feedback_spec =
                FeedbackVectorSpec::construct(TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone))
        );
        let slot = FeedbackVectorSpec::add_load_ic_slot(feedback_spec);
        let call_slot = FeedbackVectorSpec::add_call_ic_slot(feedback_spec);
        let metadata = FeedbackMetadata::make::<Isolate, Factory>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            feedback_spec,
        );
        let slot_index = get_index(slot);
        let call_slot_index = get_index(call_slot);
        // Check with no args.
        {
            rt::object!(
                ast_factory = AstValueFactory::construct(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                    HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                )
            );
            let name = AstValueFactory::get_one_byte_string_str(ast_factory, c"func".as_ptr());
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    1,
                    1,
                    feedback_spec,
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            let reg = BytecodeRegisterAllocator::new_register(BytecodeArrayBuilder::register_allocator_mut(builder));
            let args =
                BytecodeRegisterAllocator::new_register_list(BytecodeArrayBuilder::register_allocator_mut(builder), 1);
            BytecodeArrayBuilder::move_register(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_named_property(
                        builder,
                        BytecodeArrayBuilder::receiver(builder),
                        name,
                        slot_index,
                    ),
                    reg,
                ),
                BytecodeArrayBuilder::receiver(builder),
                args.index(0),
            );
            BytecodeArrayBuilder::call_property(builder, reg, args, call_slot_index);
            BytecodeArrayBuilder::return_(builder);
            AstValueFactory::internalize::<Isolate, Factory>(
                ast_factory,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                builder,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            rt::object!(
                tester = InterpreterTester::construct_with_bytecode(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    bytecode_array,
                    MaybeHandle::<FeedbackMetadata>::from_handle::<FeedbackMetadata>(metadata),
                    FUNCTION_NAME.p() as *const i8
                )
            );
            let mut callable = rt::room!(InterpreterCallableWithReceiver);
            InterpreterTester::get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>(
                &raw mut callable,
                tester,
            );
            let object = DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(
                c"new (function Obj() { this.func = function() { return 0x265; }})()".as_ptr(),
            ));
            let return_val = DirectHandle::<Object>::from_handle(
                InterpreterCallableWithReceiver::call(
                    &raw mut callable,
                    DirectHandle::<Object>::from_direct_handle_js_any(object),
                )
                .to_handle_checked(),
            );
            let _cmp = cmp_eq_impl_smi_smi(
                cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
                Smi::from_int(0x265),
            );
            rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(0x265)");
        }
        // Check that receiver is passed properly.
        {
            rt::object!(
                ast_factory = AstValueFactory::construct(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                    HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                )
            );
            let name = AstValueFactory::get_one_byte_string_str(ast_factory, c"func".as_ptr());
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    1,
                    1,
                    feedback_spec,
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            let reg = BytecodeRegisterAllocator::new_register(BytecodeArrayBuilder::register_allocator_mut(builder));
            let args =
                BytecodeRegisterAllocator::new_register_list(BytecodeArrayBuilder::register_allocator_mut(builder), 1);
            BytecodeArrayBuilder::move_register(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_named_property(
                        builder,
                        BytecodeArrayBuilder::receiver(builder),
                        name,
                        slot_index,
                    ),
                    reg,
                ),
                BytecodeArrayBuilder::receiver(builder),
                args.index(0),
            );
            BytecodeArrayBuilder::call_property(builder, reg, args, call_slot_index);
            BytecodeArrayBuilder::return_(builder);
            AstValueFactory::internalize::<Isolate, Factory>(
                ast_factory,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                builder,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            rt::object!(
                tester = InterpreterTester::construct_with_bytecode(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    bytecode_array,
                    MaybeHandle::<FeedbackMetadata>::from_handle::<FeedbackMetadata>(metadata),
                    FUNCTION_NAME.p() as *const i8
                )
            );
            let mut callable = rt::room!(InterpreterCallableWithReceiver);
            InterpreterTester::get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>(
                &raw mut callable,
                tester,
            );
            let object = DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(
                c"new (function Obj() {  this.val = 1234;  this.func = function() { return this.val; };})()".as_ptr(),
            ));
            let return_val = DirectHandle::<Object>::from_handle(
                InterpreterCallableWithReceiver::call(
                    &raw mut callable,
                    DirectHandle::<Object>::from_direct_handle_js_any(object),
                )
                .to_handle_checked(),
            );
            let _cmp = cmp_eq_impl_smi_smi(
                cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
                Smi::from_int(1234),
            );
            rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(1234)");
        }
        // Check with two parameters (+ receiver).
        {
            rt::object!(
                ast_factory = AstValueFactory::construct(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                    HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                )
            );
            let name = AstValueFactory::get_one_byte_string_str(ast_factory, c"func".as_ptr());
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    1,
                    4,
                    feedback_spec,
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            let reg = BytecodeRegisterAllocator::new_register(BytecodeArrayBuilder::register_allocator_mut(builder));
            let args =
                BytecodeRegisterAllocator::new_register_list(BytecodeArrayBuilder::register_allocator_mut(builder), 3);
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_literal(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_literal(
                            BytecodeArrayBuilder::store_accumulator_in_register(
                                BytecodeArrayBuilder::load_accumulator_with_register(
                                    BytecodeArrayBuilder::store_accumulator_in_register(
                                        BytecodeArrayBuilder::load_named_property(
                                            builder,
                                            BytecodeArrayBuilder::receiver(builder),
                                            name,
                                            slot_index,
                                        ),
                                        reg,
                                    ),
                                    BytecodeArrayBuilder::receiver(builder),
                                ),
                                args.index(0),
                            ),
                            Smi::from_int(51),
                        ),
                        args.index(1),
                    ),
                    Smi::from_int(11),
                ),
                args.index(2),
            );
            BytecodeArrayBuilder::call_property(builder, reg, args, call_slot_index);
            BytecodeArrayBuilder::return_(builder);
            AstValueFactory::internalize::<Isolate, Factory>(
                ast_factory,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                builder,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            rt::object!(
                tester = InterpreterTester::construct_with_bytecode(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    bytecode_array,
                    MaybeHandle::<FeedbackMetadata>::from_handle::<FeedbackMetadata>(metadata),
                    FUNCTION_NAME.p() as *const i8
                )
            );
            let mut callable = rt::room!(InterpreterCallableWithReceiver);
            InterpreterTester::get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>(
                &raw mut callable,
                tester,
            );
            let object = DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(
                c"new (function Obj() {   this.func = function(a, b) { return a - b; }})()".as_ptr(),
            ));
            let return_val = DirectHandle::<Object>::from_handle(
                InterpreterCallableWithReceiver::call(
                    &raw mut callable,
                    DirectHandle::<Object>::from_direct_handle_js_any(object),
                )
                .to_handle_checked(),
            );
            check!(
                Object::same_value(return_val.deref_object(), TaggedObject::from_tagged_impl(Smi::from_int(40).base)),
                c"Object::SameValue(*return_val, Smi::FromInt(40))"
            );
        }
        // Check with 10 parameters (+ receiver).
        {
            rt::object!(
                ast_factory = AstValueFactory::construct(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                    HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                )
            );
            let name = AstValueFactory::get_one_byte_string_str(ast_factory, c"func".as_ptr());
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    1,
                    12,
                    feedback_spec,
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            let reg = BytecodeRegisterAllocator::new_register(BytecodeArrayBuilder::register_allocator_mut(builder));
            let args =
                BytecodeRegisterAllocator::new_register_list(BytecodeArrayBuilder::register_allocator_mut(builder), 11);
            BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_ast_raw_string(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_ast_raw_string(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_ast_raw_string(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_ast_raw_string(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_ast_raw_string(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_ast_raw_string(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_ast_raw_string(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_ast_raw_string(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_ast_raw_string(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_ast_raw_string(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_accumulator_with_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_named_property(builder, BytecodeArrayBuilder::receiver(builder), name, slot_index), reg), BytecodeArrayBuilder::receiver(builder)), args.index(0)), AstValueFactory::get_one_byte_string_str(ast_factory, c"a".as_ptr())), args.index(1)), AstValueFactory::get_one_byte_string_str(ast_factory, c"b".as_ptr())), args.index(2)), AstValueFactory::get_one_byte_string_str(ast_factory, c"c".as_ptr())), args.index(3)), AstValueFactory::get_one_byte_string_str(ast_factory, c"d".as_ptr())), args.index(4)), AstValueFactory::get_one_byte_string_str(ast_factory, c"e".as_ptr())), args.index(5)), AstValueFactory::get_one_byte_string_str(ast_factory, c"f".as_ptr())), args.index(6)), AstValueFactory::get_one_byte_string_str(ast_factory, c"g".as_ptr())), args.index(7)), AstValueFactory::get_one_byte_string_str(ast_factory, c"h".as_ptr())), args.index(8)), AstValueFactory::get_one_byte_string_str(ast_factory, c"i".as_ptr())), args.index(9)), AstValueFactory::get_one_byte_string_str(ast_factory, c"j".as_ptr())), args.index(10));
            BytecodeArrayBuilder::call_property(builder, reg, args, call_slot_index);
            BytecodeArrayBuilder::return_(builder);
            AstValueFactory::internalize::<Isolate, Factory>(
                ast_factory,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                builder,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            rt::object!(
                tester = InterpreterTester::construct_with_bytecode(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    bytecode_array,
                    MaybeHandle::<FeedbackMetadata>::from_handle::<FeedbackMetadata>(metadata),
                    FUNCTION_NAME.p() as *const i8
                )
            );
            let mut callable = rt::room!(InterpreterCallableWithReceiver);
            InterpreterTester::get_callable_with_receiver::<InterpreterCallableWithReceiver, 0>(
                &raw mut callable,
                tester,
            );
            let object = DirectHandle::<JSAny>::from_handle(InterpreterTester::new_object(c"new (function Obj() {   this.prefix = \"prefix_\";  this.func = function(a, b, c, d, e, f, g, h, i, j) {      return this.prefix + a + b + c + d + e + f + g + h + i + j;  }})()".as_ptr()));
            let return_val = DirectHandle::<Object>::from_handle(
                InterpreterCallableWithReceiver::call(
                    &raw mut callable,
                    DirectHandle::<Object>::from_direct_handle_js_any(object),
                )
                .to_handle_checked(),
            );
            let expected = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                c"prefix_abcdefghij".as_ptr(),
                AllocationType::Young,
            ));
            check!(
                String::equals(
                    cast::<TaggedObject, Tagged<String>, String, Object>(return_val.deref_object()).arrow(),
                    expected.deref()
                ),
                c"i::Cast<i::String>(*return_val)->Equals(*expected)"
            );
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_call_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CALL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1241,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                1241,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                1241,
            ),
            UniquePtrInterpreterTestInterpreterCallTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterCallTest>,
                    UniquePtrInterpreterTestInterpreterCallTest,
                >(
                    TestFactoryImpl::<InterpreterTestInterpreterCallTest>::new_interpreter_test_interpreter_call_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterTestInterpreterCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_CALL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterCallTestVtable {
        destroy: InterpreterTestInterpreterCallTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn set_register(
    builder: *mut BytecodeArrayBuilder,
    reg: Register,
    value: i32,
    scratch: Register,
) -> *mut BytecodeArrayBuilder {
    BytecodeArrayBuilder::load_accumulator_with_register(
        BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeArrayBuilder::load_literal(
                BytecodeArrayBuilder::store_accumulator_in_register(builder, scratch),
                Smi::from_int(value),
            ),
            reg,
        ),
        scratch,
    )
}

pub unsafe fn increment_register(
    builder: *mut BytecodeArrayBuilder,
    reg: Register,
    value: i32,
    scratch: Register,
) -> *mut BytecodeArrayBuilder {
    BytecodeArrayBuilder::load_accumulator_with_register(
        BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeArrayBuilder::binary_operation(
                BytecodeArrayBuilder::load_literal(
                    BytecodeArrayBuilder::store_accumulator_in_register(builder, scratch),
                    Smi::from_int(value),
                ),
                TokenValue::Add,
                reg,
                FEEDBACK_IS_EMBEDDED,
            ),
            reg,
        ),
        scratch,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterJumpsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterJumpsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            feedback_spec =
                FeedbackVectorSpec::construct(TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone))
        );
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                2,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let slot2 = FeedbackVectorSpec::add_jump_loop_slot(feedback_spec);
        let metadata = FeedbackMetadata::make::<Isolate, Factory>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            feedback_spec,
        );
        let reg = Register::new(0);
        let scratch = Register::new(1);
        let mut loop_header = BytecodeLoopHeader::new();
        let mut label = rt::room!([BytecodeLabel; 2]);
        rt::construct_array(&raw mut label as *mut BytecodeLabel, rt::len(&raw const label), |e_1| {
            *e_1 = BytecodeLabel::new()
        });
        BytecodeArrayBuilder::jump(
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_literal(builder, Smi::zero()),
                reg,
            ),
            &raw mut label[0],
        );
        BytecodeArrayBuilder::bind_bytecode_loop_header(
            BytecodeArrayBuilder::bind(set_register(builder, reg, 1024, scratch), &raw mut label[0]),
            &raw mut loop_header,
        );
        BytecodeArrayBuilder::jump(increment_register(builder, reg, 1, scratch), &raw mut label[1]);
        BytecodeArrayBuilder::jump_loop(
            set_register(builder, reg, 2048, scratch),
            &raw mut loop_header,
            0,
            0,
            slot2.to_int(),
        );
        BytecodeArrayBuilder::bind(set_register(builder, reg, 4096, scratch), &raw mut label[1]);
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_accumulator_with_register(
            increment_register(builder, reg, 2, scratch),
            reg,
        ));
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let return_value = InterpreterTest::run_bytecode(
            this as *mut InterpreterTest,
            bytecode_array,
            MaybeHandle::<FeedbackMetadata>::from_handle::<FeedbackMetadata>(metadata),
        );
        check_eq!(Smi::to_int(return_value.deref_object()), 3, c"Smi::ToInt(*return_value) == 3");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_JUMPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_jumps_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_JUMPS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterJumps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1426,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                1426,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                1426,
            ),
            UniquePtrInterpreterTestInterpreterJumpsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterJumpsTest>,
                    UniquePtrInterpreterTestInterpreterJumpsTest,
                >(
                    TestFactoryImpl::<InterpreterTestInterpreterJumpsTest>::new_interpreter_test_interpreter_jumps_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterTestInterpreterJumpsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_JUMPS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterJumpsTestVtable {
        destroy: InterpreterTestInterpreterJumpsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterJumpsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterJumpsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConditionalJumpsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterConditionalJumpsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                2,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let reg = Register::new(0);
        let scratch = Register::new(1);
        let mut label = rt::room!([BytecodeLabel; 2]);
        rt::construct_array(&raw mut label as *mut BytecodeLabel, rt::len(&raw const label), |e_1| {
            *e_1 = BytecodeLabel::new()
        });
        let mut done = BytecodeLabel::new();
        let mut done1 = BytecodeLabel::new();
        BytecodeArrayBuilder::jump_if_false(
            BytecodeArrayBuilder::load_false(BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_literal(builder, Smi::zero()),
                reg,
            )),
            ToBooleanMode::AlreadyBoolean,
            &raw mut label[0],
        );
        BytecodeArrayBuilder::jump_if_false(
            BytecodeArrayBuilder::load_true(BytecodeArrayBuilder::bind(
                increment_register(builder, reg, 1024, scratch),
                &raw mut label[0],
            )),
            ToBooleanMode::AlreadyBoolean,
            &raw mut done,
        );
        BytecodeArrayBuilder::jump_if_true(
            BytecodeArrayBuilder::load_true(increment_register(builder, reg, 1, scratch)),
            ToBooleanMode::AlreadyBoolean,
            &raw mut label[1],
        );
        BytecodeArrayBuilder::bind(increment_register(builder, reg, 2048, scratch), &raw mut label[1]);
        BytecodeArrayBuilder::jump_if_true(
            BytecodeArrayBuilder::load_false(increment_register(builder, reg, 2, scratch)),
            ToBooleanMode::AlreadyBoolean,
            &raw mut done1,
        );
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::bind(
            BytecodeArrayBuilder::bind(
                BytecodeArrayBuilder::load_accumulator_with_register(increment_register(builder, reg, 4, scratch), reg),
                &raw mut done,
            ),
            &raw mut done1,
        ));
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let return_value = InterpreterTest::run_bytecode(
            this as *mut InterpreterTest,
            bytecode_array,
            MaybeHandle::<FeedbackMetadata>::new(),
        );
        check_eq!(Smi::to_int(return_value.deref_object()), 7, c"Smi::ToInt(*return_value) == 7");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONDITIONAL_JUMPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_conditional_jumps_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONDITIONAL_JUMPS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterConditionalJumps".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1456)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1456), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1456), UniquePtrInterpreterTestInterpreterConditionalJumpsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterConditionalJumpsTest>, UniquePtrInterpreterTestInterpreterConditionalJumpsTest>(TestFactoryImpl::<InterpreterTestInterpreterConditionalJumpsTest>::new_interpreter_test_interpreter_conditional_jumps_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterConditionalJumpsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_CONDITIONAL_JUMPS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterConditionalJumpsTestVtable {
        destroy: InterpreterTestInterpreterConditionalJumpsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterConditionalJumpsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterConditionalJumpsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConditionalJumps2Test {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterConditionalJumps2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // TODO(oth): Add tests for all conditional jumps near and far.

        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                2,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let reg = Register::new(0);
        let scratch = Register::new(1);
        let mut label = rt::room!([BytecodeLabel; 2]);
        rt::construct_array(&raw mut label as *mut BytecodeLabel, rt::len(&raw const label), |e_1| {
            *e_1 = BytecodeLabel::new()
        });
        let mut done = BytecodeLabel::new();
        let mut done1 = BytecodeLabel::new();
        BytecodeArrayBuilder::jump_if_false(
            BytecodeArrayBuilder::load_false(BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_literal(builder, Smi::zero()),
                reg,
            )),
            ToBooleanMode::AlreadyBoolean,
            &raw mut label[0],
        );
        BytecodeArrayBuilder::jump_if_false(
            BytecodeArrayBuilder::load_true(BytecodeArrayBuilder::bind(
                increment_register(builder, reg, 1024, scratch),
                &raw mut label[0],
            )),
            ToBooleanMode::AlreadyBoolean,
            &raw mut done,
        );
        BytecodeArrayBuilder::jump_if_true(
            BytecodeArrayBuilder::load_true(increment_register(builder, reg, 1, scratch)),
            ToBooleanMode::AlreadyBoolean,
            &raw mut label[1],
        );
        BytecodeArrayBuilder::bind(increment_register(builder, reg, 2048, scratch), &raw mut label[1]);
        BytecodeArrayBuilder::jump_if_true(
            BytecodeArrayBuilder::load_false(increment_register(builder, reg, 2, scratch)),
            ToBooleanMode::AlreadyBoolean,
            &raw mut done1,
        );
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::bind(
            BytecodeArrayBuilder::bind(
                BytecodeArrayBuilder::load_accumulator_with_register(increment_register(builder, reg, 4, scratch), reg),
                &raw mut done,
            ),
            &raw mut done1,
        ));
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let return_value = InterpreterTest::run_bytecode(
            this as *mut InterpreterTest,
            bytecode_array,
            MaybeHandle::<FeedbackMetadata>::new(),
        );
        check_eq!(Smi::to_int(return_value.deref_object()), 7, c"Smi::ToInt(*return_value) == 7");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONDITIONAL_JUMPS2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_conditional_jumps2_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONDITIONAL_JUMPS2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterConditionalJumps2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1489)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1489), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1489), UniquePtrInterpreterTestInterpreterConditionalJumps2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterConditionalJumps2Test>, UniquePtrInterpreterTestInterpreterConditionalJumps2Test>(TestFactoryImpl::<InterpreterTestInterpreterConditionalJumps2Test>::new_interpreter_test_interpreter_conditional_jumps2_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterConditionalJumps2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_CONDITIONAL_JUMPS2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterConditionalJumps2TestVtable {
        destroy: InterpreterTestInterpreterConditionalJumps2Test::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterConditionalJumps2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterConditionalJumps2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterJumpConstantWith16BitOperandTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterJumpConstantWith16BitOperandTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
            )
        );
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                257,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let reg = Register::new(0);
        let scratch = Register::new(256);
        let mut done = BytecodeLabel::new();
        let mut fake = BytecodeLabel::new();
        BytecodeArrayBuilder::load_literal(builder, Smi::zero());
        BytecodeArrayBuilder::store_accumulator_in_register(builder, reg);
        // Conditional jump to the fake label, to force both basic blocks to be live.
        BytecodeArrayBuilder::jump_if_true(builder, ToBooleanMode::ConvertToBoolean, &raw mut fake);
        // Consume all 8-bit operands
        let mut i: i32 = 1;
        while i <= 256 {
            BytecodeArrayBuilder::load_literal_f64(builder, i as f64 + 0.5);
            BytecodeArrayBuilder::binary_operation(builder, TokenValue::Add, reg, FEEDBACK_IS_EMBEDDED);
            BytecodeArrayBuilder::store_accumulator_in_register(builder, reg);
            i += 1;
        }
        BytecodeArrayBuilder::jump(builder, &raw mut done);
        // Emit more than 16-bit immediate operands worth of code to jump over.
        BytecodeArrayBuilder::bind(builder, &raw mut fake);
        for _ in 0..6600i32 {
            BytecodeArrayBuilder::load_literal(builder, Smi::zero()); // 1-byte
            BytecodeArrayBuilder::binary_operation(builder, TokenValue::Add, scratch, FEEDBACK_IS_EMBEDDED); // 4-bytes
            BytecodeArrayBuilder::store_accumulator_in_register(builder, scratch); // 4-bytes
            BytecodeArrayBuilder::move_register(builder, scratch, reg); // 6-bytes
        }
        BytecodeArrayBuilder::bind(builder, &raw mut done);
        BytecodeArrayBuilder::load_accumulator_with_register(builder, reg);
        BytecodeArrayBuilder::return_(builder);
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        {
            rt::object!(iterator = BytecodeArrayIterator::construct(bytecode_array, 0));
            let mut found_16bit_constant_jump = false;
            while !BytecodeArrayIterator::done(iterator) {
                if matches!(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::JumpConstant)
                    && BytecodeArrayIterator::current_operand_scale(iterator) == operand_scale::DOUBLE
                {
                    found_16bit_constant_jump = true;
                    break;
                }
                BytecodeArrayIterator::advance(iterator);
            }
            check!(found_16bit_constant_jump, c"found_16bit_constant_jump");
        }
        let return_value = InterpreterTest::run_bytecode(
            this as *mut InterpreterTest,
            bytecode_array,
            MaybeHandle::<FeedbackMetadata>::new(),
        );
        let _cmp = cmp_eq_impl_f64(
            HeapNumber::value(
                cast::<DirectHandle<Object>, DirectHandle<HeapNumber>, HeapNumber, Object>(return_value)
                    .arrow()
                    .arrow()
                    .arrow(),
            ),
            256.0 / 2.0 * (1.5 + 256.5),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<HeapNumber>(return_value)->value() == 256.0 / 2 * (1.5 + 256.5)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_JUMP_CONSTANT_WITH16_BIT_OPERAND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_jump_constant_with16_bit_operand_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_JUMP_CONSTANT_WITH16_BIT_OPERAND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterJumpConstantWith16BitOperand".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1524)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1524), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1524), UniquePtrInterpreterTestInterpreterJumpConstantWith16BitOperandTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterJumpConstantWith16BitOperandTest>, UniquePtrInterpreterTestInterpreterJumpConstantWith16BitOperandTest>(TestFactoryImpl::<InterpreterTestInterpreterJumpConstantWith16BitOperandTest>::new_interpreter_test_interpreter_jump_constant_with16_bit_operand_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterJumpConstantWith16BitOperandTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_JUMP_CONSTANT_WITH16_BIT_OPERAND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterJumpConstantWith16BitOperandTestVtable {
        destroy: InterpreterTestInterpreterJumpConstantWith16BitOperandTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterJumpConstantWith16BitOperandTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterJumpConstantWith16BitOperandTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterJumpWith32BitOperandTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterJumpWith32BitOperandTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
            )
        );
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                1,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let reg = Register::new(0);
        let mut done = BytecodeLabel::new();
        BytecodeArrayBuilder::load_literal(builder, Smi::zero());
        BytecodeArrayBuilder::store_accumulator_in_register(builder, reg);
        // Consume all 16-bit constant pool entries. Make sure to use doubles so that
        // the jump can't reuse an integer.
        let mut i: i32 = 1;
        while i <= 65536 {
            BytecodeArrayBuilder::load_literal_f64(builder, i as f64 + 0.5);
            i += 1;
        }
        BytecodeArrayBuilder::jump(builder, &raw mut done);
        BytecodeArrayBuilder::load_literal(builder, Smi::zero());
        BytecodeArrayBuilder::bind(builder, &raw mut done);
        BytecodeArrayBuilder::return_(builder);
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        {
            rt::object!(iterator = BytecodeArrayIterator::construct(bytecode_array, 0));
            let mut found_32bit_jump = false;
            while !BytecodeArrayIterator::done(iterator) {
                if matches!(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::Jump)
                    && BytecodeArrayIterator::current_operand_scale(iterator) == operand_scale::QUADRUPLE
                {
                    found_32bit_jump = true;
                    break;
                }
                BytecodeArrayIterator::advance(iterator);
            }
            check!(found_32bit_jump, c"found_32bit_jump");
        }
        let return_value = InterpreterTest::run_bytecode(
            this as *mut InterpreterTest,
            bytecode_array,
            MaybeHandle::<FeedbackMetadata>::new(),
        );
        let _cmp = cmp_eq_impl_f64(
            HeapNumber::value(
                cast::<DirectHandle<Object>, DirectHandle<HeapNumber>, HeapNumber, Object>(return_value)
                    .arrow()
                    .arrow()
                    .arrow(),
            ),
            65536.5,
        );
        rt::check!(_cmp, v8_fatal, c"Cast<HeapNumber>(return_value)->value() == 65536.5");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_JUMP_WITH32_BIT_OPERAND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_jump_with32_bit_operand_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_JUMP_WITH32_BIT_OPERAND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterJumpWith32BitOperand".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1578)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1578), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1578), UniquePtrInterpreterTestInterpreterJumpWith32BitOperandTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterJumpWith32BitOperandTest>, UniquePtrInterpreterTestInterpreterJumpWith32BitOperandTest>(TestFactoryImpl::<InterpreterTestInterpreterJumpWith32BitOperandTest>::new_interpreter_test_interpreter_jump_with32_bit_operand_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterJumpWith32BitOperandTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_JUMP_WITH32_BIT_OPERAND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterJumpWith32BitOperandTestVtable {
        destroy: InterpreterTestInterpreterJumpWith32BitOperandTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterJumpWith32BitOperandTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterJumpWith32BitOperandTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

pub unsafe fn compare_c_str(op: TokenValue, lhs: *const i8, rhs: *const i8, types_differed: bool) -> bool {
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

pub unsafe fn compare_c_string(op: TokenValue, lhs: *mut string, rhs: *mut string, types_differed: bool) -> bool {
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

impl InterpreterTestInterpreterSmiComparisonsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // NB Constants cover 31-bit space.
        let mut inputs: [i32; 14] =
            [MIN_INT / 2, MIN_INT / 4, -108733832, -999, -42, -2, -1, 0, 1, 2, 42, 12345678, MAX_INT / 4, MAX_INT / 2];
        let mut c: usize = 0;
        while c < rt::len(COMPARISON_TYPES.p()) {
            let comparison = *(COMPARISON_TYPES.p() as *const TokenValue).add(c);
            let mut i: usize = 0;
            while i < arraysize!(inputs) {
                let mut j: usize = 0;
                while j < arraysize!(inputs) {
                    {
                        rt::local!(
                            feedback_spec = FeedbackVectorSpec::construct(TestWithIsolateAndZone::zone(
                                this as *mut TestWithIsolateAndZone
                            ))
                        );
                        rt::object!(
                            builder = BytecodeArrayBuilder::construct_with_zone(
                                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                                1,
                                1,
                                feedback_spec,
                                RecordingMode::RECORD_SOURCE_POSITIONS
                            )
                        );
                        let r0 = Register::new(0);
                        BytecodeArrayBuilder::load_literal(
                            BytecodeArrayBuilder::store_accumulator_in_register(
                                BytecodeArrayBuilder::load_literal(
                                    builder,
                                    Smi::from_int(*(&raw mut inputs as *mut i32).add(i)),
                                ),
                                r0,
                            ),
                            Smi::from_int(*(&raw mut inputs as *mut i32).add(j)),
                        );
                        let comparison_bytecode_offset = BytecodeArrayBuilder::current_bytecode_size(builder);
                        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::compare_operation(
                            builder,
                            comparison,
                            r0,
                            FEEDBACK_IS_EMBEDDED,
                        ));
                        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                            builder,
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        );
                        rt::object!(
                            tester = InterpreterTester::construct_with_bytecode(
                                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                                bytecode_array,
                                MaybeHandle::<FeedbackMetadata>::new(),
                                FUNCTION_NAME.p() as *const i8
                            )
                        );
                        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(
                            &raw mut callable,
                            tester,
                        );
                        let return_value = DirectHandle::<Object>::from_handle(
                            InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                        );
                        check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                        check_eq_4!(Object::boolean_value::<Isolate>(return_value.deref_object(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)), compare_c_i32(comparison, *(&raw mut inputs as *mut i32).add(i), *(&raw mut inputs as *mut i32).add(j), false), c"Object::BooleanValue(*return_value, i_isolate()) == CompareC(comparison, inputs[i], inputs[j])");
                        let embedded_feedback = InterpreterTester::get_embedded_feedback_compare_operation_feedback(
                            tester,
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

pub static INTERPRETER_TEST_INTERPRETER_SMI_COMPARISONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_smi_comparisons_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_SMI_COMPARISONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterSmiComparisons".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1646)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1646), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1646), UniquePtrInterpreterTestInterpreterSmiComparisonsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterSmiComparisonsTest>, UniquePtrInterpreterTestInterpreterSmiComparisonsTest>(TestFactoryImpl::<InterpreterTestInterpreterSmiComparisonsTest>::new_interpreter_test_interpreter_smi_comparisons_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterSmiComparisonsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_SMI_COMPARISONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterSmiComparisonsTestVtable {
        destroy: InterpreterTestInterpreterSmiComparisonsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterSmiComparisonsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterSmiComparisonsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterHeapNumberComparisonsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterHeapNumberComparisonsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut inputs: [f64; 7] = [f64::MIN_POSITIVE, f64::MAX, -0.001, 0.01, 0.1000001, 1e99, -1e-99];
        let mut c: usize = 0;
        while c < rt::len(COMPARISON_TYPES.p()) {
            let comparison = *(COMPARISON_TYPES.p() as *const TokenValue).add(c);
            let mut i: usize = 0;
            while i < arraysize!(inputs) {
                let mut j: usize = 0;
                while j < arraysize!(inputs) {
                    {
                        rt::object!(
                            ast_factory = AstValueFactory::construct(
                                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                                Isolate::ast_string_constants(TestWithIsolate::i_isolate(
                                    this as *const TestWithIsolate
                                )),
                                HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                            )
                        );
                        rt::local!(
                            feedback_spec = FeedbackVectorSpec::construct(TestWithIsolateAndZone::zone(
                                this as *mut TestWithIsolateAndZone
                            ))
                        );
                        rt::object!(
                            builder = BytecodeArrayBuilder::construct_with_zone(
                                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                                1,
                                1,
                                feedback_spec,
                                RecordingMode::RECORD_SOURCE_POSITIONS
                            )
                        );
                        let r0 = Register::new(0);
                        BytecodeArrayBuilder::load_literal_f64(
                            BytecodeArrayBuilder::store_accumulator_in_register(
                                BytecodeArrayBuilder::load_literal_f64(builder, *(&raw mut inputs as *mut f64).add(i)),
                                r0,
                            ),
                            *(&raw mut inputs as *mut f64).add(j),
                        );
                        let comparison_bytecode_offset = BytecodeArrayBuilder::current_bytecode_size(builder);
                        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::compare_operation(
                            builder,
                            comparison,
                            r0,
                            FEEDBACK_IS_EMBEDDED,
                        ));
                        AstValueFactory::internalize::<Isolate, Factory>(
                            ast_factory,
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        );
                        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                            builder,
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        );
                        rt::object!(
                            tester = InterpreterTester::construct_with_bytecode(
                                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                                bytecode_array,
                                MaybeHandle::<FeedbackMetadata>::new(),
                                FUNCTION_NAME.p() as *const i8
                            )
                        );
                        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(
                            &raw mut callable,
                            tester,
                        );
                        let return_value = DirectHandle::<Object>::from_handle(
                            InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                        );
                        check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                        check_eq_4!(Object::boolean_value::<Isolate>(return_value.deref_object(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)), compare_c_f64(comparison, *(&raw mut inputs as *mut f64).add(i), *(&raw mut inputs as *mut f64).add(j), false), c"Object::BooleanValue(*return_value, i_isolate()) == CompareC(comparison, inputs[i], inputs[j])");
                        let embedded_feedback = InterpreterTester::get_embedded_feedback_compare_operation_feedback(
                            tester,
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

pub static INTERPRETER_TEST_INTERPRETER_HEAP_NUMBER_COMPARISONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_heap_number_comparisons_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_HEAP_NUMBER_COMPARISONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterHeapNumberComparisons".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1697,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                1697,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                1697,
            ),
            UniquePtrInterpreterTestInterpreterHeapNumberComparisonsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterHeapNumberComparisonsTest>,
                    UniquePtrInterpreterTestInterpreterHeapNumberComparisonsTest,
                >(TestFactoryImpl::<
                    InterpreterTestInterpreterHeapNumberComparisonsTest,
                >::new_interpreter_test_interpreter_heap_number_comparisons_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterTestInterpreterHeapNumberComparisonsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_HEAP_NUMBER_COMPARISONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterHeapNumberComparisonsTestVtable {
        destroy: InterpreterTestInterpreterHeapNumberComparisonsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterHeapNumberComparisonsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterHeapNumberComparisonsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBigIntComparisonsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterBigIntComparisonsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This test only checks that the recorded type feedback is BigInt.
        let mut inputs: [AstBigInt; 3] = [
            AstBigInt::new(c"0".as_ptr()),
            AstBigInt::new(c"-42".as_ptr()),
            AstBigInt::new(c"0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF".as_ptr()),
        ];
        let mut c: usize = 0;
        while c < rt::len(COMPARISON_TYPES.p()) {
            let comparison = *(COMPARISON_TYPES.p() as *const TokenValue).add(c);
            let mut i: usize = 0;
            while i < arraysize!(inputs) {
                let mut j: usize = 0;
                while j < arraysize!(inputs) {
                    {
                        rt::object!(
                            ast_factory = AstValueFactory::construct(
                                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                                Isolate::ast_string_constants(TestWithIsolate::i_isolate(
                                    this as *const TestWithIsolate
                                )),
                                HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                            )
                        );
                        rt::local!(
                            feedback_spec = FeedbackVectorSpec::construct(TestWithIsolateAndZone::zone(
                                this as *mut TestWithIsolateAndZone
                            ))
                        );
                        rt::object!(
                            builder = BytecodeArrayBuilder::construct_with_zone(
                                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                                1,
                                1,
                                feedback_spec,
                                RecordingMode::RECORD_SOURCE_POSITIONS
                            )
                        );
                        let r0 = Register::new(0);
                        BytecodeArrayBuilder::load_literal_ast_bigint(
                            BytecodeArrayBuilder::store_accumulator_in_register(
                                BytecodeArrayBuilder::load_literal_ast_bigint(
                                    builder,
                                    *(&raw mut inputs as *mut AstBigInt).add(i),
                                ),
                                r0,
                            ),
                            *(&raw mut inputs as *mut AstBigInt).add(j),
                        );
                        let comparison_bytecode_offset = BytecodeArrayBuilder::current_bytecode_size(builder);
                        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::compare_operation(
                            builder,
                            comparison,
                            r0,
                            FEEDBACK_IS_EMBEDDED,
                        ));
                        AstValueFactory::internalize::<Isolate, Factory>(
                            ast_factory,
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        );
                        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                            builder,
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        );
                        rt::object!(
                            tester = InterpreterTester::construct_with_bytecode(
                                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                                bytecode_array,
                                MaybeHandle::<FeedbackMetadata>::new(),
                                FUNCTION_NAME.p() as *const i8
                            )
                        );
                        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(
                            &raw mut callable,
                            tester,
                        );
                        let return_value = DirectHandle::<Object>::from_handle(
                            InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                        );
                        check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                        let embedded_feedback = InterpreterTester::get_embedded_feedback_compare_operation_feedback(
                            tester,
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

pub static INTERPRETER_TEST_INTERPRETER_BIGINT_COMPARISONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_bigint_comparisons_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_BIGINT_COMPARISONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterBigIntComparisons".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1743)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1743), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1743), UniquePtrInterpreterTestInterpreterBigIntComparisonsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterBigIntComparisonsTest>, UniquePtrInterpreterTestInterpreterBigIntComparisonsTest>(TestFactoryImpl::<InterpreterTestInterpreterBigIntComparisonsTest>::new_interpreter_test_interpreter_bigint_comparisons_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterBigIntComparisonsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_BIGINT_COMPARISONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterBigIntComparisonsTestVtable {
        destroy: InterpreterTestInterpreterBigIntComparisonsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterBigIntComparisonsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterBigIntComparisonsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterStringComparisonsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterStringComparisonsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(inputs, [string; 6]);
        *(inputs as *mut string) = string::with_s(c"A".as_ptr(), rt::zeroed!(allocator<i8>));
        *(inputs as *mut string).add(1) = string::with_s(c"abc".as_ptr(), rt::zeroed!(allocator<i8>));
        *(inputs as *mut string).add(2) = string::with_s(c"z".as_ptr(), rt::zeroed!(allocator<i8>));
        *(inputs as *mut string).add(3) = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        *(inputs as *mut string).add(4) = string::with_s(c"Foo!".as_ptr(), rt::zeroed!(allocator<i8>));
        *(inputs as *mut string).add(5) = string::with_s(c"Foo".as_ptr(), rt::zeroed!(allocator<i8>));
        let _inputs = rt::guard(inputs);
        let mut c: usize = 0;
        while c < rt::len(COMPARISON_TYPES.p()) {
            let comparison = *(COMPARISON_TYPES.p() as *const TokenValue).add(c);
            let mut i: usize = 0;
            while i < rt::len(inputs) {
                let mut j: usize = 0;
                while j < rt::len(inputs) {
                    {
                        rt::object!(
                            ast_factory = AstValueFactory::construct(
                                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                                Isolate::ast_string_constants(TestWithIsolate::i_isolate(
                                    this as *const TestWithIsolate
                                )),
                                HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                            )
                        );
                        let lhs = string::c_str((inputs as *mut string).add(i));
                        let rhs = string::c_str((inputs as *mut string).add(j));
                        rt::local!(
                            feedback_spec = FeedbackVectorSpec::construct(TestWithIsolateAndZone::zone(
                                this as *mut TestWithIsolateAndZone
                            ))
                        );
                        rt::object!(
                            builder = BytecodeArrayBuilder::construct_with_zone(
                                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                                1,
                                1,
                                feedback_spec,
                                RecordingMode::RECORD_SOURCE_POSITIONS
                            )
                        );
                        let r0 = Register::new(0);
                        BytecodeArrayBuilder::load_literal_ast_raw_string(
                            BytecodeArrayBuilder::store_accumulator_in_register(
                                BytecodeArrayBuilder::load_literal_ast_raw_string(
                                    builder,
                                    AstValueFactory::get_one_byte_string_str(ast_factory, lhs),
                                ),
                                r0,
                            ),
                            AstValueFactory::get_one_byte_string_str(ast_factory, rhs),
                        );
                        let comparison_bytecode_offset = BytecodeArrayBuilder::current_bytecode_size(builder);
                        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::compare_operation(
                            builder,
                            comparison,
                            r0,
                            FEEDBACK_IS_EMBEDDED,
                        ));
                        AstValueFactory::internalize::<Isolate, Factory>(
                            ast_factory,
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        );
                        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                            builder,
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        );
                        rt::object!(
                            tester = InterpreterTester::construct_with_bytecode(
                                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                                bytecode_array,
                                MaybeHandle::<FeedbackMetadata>::new(),
                                FUNCTION_NAME.p() as *const i8
                            )
                        );
                        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(
                            &raw mut callable,
                            tester,
                        );
                        let return_value = DirectHandle::<Object>::from_handle(
                            InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                        );
                        check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                        check_eq_4!(Object::boolean_value::<Isolate>(return_value.deref_object(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)), compare_c_string(comparison, &mut rt::scoped(string::new_copy((inputs as *mut string).add(i))).0, &mut rt::scoped(string::new_copy((inputs as *mut string).add(j))).0, false), c"Object::BooleanValue(*return_value, i_isolate()) == CompareC(comparison, inputs[i], inputs[j])");
                        let embedded_feedback = InterpreterTester::get_embedded_feedback_compare_operation_feedback(
                            tester,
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

pub static INTERPRETER_TEST_INTERPRETER_STRING_COMPARISONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_string_comparisons_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_STRING_COMPARISONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterStringComparisons".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1784)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1784), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1784), UniquePtrInterpreterTestInterpreterStringComparisonsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterStringComparisonsTest>, UniquePtrInterpreterTestInterpreterStringComparisonsTest>(TestFactoryImpl::<InterpreterTestInterpreterStringComparisonsTest>::new_interpreter_test_interpreter_string_comparisons_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterStringComparisonsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_STRING_COMPARISONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterStringComparisonsTestVtable {
        destroy: InterpreterTestInterpreterStringComparisonsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterStringComparisonsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterStringComparisonsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn load_string_and_add_space(
    builder: *mut BytecodeArrayBuilder,
    ast_factory: *mut AstValueFactory,
    cstr: *const i8,
) {
    let string_reg = BytecodeRegisterAllocator::new_register(BytecodeArrayBuilder::register_allocator_mut(builder));
    BytecodeArrayBuilder::binary_operation(
        BytecodeArrayBuilder::load_literal_ast_raw_string(
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_literal_ast_raw_string(
                    builder,
                    AstValueFactory::get_one_byte_string_str(ast_factory, cstr),
                ),
                string_reg,
            ),
            AstValueFactory::get_one_byte_string_str(ast_factory, c" ".as_ptr()),
        ),
        TokenValue::Add,
        string_reg,
        FEEDBACK_IS_EMBEDDED,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterMixedComparisonsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterMixedComparisonsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This test compares a HeapNumber with a String. The latter is
        // convertible to a HeapNumber so comparison will be between numeric
        // values except for the strict comparisons where no conversion is
        // performed.
        let mut inputs: [*const i8; 5] =
            [c"-1.77".as_ptr(), c"-40.333".as_ptr(), c"0.01".as_ptr(), c"55.77e50".as_ptr(), c"2.01".as_ptr()];
        let mut c: usize = 0;
        while c < rt::len(COMPARISON_TYPES.p()) {
            let comparison = *(COMPARISON_TYPES.p() as *const TokenValue).add(c);
            let mut i: usize = 0;
            while i < arraysize!(inputs) {
                let mut j: usize = 0;
                while j < arraysize!(inputs) {
                    // We test the case where either the lhs or the rhs is a string...
                    {
                        let mut t = rt::room!([WhichSideString; 2]);
                        *(&raw mut t as *mut WhichSideString) = WhichSideString::LhsIsString;
                        *(&raw mut t as *mut WhichSideString).add(1) = WhichSideString::RhsIsString;
                        let range = initializer_list::<WhichSideString>::of(&raw mut t);
                        for which_side in rt::values(range.begin(), range.end()) {
                            // ... and the case when the string is internalized or computed.
                            {
                                let mut t_2 = rt::room!([StringType; 2]);
                                *(&raw mut t_2 as *mut StringType) = StringType::InternalizedStringConstant;
                                *(&raw mut t_2 as *mut StringType).add(1) = StringType::ComputedString;
                                let range_2 = initializer_list::<StringType>::of(&raw mut t_2);
                                for string_type in rt::values(range_2.begin(), range_2.end()) {
                                    let lhs_cstr = *(&raw mut inputs as *mut *const i8).add(i);
                                    let rhs_cstr = *(&raw mut inputs as *mut *const i8).add(j);
                                    let lhs = string_to_double(lhs_cstr, ConversionFlag::NO_CONVERSION_FLAG, 0.0);
                                    let rhs = string_to_double(rhs_cstr, ConversionFlag::NO_CONVERSION_FLAG, 0.0);
                                    rt::object!(
                                        ast_factory = AstValueFactory::construct(
                                            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                                            Isolate::ast_string_constants(TestWithIsolate::i_isolate(
                                                this as *const TestWithIsolate
                                            )),
                                            HashSeed::from_isolate(TestWithIsolate::i_isolate(
                                                this as *const TestWithIsolate
                                            ))
                                        )
                                    );
                                    rt::object!(
                                        builder = BytecodeArrayBuilder::construct_with_zone(
                                            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                                            1,
                                            0,
                                            std::ptr::null_mut::<FeedbackVectorSpec>(),
                                            RecordingMode::RECORD_SOURCE_POSITIONS
                                        )
                                    );
                                    // lhs is in a register, rhs is in the accumulator.
                                    let lhs_reg = BytecodeRegisterAllocator::new_register(
                                        BytecodeArrayBuilder::register_allocator_mut(builder),
                                    );
                                    if matches!(which_side, WhichSideString::RhsIsString) {
                                        // Comparison with HeapNumber on the lhs and String on the rhs.

                                        BytecodeArrayBuilder::store_accumulator_in_register(
                                            BytecodeArrayBuilder::load_literal_f64(builder, lhs),
                                            lhs_reg,
                                        );
                                        if matches!(string_type, StringType::InternalizedStringConstant) {
                                            // rhs string is internalized.
                                            BytecodeArrayBuilder::load_literal_ast_raw_string(
                                                builder,
                                                AstValueFactory::get_one_byte_string_str(ast_factory, rhs_cstr),
                                            );
                                        } else {
                                            let _cmp = cmp_eq_impl_string_type(string_type, StringType::ComputedString);
                                            rt::check!(_cmp, v8_fatal, c"string_type == kComputedString");
                                            // rhs string is not internalized (append a space to the end).
                                            load_string_and_add_space(builder, ast_factory, rhs_cstr);
                                        }
                                    } else {
                                        let _cmp =
                                            cmp_eq_impl_which_side_string(which_side, WhichSideString::LhsIsString);
                                        rt::check!(_cmp, v8_fatal, c"which_side == kLhsIsString");
                                        // Comparison with String on the lhs and HeapNumber on the rhs.

                                        if matches!(string_type, StringType::InternalizedStringConstant) {
                                            // lhs string is internalized
                                            BytecodeArrayBuilder::load_literal_ast_raw_string(
                                                builder,
                                                AstValueFactory::get_one_byte_string_str(ast_factory, lhs_cstr),
                                            );
                                        } else {
                                            let _cmp = cmp_eq_impl_string_type(string_type, StringType::ComputedString);
                                            rt::check!(_cmp, v8_fatal, c"string_type == kComputedString");
                                            // lhs string is not internalized (append a space to the end).
                                            load_string_and_add_space(builder, ast_factory, lhs_cstr);
                                        }
                                        BytecodeArrayBuilder::store_accumulator_in_register(builder, lhs_reg);
                                        BytecodeArrayBuilder::load_literal_f64(builder, rhs);
                                    }
                                    let comparison_bytecode_offset =
                                        BytecodeArrayBuilder::current_bytecode_size(builder);
                                    BytecodeArrayBuilder::return_(BytecodeArrayBuilder::compare_operation(
                                        builder,
                                        comparison,
                                        lhs_reg,
                                        FEEDBACK_IS_EMBEDDED,
                                    ));
                                    AstValueFactory::internalize::<Isolate, Factory>(
                                        ast_factory,
                                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                                    );
                                    let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                                        builder,
                                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                                    );
                                    rt::object!(
                                        tester = InterpreterTester::construct_with_bytecode(
                                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                                            bytecode_array,
                                            MaybeHandle::<FeedbackMetadata>::new(),
                                            FUNCTION_NAME.p() as *const i8
                                        )
                                    );
                                    let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                                    InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(
                                        &raw mut callable,
                                        tester,
                                    );
                                    let return_value = DirectHandle::<Object>::from_handle(
                                        InterpreterCallableUndefinedReceiver::call(&raw mut callable)
                                            .to_handle_checked(),
                                    );
                                    check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                                    check_eq_4!(Object::boolean_value::<Isolate>(return_value.deref_object(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)), compare_c_f64(comparison, lhs, rhs, true), c"Object::BooleanValue(*return_value, i_isolate()) == CompareC(comparison, lhs, rhs, true)");
                                    let embedded_feedback =
                                        InterpreterTester::get_embedded_feedback_compare_operation_feedback(
                                            tester,
                                            comparison,
                                            comparison_bytecode_offset,
                                            /* feedback_value_offset= */ 2,
                                        );
                                    // Comparison with a number and string collects Any feedback.
                                    let _cmp = cmp_eq_impl_compare_operation_feedback_type(
                                        CompareOperationFeedbackType::Any,
                                        embedded_feedback,
                                    );
                                    rt::check!(_cmp, v8_fatal, c"CompareOperationFeedback::kAny == embedded_feedback");
                                }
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

pub static INTERPRETER_TEST_INTERPRETER_MIXED_COMPARISONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_mixed_comparisons_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_MIXED_COMPARISONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterMixedComparisons".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1842)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1842), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1842), UniquePtrInterpreterTestInterpreterMixedComparisonsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterMixedComparisonsTest>, UniquePtrInterpreterTestInterpreterMixedComparisonsTest>(TestFactoryImpl::<InterpreterTestInterpreterMixedComparisonsTest>::new_interpreter_test_interpreter_mixed_comparisons_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_MIXED_COMPARISONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterMixedComparisonsTestVtable {
        destroy: InterpreterTestInterpreterMixedComparisonsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterMixedComparisonsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterMixedComparisonsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterStrictNotEqualTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterStrictNotEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let code_snippet: *const i8 = c"function f(lhs, rhs) {\n  return lhs !== rhs;\n}\nf(0, 0);\n".as_ptr();
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                code_snippet,
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiverObjectHandle);
        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiverObjectHandle, 2>(
            &raw mut callable,
            tester,
        );
        // Test passing different types.
        let mut inputs: [*const i8; 5] =
            [c"-1.77".as_ptr(), c"-40.333".as_ptr(), c"0.01".as_ptr(), c"55.77e5".as_ptr(), c"2.01".as_ptr()];
        let mut i: usize = 0;
        while i < arraysize!(inputs) {
            let mut j: usize = 0;
            while j < arraysize!(inputs) {
                let lhs = string_to_double(
                    *(&raw mut inputs as *mut *const i8).add(i),
                    ConversionFlag::NO_CONVERSION_FLAG,
                    0.0,
                );
                let rhs = string_to_double(
                    *(&raw mut inputs as *mut *const i8).add(j),
                    ConversionFlag::NO_CONVERSION_FLAG,
                    0.0,
                );
                let lhs_obj = Handle::<Object>::from_handle::<Number>(FactoryBase::<Factory>::new_number_young(
                    factory as *mut FactoryBase<Factory>,
                    lhs,
                ));
                let rhs_obj =
                    Handle::<Object>::from_handle::<String>(FactoryBase::<Factory>::new_string_from_ascii_checked(
                        factory as *mut FactoryBase<Factory>,
                        *(&raw mut inputs as *mut *const i8).add(j),
                        AllocationType::Young,
                    ));
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiverObjectHandle::call(&raw mut callable, lhs_obj, rhs_obj)
                        .to_handle_checked(),
                );
                check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                check_eq_4!(Object::boolean_value::<Isolate>(return_value.deref_object(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)), compare_c_f64(TokenValue::NotEqStrict, lhs, rhs, true), c"Object::BooleanValue(*return_value, i_isolate()) == CompareC(Token::kNotEqStrict, lhs, rhs, true)");
                j += 1;
            }
            i += 1;
        }
        // Test passing string types.
        let mut inputs_str: [*const i8; 6] =
            [c"A".as_ptr(), c"abc".as_ptr(), c"z".as_ptr(), rt::EMPTY.as_ptr(), c"Foo!".as_ptr(), c"Foo".as_ptr()];
        let mut i: usize = 0;
        while i < arraysize!(inputs_str) {
            let mut j: usize = 0;
            while j < arraysize!(inputs_str) {
                let lhs_obj =
                    Handle::<Object>::from_handle::<String>(FactoryBase::<Factory>::new_string_from_ascii_checked(
                        factory as *mut FactoryBase<Factory>,
                        *(&raw mut inputs_str as *mut *const i8).add(i),
                        AllocationType::Young,
                    ));
                let rhs_obj =
                    Handle::<Object>::from_handle::<String>(FactoryBase::<Factory>::new_string_from_ascii_checked(
                        factory as *mut FactoryBase<Factory>,
                        *(&raw mut inputs_str as *mut *const i8).add(j),
                        AllocationType::Young,
                    ));
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiverObjectHandle::call(&raw mut callable, lhs_obj, rhs_obj)
                        .to_handle_checked(),
                );
                check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                check_eq_4!(Object::boolean_value::<Isolate>(return_value.deref_object(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)), compare_c_str(TokenValue::NotEqStrict, *(&raw mut inputs_str as *mut *const i8).add(i), *(&raw mut inputs_str as *mut *const i8).add(j), false), c"Object::BooleanValue(*return_value, i_isolate()) == CompareC(Token::kNotEqStrict, inputs_str[i], inputs_str[j])");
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
                let lhs_obj = Handle::<Object>::from_handle::<Number>(FactoryBase::<Factory>::new_number_young(
                    factory as *mut FactoryBase<Factory>,
                    *(&raw mut inputs_number as *mut f64).add(i),
                ));
                let rhs_obj = Handle::<Object>::from_handle::<Number>(FactoryBase::<Factory>::new_number_young(
                    factory as *mut FactoryBase<Factory>,
                    *(&raw mut inputs_number as *mut f64).add(j),
                ));
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiverObjectHandle::call(&raw mut callable, lhs_obj, rhs_obj)
                        .to_handle_checked(),
                );
                check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                check_eq_4!(Object::boolean_value::<Isolate>(return_value.deref_object(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)), compare_c_f64(TokenValue::NotEqStrict, *(&raw mut inputs_number as *mut f64).add(i), *(&raw mut inputs_number as *mut f64).add(j), false), c"Object::BooleanValue(*return_value, i_isolate()) == CompareC(Token::kNotEqStrict, inputs_number[i], inputs_number[j])");
                j += 1;
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_STRICT_NOT_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_strict_not_equal_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_STRICT_NOT_EQUAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterStrictNotEqual".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1932)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1932), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1932), UniquePtrInterpreterTestInterpreterStrictNotEqualTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterStrictNotEqualTest>, UniquePtrInterpreterTestInterpreterStrictNotEqualTest>(TestFactoryImpl::<InterpreterTestInterpreterStrictNotEqualTest>::new_interpreter_test_interpreter_strict_not_equal_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterStrictNotEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_STRICT_NOT_EQUAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterStrictNotEqualTestVtable {
        destroy: InterpreterTestInterpreterStrictNotEqualTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterStrictNotEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterStrictNotEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCompareTypeOfTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterCompareTypeOfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut inputs: [pair<Handle<Object>, LiteralFlag>; 12] = [
            pair::<Handle<Object>, LiteralFlag>::with_u1_move_2::<Handle<Smi>, Smi>(
                handle::<TaggedSmi, Smi>(Smi::from_int(24), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                LiteralFlag::Number,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move_2::<Handle<Number>, Number>(
                FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 2.5),
                LiteralFlag::Number,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move_2::<Handle<String>, String>(
                FactoryBase::<Factory>::new_string_from_ascii_checked(
                    factory as *mut FactoryBase<Factory>,
                    c"foo".as_ptr(),
                    AllocationType::Young,
                ),
                LiteralFlag::String,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move_2::<Handle<String>, String>(
                FactoryBase::<Factory>::new_cons_string_left_handle(
                    factory as *mut FactoryBase<Factory>,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        factory as *mut FactoryBase<Factory>,
                        c"foo".as_ptr(),
                        AllocationType::Young,
                    ),
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        factory as *mut FactoryBase<Factory>,
                        c"bar".as_ptr(),
                        AllocationType::Young,
                    ),
                    AllocationType::Young,
                )
                .to_handle_checked(),
                LiteralFlag::String,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move_2::<Handle<InternalizedString>, InternalizedString>(
                FactoryBase::<Factory>::prototype_string(factory as *mut FactoryBase<Factory>),
                LiteralFlag::String,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move_2::<Handle<Symbol>, Symbol>(
                Factory::new_symbol(factory, AllocationType::Old),
                LiteralFlag::Symbol,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move_2::<Handle<True>, True>(
                FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>),
                LiteralFlag::Boolean,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move_2::<Handle<False>, False>(
                FactoryBase::<Factory>::false_value(factory as *mut FactoryBase<Factory>),
                LiteralFlag::Boolean,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move_2::<Handle<Undefined>, Undefined>(
                FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
                LiteralFlag::Undefined,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move_2::<Handle<JSAny>, JSAny>(
                InterpreterTester::new_object(c"(function() { return function() {}; })();".as_ptr()),
                LiteralFlag::Function,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move_2::<Handle<JSAny>, JSAny>(
                InterpreterTester::new_object(c"new Object();".as_ptr()),
                LiteralFlag::Object,
            ),
            pair::<Handle<Object>, LiteralFlag>::with_u1_move_2::<Handle<Null>, Null>(
                FactoryBase::<Factory>::null_value(factory as *mut FactoryBase<Factory>),
                LiteralFlag::Object,
            ),
        ];
        let mut l: usize = 0;
        while l < rt::len(TEST_BODY_LITERALS.p()) {
            'next: {
                let literal_flag = *(TEST_BODY_LITERALS.p() as *const LiteralFlag).add(l);
                if matches!(literal_flag, LiteralFlag::Other) {
                    break 'next;
                }
                rt::object!(
                    builder = BytecodeArrayBuilder::construct_with_zone(
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        2,
                        0,
                        std::ptr::null_mut::<FeedbackVectorSpec>(),
                        RecordingMode::RECORD_SOURCE_POSITIONS
                    )
                );
                BytecodeArrayBuilder::return_(BytecodeArrayBuilder::compare_type_of(
                    BytecodeArrayBuilder::load_accumulator_with_register(
                        builder,
                        BytecodeArrayBuilder::parameter(builder, 0),
                    ),
                    *(TEST_BODY_LITERALS.p() as *const LiteralFlag).add(l),
                ));
                let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                    builder,
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                );
                rt::object!(
                    tester = InterpreterTester::construct_with_bytecode(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        bytecode_array,
                        MaybeHandle::<FeedbackMetadata>::new(),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiverObject);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiverObject, 1>(
                    &raw mut callable,
                    tester,
                );
                let mut i: usize = 0;
                while i < arraysize!(inputs) {
                    let return_value = DirectHandle::<Object>::from_handle(
                        InterpreterCallableUndefinedReceiverObject::call(
                            &raw mut callable,
                            (*(&raw mut inputs as *mut pair<Handle<Object>, LiteralFlag>).add(i)).first,
                        )
                        .to_handle_checked(),
                    );
                    check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                    check_eq_4!(
                        Object::boolean_value::<Isolate>(
                            return_value.deref_object(),
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate)
                        ),
                        (*(&raw mut inputs as *mut pair<Handle<Object>, LiteralFlag>).add(i)).second == literal_flag,
                        c"Object::BooleanValue(*return_value, i_isolate()) == inputs[i].second == literal_flag"
                    );
                    i += 1;
                }
            }
            l += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COMPARE_TYPE_OF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_compare_type_of_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COMPARE_TYPE_OF_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterCompareTypeOf".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1999)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1999), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 1999), UniquePtrInterpreterTestInterpreterCompareTypeOfTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterCompareTypeOfTest>, UniquePtrInterpreterTestInterpreterCompareTypeOfTest>(TestFactoryImpl::<InterpreterTestInterpreterCompareTypeOfTest>::new_interpreter_test_interpreter_compare_type_of_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_COMPARE_TYPE_OF_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterCompareTypeOfTestVtable {
        destroy: InterpreterTestInterpreterCompareTypeOfTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterCompareTypeOfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterCompareTypeOfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterInstanceOfTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterInstanceOfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let name = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"cons".as_ptr(),
            AllocationType::Young,
        ));
        let func = Factory::new_function_for_testing(factory, name);
        let instance = Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(func),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        let other = Handle::<Object>::from_handle::<Number>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            3.3333,
        ));
        let mut cases: [Handle<Object>; 2] =
            [cast::<Handle<JSObject>, Handle<Object>, Object, JSObject>(instance), other];
        let mut i: usize = 0;
        while i < arraysize!(cases) {
            {
                let expected_value = i == 0;
                rt::local!(
                    feedback_spec = FeedbackVectorSpec::construct(TestWithIsolateAndZone::zone(
                        this as *mut TestWithIsolateAndZone
                    ))
                );
                rt::object!(
                    builder = BytecodeArrayBuilder::construct_with_zone(
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        1,
                        1,
                        feedback_spec,
                        RecordingMode::RECORD_SOURCE_POSITIONS
                    )
                );
                let r0 = Register::new(0);
                let case_entry = BytecodeArrayBuilder::allocate_deferred_constant_pool_entry(builder);
                BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                    builder,
                    case_entry,
                    *(&raw mut cases as *mut Handle<Object>).add(i),
                );
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_constant_pool_entry(builder, case_entry),
                    r0,
                );
                let slot = FeedbackVectorSpec::add_instance_of_slot(feedback_spec);
                let metadata = FeedbackMetadata::make::<Isolate, Factory>(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    feedback_spec,
                );
                let func_entry = BytecodeArrayBuilder::allocate_deferred_constant_pool_entry(builder);
                BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                    builder,
                    func_entry,
                    Handle::<Object>::from_handle::<JSFunction>(func),
                );
                BytecodeArrayBuilder::return_(BytecodeArrayBuilder::compare_operation(
                    BytecodeArrayBuilder::load_constant_pool_entry(builder, func_entry),
                    TokenValue::InstanceOf,
                    r0,
                    get_index(slot),
                ));
                let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                    builder,
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                );
                let return_value = InterpreterTest::run_bytecode(
                    this as *mut InterpreterTest,
                    bytecode_array,
                    MaybeHandle::<FeedbackMetadata>::from_handle::<FeedbackMetadata>(metadata),
                );
                check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                check_eq_4!(
                    Object::boolean_value::<Isolate>(
                        return_value.deref_object(),
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate)
                    ),
                    expected_value,
                    c"Object::BooleanValue(*return_value, i_isolate()) == expected_value"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_INSTANCE_OF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_instance_of_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_INSTANCE_OF_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterInstanceOf".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2052)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2052), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2052), UniquePtrInterpreterTestInterpreterInstanceOfTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterInstanceOfTest>, UniquePtrInterpreterTestInterpreterInstanceOfTest>(TestFactoryImpl::<InterpreterTestInterpreterInstanceOfTest>::new_interpreter_test_interpreter_instance_of_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterInstanceOfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_INSTANCE_OF_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterInstanceOfTestVtable {
        destroy: InterpreterTestInterpreterInstanceOfTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterInstanceOfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterInstanceOfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterTestInTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterTestInTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        // Allocate an array
        let array = Factory::new_js_array(factory, 0, ElementsKind::PACKED_SMI_ELEMENTS, AllocationType::Young);
        // Check for these properties on the array object
        let mut properties: [*const i8; 4] = [c"length".as_ptr(), c"fuzzle".as_ptr(), c"x".as_ptr(), c"0".as_ptr()];
        let mut i: usize = 0;
        while i < arraysize!(properties) {
            {
                rt::object!(
                    ast_factory = AstValueFactory::construct(
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                        HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                    )
                );
                let expected_value = i == 0;
                rt::local!(
                    feedback_spec = FeedbackVectorSpec::construct(TestWithIsolateAndZone::zone(
                        this as *mut TestWithIsolateAndZone
                    ))
                );
                rt::object!(
                    builder = BytecodeArrayBuilder::construct_with_zone(
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        1,
                        1,
                        feedback_spec,
                        RecordingMode::RECORD_SOURCE_POSITIONS
                    )
                );
                let r0 = Register::new(0);
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_literal_ast_raw_string(
                        builder,
                        AstValueFactory::get_one_byte_string_str(
                            ast_factory,
                            *(&raw mut properties as *mut *const i8).add(i),
                        ),
                    ),
                    r0,
                );
                let slot = FeedbackVectorSpec::add_keyed_has_ic_slot(feedback_spec);
                let metadata = FeedbackMetadata::make::<Isolate, Factory>(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    feedback_spec,
                );
                let array_entry = BytecodeArrayBuilder::allocate_deferred_constant_pool_entry(builder);
                BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                    builder,
                    array_entry,
                    Handle::<Object>::from_handle::<JSArray>(array),
                );
                BytecodeArrayBuilder::return_(BytecodeArrayBuilder::compare_operation(
                    BytecodeArrayBuilder::load_constant_pool_entry(builder, array_entry),
                    TokenValue::In,
                    r0,
                    get_index(slot),
                ));
                AstValueFactory::internalize::<Isolate, Factory>(
                    ast_factory,
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                );
                let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                    builder,
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                );
                let return_value = InterpreterTest::run_bytecode(
                    this as *mut InterpreterTest,
                    bytecode_array,
                    MaybeHandle::<FeedbackMetadata>::from_handle::<FeedbackMetadata>(metadata),
                );
                check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                check_eq_4!(
                    Object::boolean_value::<Isolate>(
                        return_value.deref_object(),
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate)
                    ),
                    expected_value,
                    c"Object::BooleanValue(*return_value, i_isolate()) == expected_value"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_TEST_IN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_test_in_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_TEST_IN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterTestIn".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2086)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2086), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2086), UniquePtrInterpreterTestInterpreterTestInTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterTestInTest>, UniquePtrInterpreterTestInterpreterTestInTest>(TestFactoryImpl::<InterpreterTestInterpreterTestInTest>::new_interpreter_test_interpreter_test_in_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterTestInTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_TEST_IN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterTestInTestVtable {
        destroy: InterpreterTestInterpreterTestInTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterTestInTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterTestInTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterUnaryNotTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterUnaryNotTest {
    pub unsafe fn test_body(this: *mut Self) {
        for i in 1..10usize {
            let expected_value = (i & 1) == 1;
            rt::object!(
                builder = BytecodeArrayBuilder::construct_with_zone(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    1,
                    0,
                    std::ptr::null_mut::<FeedbackVectorSpec>(),
                    RecordingMode::RECORD_SOURCE_POSITIONS
                )
            );
            BytecodeArrayBuilder::load_false(builder);
            for _ in 0..i {
                BytecodeArrayBuilder::logical_not(builder, ToBooleanMode::AlreadyBoolean);
            }
            BytecodeArrayBuilder::return_(builder);
            let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                builder,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            let return_value = InterpreterTest::run_bytecode(
                this as *mut InterpreterTest,
                bytecode_array,
                MaybeHandle::<FeedbackMetadata>::new(),
            );
            check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
            check_eq_4!(
                Object::boolean_value::<Isolate>(
                    return_value.deref_object(),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate)
                ),
                expected_value,
                c"Object::BooleanValue(*return_value, i_isolate()) == expected_value"
            );
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_UNARY_NOT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_unary_not_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_UNARY_NOT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterUnaryNot".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2123)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2123), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2123), UniquePtrInterpreterTestInterpreterUnaryNotTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterUnaryNotTest>, UniquePtrInterpreterTestInterpreterUnaryNotTest>(TestFactoryImpl::<InterpreterTestInterpreterUnaryNotTest>::new_interpreter_test_interpreter_unary_not_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterUnaryNotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_UNARY_NOT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterUnaryNotTestVtable {
        destroy: InterpreterTestInterpreterUnaryNotTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterUnaryNotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterUnaryNotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterUnaryNotNonBooleanTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterUnaryNotNonBooleanTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            ast_factory = AstValueFactory::construct(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                HashSeed::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
            )
        );
        let mut object_type_tuples: [pair<LiteralForTest, bool>; 8] = [
            make_pair::<LiteralForTest, bool>(
                LiteralForTest::from_literal_for_test_type(LiteralForTestType::Undefined),
                true,
            ),
            make_pair::<LiteralForTest, bool>(
                LiteralForTest::from_literal_for_test_type(LiteralForTestType::Null),
                true,
            ),
            make_pair::<LiteralForTest, bool>(
                LiteralForTest::from_literal_for_test_type(LiteralForTestType::False),
                true,
            ),
            make_pair::<LiteralForTest, bool>(
                LiteralForTest::from_literal_for_test_type(LiteralForTestType::True),
                false,
            ),
            make_pair::<LiteralForTest, bool>(LiteralForTest::from_f64(9.1), false),
            make_pair::<LiteralForTest, bool>(LiteralForTest::from_i32(0), true),
            make_pair::<LiteralForTest, bool>(
                LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, c"hello".as_ptr())),
                false,
            ),
            make_pair::<LiteralForTest, bool>(
                LiteralForTest::new(AstValueFactory::get_one_byte_string_str(ast_factory, rt::EMPTY.as_ptr())),
                true,
            ),
        ];
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let mut i: usize = 0;
        while i < arraysize!(object_type_tuples) {
            {
                rt::object!(
                    builder = BytecodeArrayBuilder::construct_with_zone(
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        1,
                        0,
                        std::ptr::null_mut::<FeedbackVectorSpec>(),
                        RecordingMode::RECORD_SOURCE_POSITIONS
                    )
                );
                load_literal_for_test(
                    builder,
                    &raw const (*(&raw mut object_type_tuples as *mut pair<LiteralForTest, bool>).add(i)).first,
                );
                BytecodeArrayBuilder::return_(BytecodeArrayBuilder::logical_not(
                    builder,
                    ToBooleanMode::ConvertToBoolean,
                ));
                let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                    builder,
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                );
                let return_value = InterpreterTest::run_bytecode(
                    this as *mut InterpreterTest,
                    bytecode_array,
                    MaybeHandle::<FeedbackMetadata>::new(),
                );
                check!(is_boolean(return_value.deref_object()), c"IsBoolean(*return_value)");
                check_eq_4!(
                    Object::boolean_value::<Isolate>(
                        return_value.deref_object(),
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate)
                    ),
                    (*(&raw mut object_type_tuples as *mut pair<LiteralForTest, bool>).add(i)).second,
                    c"Object::BooleanValue(*return_value, i_isolate()) == object_type_tuples[i].second"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_UNARY_NOT_NON_BOOLEAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_unary_not_non_boolean_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_UNARY_NOT_NON_BOOLEAN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterUnaryNotNonBoolean".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2140)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2140), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2140), UniquePtrInterpreterTestInterpreterUnaryNotNonBooleanTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterUnaryNotNonBooleanTest>, UniquePtrInterpreterTestInterpreterUnaryNotNonBooleanTest>(TestFactoryImpl::<InterpreterTestInterpreterUnaryNotNonBooleanTest>::new_interpreter_test_interpreter_unary_not_non_boolean_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterUnaryNotNonBooleanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_UNARY_NOT_NON_BOOLEAN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterUnaryNotNonBooleanTestVtable {
        destroy: InterpreterTestInterpreterUnaryNotNonBooleanTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterUnaryNotNonBooleanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterUnaryNotNonBooleanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterTypeofTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterTypeofTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut typeof_vals: [pair<*const i8, *const i8>; 8] = [
            make_pair_i8_i8::<25, 10>(rt::literal(b"return typeof undefined;\0"), rt::literal(b"undefined\0")),
            make_pair_i8_i8::<20, 7>(rt::literal(b"return typeof null;\0"), rt::literal(b"object\0")),
            make_pair_i8_i8::<20, 8>(rt::literal(b"return typeof true;\0"), rt::literal(b"boolean\0")),
            make_pair_i8_i8::<21, 8>(rt::literal(b"return typeof false;\0"), rt::literal(b"boolean\0")),
            make_pair_i8_i8::<19, 7>(rt::literal(b"return typeof 9.1;\0"), rt::literal(b"number\0")),
            make_pair_i8_i8::<20, 7>(rt::literal(b"return typeof 7771;\0"), rt::literal(b"number\0")),
            make_pair_i8_i8::<23, 7>(rt::literal(b"return typeof 'hello';\0"), rt::literal(b"string\0")),
            make_pair_i8_i8::<34, 10>(rt::literal(b"return typeof global_unallocated;\0"), rt::literal(b"undefined\0")),
        ];
        let mut i: usize = 0;
        while i < arraysize!(typeof_vals) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut typeof_vals as *mut pair<*const i8, *const i8>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value =
                    DirectHandle::<String>::from_handle(cast::<Handle<Object>, Handle<String>, String, Object>(
                        InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                    ));
                rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, actual = String::to_c_string(return_value.arrow().arrow().arrow(), std::ptr::null_mut::<usize>()));
                check_eq!(
                    strcmp(actual.index(0), (*(&raw mut typeof_vals as *mut pair<*const i8, *const i8>).add(i)).second),
                    0,
                    c"strcmp(&actual[0], typeof_vals[i].second) == 0"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_TYPEOF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_typeof_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_TYPEOF_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterTypeof".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2170)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2170), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2170), UniquePtrInterpreterTestInterpreterTypeofTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterTypeofTest>, UniquePtrInterpreterTestInterpreterTypeofTest>(TestFactoryImpl::<InterpreterTestInterpreterTypeofTest>::new_interpreter_test_interpreter_typeof_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterTypeofTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_TYPEOF_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterTypeofTestVtable {
        destroy: InterpreterTestInterpreterTypeofTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterTypeofTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterTypeofTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCallRuntimeTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterCallRuntimeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                2,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let args =
            BytecodeRegisterAllocator::new_register_list(BytecodeArrayBuilder::register_allocator_mut(builder), 2);
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::call_runtime_with_args(
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_literal(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_literal(builder, Smi::from_int(15)),
                        args.index(0),
                    ),
                    Smi::from_int(40),
                ),
                args.index(1),
            ),
            FunctionId::Add,
            args,
        ));
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let return_val = InterpreterTest::run_bytecode(
            this as *mut InterpreterTest,
            bytecode_array,
            MaybeHandle::<FeedbackMetadata>::new(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(55),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(55)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CALL_RUNTIME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_call_runtime_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CALL_RUNTIME_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterCallRuntime".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2194)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2194), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2194), UniquePtrInterpreterTestInterpreterCallRuntimeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterCallRuntimeTest>, UniquePtrInterpreterTestInterpreterCallRuntimeTest>(TestFactoryImpl::<InterpreterTestInterpreterCallRuntimeTest>::new_interpreter_test_interpreter_call_runtime_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterCallRuntimeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_CALL_RUNTIME_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterCallRuntimeTestVtable {
        destroy: InterpreterTestInterpreterCallRuntimeTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterCallRuntimeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterCallRuntimeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterFunctionLiteralTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterFunctionLiteralTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test calling a function literal.
        let mut source = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str(t_2.p(), c"function ".as_ptr(), {
                InterpreterTester::function_name(t.p());
                t.live()
            });
            add_str_string(
                &raw mut source,
                t_2.live(),
                c"(a) {\n  return (function(x){ return x + 2; })(a);\n}".as_ptr(),
            );
        }
        let _source = rt::guard(&raw mut source);
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                string::c_str(&raw const source),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiverObject);
        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiverObject, 1>(&raw mut callable, tester);
        let return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableUndefinedReceiverObject::call(
                &raw mut callable,
                Handle::<Object>::from_handle::<Smi>(Handle::<Smi>::with_object_smi(
                    Smi::from_int(3),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )),
            )
            .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(5),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(5)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_FUNCTION_LITERAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_function_literal_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_FUNCTION_LITERAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterFunctionLiteral".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2210)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2210), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2210), UniquePtrInterpreterTestInterpreterFunctionLiteralTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterFunctionLiteralTest>, UniquePtrInterpreterTestInterpreterFunctionLiteralTest>(TestFactoryImpl::<InterpreterTestInterpreterFunctionLiteralTest>::new_interpreter_test_interpreter_function_literal_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterFunctionLiteralTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_FUNCTION_LITERAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterFunctionLiteralTestVtable {
        destroy: InterpreterTestInterpreterFunctionLiteralTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterFunctionLiteralTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterFunctionLiteralTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterRegExpLiteralsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterRegExpLiteralsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut literals: [pair<*const i8, Handle<Object>>; 5] = [
            pair::<*const i8, Handle<Object>>::from_pair_null(make_pair_i8::<32, Handle<Null>>(
                rt::literal(b"return /abd/.exec('cccabbdd');\n\0"),
                FactoryBase::<Factory>::null_value(factory as *mut FactoryBase<Factory>),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<36, Handle<String>>(
                rt::literal(b"return /ab+d/.exec('cccabbdd')[0];\n\0"),
                Factory::new_string_from_static_chars::<5>(factory, rt::literal(b"abbd\0"), AllocationType::Young),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<33, Handle<String>>(
                rt::literal(b"return /AbC/i.exec('ssaBC')[0];\n\0"),
                Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"aBC\0"), AllocationType::Young),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<34, Handle<String>>(
                rt::literal(b"return 'ssaBC'.match(/AbC/i)[0];\n\0"),
                Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"aBC\0"), AllocationType::Young),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<41, Handle<String>>(
                rt::literal(b"return 'ssaBCtAbC'.match(/(AbC)/gi)[1];\n\0"),
                Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"AbC\0"), AllocationType::Young),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(literals) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut literals as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut literals as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *literals[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_REGEXP_LITERALS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_regexp_literals_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_REGEXP_LITERALS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterRegExpLiterals".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2224)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2224), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2224), UniquePtrInterpreterTestInterpreterRegExpLiteralsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterRegExpLiteralsTest>, UniquePtrInterpreterTestInterpreterRegExpLiteralsTest>(TestFactoryImpl::<InterpreterTestInterpreterRegExpLiteralsTest>::new_interpreter_test_interpreter_regexp_literals_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterRegExpLiteralsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_REGEXP_LITERALS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterRegExpLiteralsTestVtable {
        destroy: InterpreterTestInterpreterRegExpLiteralsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterRegExpLiteralsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterRegExpLiteralsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterArrayLiteralsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterArrayLiteralsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut literals: [pair<*const i8, Handle<Object>>; 6] = [
            pair::<*const i8, Handle<Object>>::from_pair_undefined(make_pair_i8::<15, Handle<Undefined>>(
                rt::literal(b"return [][0];\n\0"),
                FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<22, Handle<Smi>>(
                rt::literal(b"return [1, 3, 2][1];\n\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(3), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<28, Handle<String>>(
                rt::literal(b"return ['a', 'b', 'c'][2];\n\0"),
                Factory::new_string_from_static_chars::<2>(factory, rt::literal(b"c\0"), AllocationType::Young),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<50, Handle<Smi>>(
                rt::literal(b"var a = 100; return [a, a + 1, a + 2, a + 3][2];\n\0"),
                handle::<TaggedSmi, Smi>(
                    Smi::from_int(102),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<44, Handle<String>>(
                rt::literal(b"return [[1, 2, 3], ['a', 'b', 'c']][1][0];\n\0"),
                Factory::new_string_from_static_chars::<2>(factory, rt::literal(b"a\0"), AllocationType::Young),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<54, Handle<String>>(
                rt::literal(b"var t = 't'; return [[t, t + 'est'], [1 + t]][0][1];\n\0"),
                Factory::new_string_from_static_chars::<5>(factory, rt::literal(b"test\0"), AllocationType::Young),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(literals) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut literals as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut literals as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *literals[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_ARRAY_LITERALS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_array_literals_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_ARRAY_LITERALS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterArrayLiterals".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2249)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2249), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2249), UniquePtrInterpreterTestInterpreterArrayLiteralsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterArrayLiteralsTest>, UniquePtrInterpreterTestInterpreterArrayLiteralsTest>(TestFactoryImpl::<InterpreterTestInterpreterArrayLiteralsTest>::new_interpreter_test_interpreter_array_literals_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterArrayLiteralsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_ARRAY_LITERALS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterArrayLiteralsTestVtable {
        destroy: InterpreterTestInterpreterArrayLiteralsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterArrayLiteralsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterArrayLiteralsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterObjectLiteralsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterObjectLiteralsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut literals: [pair<*const i8, Handle<Object>>; 14] = [pair::<*const i8, Handle<Object>>::from_pair_undefined(make_pair_i8::<17, Handle<Undefined>>(rt::literal(b"return { }.name;\0"), FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>))), pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<42, Handle<String>>(rt::literal(b"return { name: 'string', val: 9.2 }.name;\0"), Factory::new_string_from_static_chars::<7>(factory, rt::literal(b"string\0"), AllocationType::Young))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<51, Handle<Smi>>(rt::literal(b"var a = 15; return { name: 'string', val: a }.val;\0"), handle::<TaggedSmi, Smi>(Smi::from_int(15), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<46, Handle<Smi>>(rt::literal(b"var a = 5; return { val: a, val: a + 1 }.val;\0"), handle::<TaggedSmi, Smi>(Smi::from_int(6), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<54, Handle<String>>(rt::literal(b"return { func: function() { return 'test' } }.func();\0"), Factory::new_string_from_static_chars::<5>(factory, rt::literal(b"test\0"), AllocationType::Young))), pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<52, Handle<String>>(rt::literal(b"return { func(a) { return a + 'st'; } }.func('te');\0"), Factory::new_string_from_static_chars::<5>(factory, rt::literal(b"test\0"), AllocationType::Young))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<37, Handle<Smi>>(rt::literal(b"return { get a() { return 22; } }.a;\0"), handle::<TaggedSmi, Smi>(Smi::from_int(22), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<115, Handle<String>>(rt::literal(b"var a = { get b() { return this.x + 't'; },\n          set b(val) { this.x = val + 's' } };\na.b = 'te';\nreturn a.b;\0"), Factory::new_string_from_static_chars::<5>(factory, rt::literal(b"test\0"), AllocationType::Young))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<33, Handle<Smi>>(rt::literal(b"var a = 123; return { 1: a }[1];\0"), handle::<TaggedSmi, Smi>(Smi::from_int(123), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_null(make_pair_i8::<51, Handle<Null>>(rt::literal(b"return Object.getPrototypeOf({ __proto__: null });\0"), FactoryBase::<Factory>::null_value(factory as *mut FactoryBase<Factory>))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<40, Handle<Smi>>(rt::literal(b"var a = 'test'; return { [a]: 1 }.test;\0"), handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<56, Handle<String>>(rt::literal(b"var a = 'test'; return { b: a, [a]: a + 'ing' }['test']\0"), Factory::new_string_from_static_chars::<8>(factory, rt::literal(b"testing\0"), AllocationType::Young))), pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<101, Handle<String>>(rt::literal(b"var a = 'proto_str';\nvar b = { [a]: 1, __proto__: { var : a } };\nreturn Object.getPrototypeOf(b).var\0"), Factory::new_string_from_static_chars::<10>(factory, rt::literal(b"proto_str\0"), AllocationType::Young))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<68, Handle<Smi>>(rt::literal(b"var n = 'name';\nreturn { [n]: 'val', get a() { return 987 } }['a'];\0"), handle::<TaggedSmi, Smi>(Smi::from_int(987), TestWithIsolate::i_isolate(this as *const TestWithIsolate))))];
        let mut i: usize = 0;
        while i < arraysize!(literals) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut literals as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut literals as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *literals[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_OBJECT_LITERALS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_object_literals_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_OBJECT_LITERALS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterObjectLiterals".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2275)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2275), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2275), UniquePtrInterpreterTestInterpreterObjectLiteralsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterObjectLiteralsTest>, UniquePtrInterpreterTestInterpreterObjectLiteralsTest>(TestFactoryImpl::<InterpreterTestInterpreterObjectLiteralsTest>::new_interpreter_test_interpreter_object_literals_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterObjectLiteralsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_OBJECT_LITERALS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterObjectLiteralsTestVtable {
        destroy: InterpreterTestInterpreterObjectLiteralsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterObjectLiteralsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterObjectLiteralsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConstructTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterConstructTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut source = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str(t_2.p(), c"function counter() { this.count = 0; }\nfunction ".as_ptr(), {
                InterpreterTester::function_name(t.p());
                t.live()
            });
            add_str_string(
                &raw mut source,
                t_2.live(),
                c"() {\n  var c = new counter();\n  return c.count;\n}".as_ptr(),
            );
        }
        let _source = rt::guard(&raw mut source);
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                string::c_str(&raw const source),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
        let return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
        );
        let _cmp =
            cmp_eq_impl_smi_smi(cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()), Smi::zero());
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::zero()");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONSTRUCT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_construct_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONSTRUCT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterConstruct".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2324)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2324), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2324), UniquePtrInterpreterTestInterpreterConstructTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterConstructTest>, UniquePtrInterpreterTestInterpreterConstructTest>(TestFactoryImpl::<InterpreterTestInterpreterConstructTest>::new_interpreter_test_interpreter_construct_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterConstructTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_CONSTRUCT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterConstructTestVtable {
        destroy: InterpreterTestInterpreterConstructTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterConstructTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterConstructTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConstructWithArgumentTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterConstructWithArgumentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut source = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str(t_2.p(), c"function counter(arg0) { this.count = 17; this.x = arg0; }\nfunction ".as_ptr(), {
                InterpreterTester::function_name(t.p());
                t.live()
            });
            add_str_string(&raw mut source, t_2.live(), c"() {\n  var c = new counter(3);\n  return c.x;\n}".as_ptr());
        }
        let _source = rt::guard(&raw mut source);
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                string::c_str(&raw const source),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
        let return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(3),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(3)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONSTRUCT_WITH_ARGUMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_construct_with_argument_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONSTRUCT_WITH_ARGUMENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterConstructWithArgument".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                2340,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                2340,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                2340,
            ),
            UniquePtrInterpreterTestInterpreterConstructWithArgumentTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterConstructWithArgumentTest>,
                    UniquePtrInterpreterTestInterpreterConstructWithArgumentTest,
                >(TestFactoryImpl::<
                    InterpreterTestInterpreterConstructWithArgumentTest,
                >::new_interpreter_test_interpreter_construct_with_argument_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterTestInterpreterConstructWithArgumentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_CONSTRUCT_WITH_ARGUMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterConstructWithArgumentTestVtable {
        destroy: InterpreterTestInterpreterConstructWithArgumentTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterConstructWithArgumentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterConstructWithArgumentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConstructWithArgumentsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterConstructWithArgumentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut source = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str(
                t_2.p(),
                c"function counter(arg0, arg1) {\n  this.count = 7; this.x = arg0; this.y = arg1;\n}\nfunction "
                    .as_ptr(),
                {
                    InterpreterTester::function_name(t.p());
                    t.live()
                },
            );
            add_str_string(
                &raw mut source,
                t_2.live(),
                c"() {\n  var c = new counter(3, 5);\n  return c.count + c.x + c.y;\n}".as_ptr(),
            );
        }
        let _source = rt::guard(&raw mut source);
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                string::c_str(&raw const source),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
        let return_val = DirectHandle::<Object>::from_handle(
            InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_smi_smi(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
            Smi::from_int(15),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(15)");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONSTRUCT_WITH_ARGUMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_construct_with_arguments_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONSTRUCT_WITH_ARGUMENTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterConstructWithArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                2356,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                2356,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                2356,
            ),
            UniquePtrInterpreterTestInterpreterConstructWithArgumentsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterConstructWithArgumentsTest>,
                    UniquePtrInterpreterTestInterpreterConstructWithArgumentsTest,
                >(TestFactoryImpl::<
                    InterpreterTestInterpreterConstructWithArgumentsTest,
                >::new_interpreter_test_interpreter_construct_with_arguments_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterTestInterpreterConstructWithArgumentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_CONSTRUCT_WITH_ARGUMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterConstructWithArgumentsTestVtable {
        destroy: InterpreterTestInterpreterConstructWithArgumentsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterConstructWithArgumentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterConstructWithArgumentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterContextVariablesTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterContextVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(unique_vars = ostringstream::construct());
        for i in 0..250i32 {
            print_str(
                ostream::shl_i32(print_str(unique_vars as *mut ostream, c"var a".as_ptr()), i),
                c" = 0;".as_ptr(),
            );
        }
        rt::local!(context_vars, [pair<string, Handle<Object>>; 6]);
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            let mut t_4 = rt::room!(Handle<Smi>);
            rt::temp!(t_10, pair<string, Handle<Smi>>);
            let mut t_5 = make_pair_i8::<44, Handle<Smi>>(
                rt::literal(b"var a; (function() { a = 1; })(); return a;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            );
            *(context_vars as *mut pair<string, Handle<Object>>) =
                pair::<string, Handle<Object>>::from_pair(&raw mut t_5);
            let mut t_6 = make_pair_i8::<45, Handle<Smi>>(
                rt::literal(b"var a = 10; (function() { a; })(); return a;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(10), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            );
            *(context_vars as *mut pair<string, Handle<Object>>).add(1) =
                pair::<string, Handle<Object>>::from_pair(&raw mut t_6);
            let mut t_7 = make_pair_i8::<65, Handle<Smi>>(
                rt::literal(b"var a = 20; var b = 30;\nreturn (function() { return a + b; })();\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(50), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            );
            *(context_vars as *mut pair<string, Handle<Object>>).add(2) =
                pair::<string, Handle<Object>>::from_pair(&raw mut t_7);
            let mut t_8 = make_pair_i8::<81, Handle<Smi>>(
                rt::literal(b"'use strict'; let a = 1;\n{ let b = 2; return (function() { return a + b; })(); }\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(3), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            );
            *(context_vars as *mut pair<string, Handle<Object>>).add(3) =
                pair::<string, Handle<Object>>::from_pair(&raw mut t_8);
            let mut t_9 = make_pair_i8::<89, Handle<Smi>>(
                rt::literal(
                    b"'use strict'; let a = 10;\n{ let b = 20; var c = function() { [a, b] };\n  return a + b; }\0",
                ),
                handle::<TaggedSmi, Smi>(Smi::from_int(30), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            );
            *(context_vars as *mut pair<string, Handle<Object>>).add(4) =
                pair::<string, Handle<Object>>::from_pair(&raw mut t_9);
            make_pair_3::<string, Handle<Smi>, *mut string>(
                t_10.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str(t_3.p(), c"'use strict';".as_ptr(), {
                                ostringstream::str(t.p(), unique_vars);
                                t.live()
                            });
                            t_3.live()
                        },
                        c"eval(); var b = 100; return b;".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    t_4 = handle::<TaggedSmi, Smi>(
                        Smi::from_int(100),
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    );
                    &raw mut t_4
                },
            );
            *(context_vars as *mut pair<string, Handle<Object>>).add(5) =
                pair::<string, Handle<Object>>::from_pair_smi(t_10.live());
        }
        let _context_vars = rt::guard(context_vars);
        let mut i: usize = 0;
        while i < rt::len(context_vars) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(string::c_str(
                        &raw const (*(context_vars as *mut pair<string, Handle<Object>>).add(i)).first
                    ))
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(context_vars as *mut pair<string, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *context_vars[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONTEXT_VARIABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_context_variables_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONTEXT_VARIABLES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterContextVariables".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2374)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2374), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2374), UniquePtrInterpreterTestInterpreterContextVariablesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterContextVariablesTest>, UniquePtrInterpreterTestInterpreterContextVariablesTest>(TestFactoryImpl::<InterpreterTestInterpreterContextVariablesTest>::new_interpreter_test_interpreter_context_variables_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterContextVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_CONTEXT_VARIABLES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterContextVariablesTestVtable {
        destroy: InterpreterTestInterpreterContextVariablesTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterContextVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterContextVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterContextParametersTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterContextParametersTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut context_params: [pair<*const i8, Handle<Object>>; 3] = [
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<40, Handle<Smi>>(
                rt::literal(b"return (function() { return arg1; })();\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<43, Handle<Smi>>(
                rt::literal(b"(function() { arg1 = 4; })(); return arg1;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(4), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<53, Handle<Smi>>(
                rt::literal(b"(function() { arg3 = arg2 - arg1; })(); return arg3;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(context_params) {
            {
                let mut source = rt::room!(string);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_4, string);
                    add_str_string(
                        t_4.p(),
                        {
                            add_str_string(
                                t_2.p(),
                                {
                                    add_str(t_3.p(), c"function ".as_ptr(), {
                                        InterpreterTester::function_name(t.p());
                                        t.live()
                                    });
                                    t_3.live()
                                },
                                c"(arg1, arg2, arg3) {".as_ptr(),
                            );
                            t_2.live()
                        },
                        (*(&raw mut context_params as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                    );
                    add_str_string(&raw mut source, t_4.live(), c"}".as_ptr());
                }
                let _source = rt::guard(&raw mut source);
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(&raw const source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiverObjectHandleObject);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiverObjectHandleObject, 3>(
                    &raw mut callable,
                    tester,
                );
                let a1 = Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(1),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ));
                let a2 = Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(2),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ));
                let a3 = Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(3),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ));
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiverObjectHandleObject::call(&raw mut callable, a1, a2, a3)
                        .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut context_params as *mut pair<*const i8, Handle<Object>>).add(i))
                            .second
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *context_params[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONTEXT_PARAMETERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_context_parameters_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONTEXT_PARAMETERS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterContextParameters".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2410)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2410), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2410), UniquePtrInterpreterTestInterpreterContextParametersTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterContextParametersTest>, UniquePtrInterpreterTestInterpreterContextParametersTest>(TestFactoryImpl::<InterpreterTestInterpreterContextParametersTest>::new_interpreter_test_interpreter_context_parameters_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterContextParametersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_CONTEXT_PARAMETERS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterContextParametersTestVtable {
        destroy: InterpreterTestInterpreterContextParametersTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterContextParametersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterContextParametersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterOuterContextVariablesTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterOuterContextVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut context_vars: [pair<*const i8, Handle<Object>>; 2] = [
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<28, Handle<Smi>>(
                rt::literal(b"return outerVar * innerArg;\0"),
                handle::<TaggedSmi, Smi>(
                    Smi::from_int(200),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<37, Handle<Smi>>(
                rt::literal(b"outerVar = innerArg; return outerVar\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(20), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
        ];
        rt::scoped!(
            string,
            header = string::with_s(
                c"function Outer() {  var outerVar = 10;  function Inner(innerArg) {    this.innerFunc = function() { "
                    .as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(string, footer = string::with_s(c"  }}  this.getInnerFunc = function() { return new Inner(20).innerFunc; }}var f = new Outer().getInnerFunc();".as_ptr(), rt::zeroed!(allocator<i8>)));
        let mut i: usize = 0;
        while i < arraysize!(context_vars) {
            {
                let mut source = rt::room!(string);
                {
                    rt::temp!(t, string);
                    add_copy_copy_str(
                        t.p(),
                        &raw const header,
                        (*(&raw mut context_vars as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                    );
                    add_copy(&raw mut source, t.live(), &raw const footer);
                }
                let _source = rt::guard(&raw mut source);
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(&raw const source),
                        c"*".as_ptr()
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut context_vars as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *context_vars[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_OUTER_CONTEXT_VARIABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_outer_context_variables_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_OUTER_CONTEXT_VARIABLES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterOuterContextVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                2436,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                2436,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                2436,
            ),
            UniquePtrInterpreterTestInterpreterOuterContextVariablesTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterOuterContextVariablesTest>,
                    UniquePtrInterpreterTestInterpreterOuterContextVariablesTest,
                >(TestFactoryImpl::<
                    InterpreterTestInterpreterOuterContextVariablesTest,
                >::new_interpreter_test_interpreter_outer_context_variables_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterTestInterpreterOuterContextVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_OUTER_CONTEXT_VARIABLES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterOuterContextVariablesTestVtable {
        destroy: InterpreterTestInterpreterOuterContextVariablesTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterOuterContextVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterOuterContextVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCommaTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterCommaTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut literals: [pair<*const i8, Handle<Object>>; 6] = [
            pair::<*const i8, Handle<Object>>::from_pair_undefined(make_pair_i8::<21, Handle<Undefined>>(
                rt::literal(b"var a; return 0, a;\n\0"),
                FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<21, Handle<Smi>>(
                rt::literal(b"return 'a', 2.2, 3;\n\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(3), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<23, Handle<String>>(
                rt::literal(b"return 'a', 'b', 'c';\n\0"),
                Factory::new_string_from_static_chars::<2>(factory, rt::literal(b"c\0"), AllocationType::Young),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_number(make_pair_i8::<23, Handle<Number>>(
                rt::literal(b"return 3.2, 2.3, 4.5;\n\0"),
                FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 4.5),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<36, Handle<Smi>>(
                rt::literal(b"var a = 10; return b = a, b = b+1;\n\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(11), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<44, Handle<Smi>>(
                rt::literal(b"var a = 10; return b = a, b = b+1, b + 10;\n\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(21), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(literals) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut literals as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut literals as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *literals[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COMMA_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_comma_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COMMA_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterComma".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                2465,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                2465,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                2465,
            ),
            UniquePtrInterpreterTestInterpreterCommaTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterCommaTest>,
                    UniquePtrInterpreterTestInterpreterCommaTest,
                >(
                    TestFactoryImpl::<InterpreterTestInterpreterCommaTest>::new_interpreter_test_interpreter_comma_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterTestInterpreterCommaTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_COMMA_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterCommaTestVtable {
        destroy: InterpreterTestInterpreterCommaTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterCommaTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterCommaTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLogicalOrTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLogicalOrTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut literals: [pair<*const i8, Handle<Object>>; 6] = [
            pair::<*const i8, Handle<Object>>::from_pair_undefined(make_pair_i8::<26, Handle<Undefined>>(
                rt::literal(b"var a, b; return a || b;\n\0"),
                FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<31, Handle<Smi>>(
                rt::literal(b"var a, b = 10; return a || b;\n\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(10), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<37, Handle<String>>(
                rt::literal(b"var a = '0', b = 10; return a || b;\n\0"),
                Factory::new_string_from_static_chars::<2>(factory, rt::literal(b"0\0"), AllocationType::Young),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_number(make_pair_i8::<18, Handle<Number>>(
                rt::literal(b"return 0 || 3.2;\n\0"),
                FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 3.2),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<18, Handle<String>>(
                rt::literal(b"return 'a' || 0;\n\0"),
                Factory::new_string_from_static_chars::<2>(factory, rt::literal(b"a\0"), AllocationType::Young),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_true(make_pair_i8::<44, Handle<True>>(
                rt::literal(b"var a = '0', b = 10; return (a == 0) || b;\n\0"),
                FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(literals) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut literals as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut literals as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *literals[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOGICAL_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_logical_or_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOGICAL_OR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLogicalOr".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2490)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2490), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2490), UniquePtrInterpreterTestInterpreterLogicalOrTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLogicalOrTest>, UniquePtrInterpreterTestInterpreterLogicalOrTest>(TestFactoryImpl::<InterpreterTestInterpreterLogicalOrTest>::new_interpreter_test_interpreter_logical_or_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLogicalOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOGICAL_OR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLogicalOrTestVtable {
        destroy: InterpreterTestInterpreterLogicalOrTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLogicalOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLogicalOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLogicalAndTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLogicalAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut literals: [pair<*const i8, Handle<Object>>; 8] = [
            pair::<*const i8, Handle<Object>>::from_pair_undefined(make_pair_i8::<31, Handle<Undefined>>(
                rt::literal(b"var a, b = 10; return a && b;\n\0"),
                FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<39, Handle<Smi>>(
                rt::literal(b"var a = 0, b = 10; return a && b / a;\n\0"),
                handle::<TaggedSmi, Smi>(Smi::zero(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<37, Handle<Smi>>(
                rt::literal(b"var a = '0', b = 10; return a && b;\n\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(10), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<20, Handle<Smi>>(
                rt::literal(b"return 0.0 && 3.2;\n\0"),
                handle::<TaggedSmi, Smi>(Smi::zero(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<20, Handle<String>>(
                rt::literal(b"return 'a' && 'b';\n\0"),
                Factory::new_string_from_static_chars::<2>(factory, rt::literal(b"b\0"), AllocationType::Young),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<30, Handle<String>>(
                rt::literal(b"return 'a' && 0 || 'b', 'c';\n\0"),
                Factory::new_string_from_static_chars::<2>(factory, rt::literal(b"c\0"), AllocationType::Young),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<43, Handle<Smi>>(
                rt::literal(b"var x = 1, y = 3; return x && 0 + 1 || y;\n\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_true(make_pair_i8::<53, Handle<True>>(
                rt::literal(b"var x = 1, y = 3; return (x == 1) && (3 == 3) || y;\n\0"),
                FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(literals) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut literals as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut literals as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *literals[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOGICAL_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_logical_and_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOGICAL_AND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLogicalAnd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2515)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2515), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2515), UniquePtrInterpreterTestInterpreterLogicalAndTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLogicalAndTest>, UniquePtrInterpreterTestInterpreterLogicalAndTest>(TestFactoryImpl::<InterpreterTestInterpreterLogicalAndTest>::new_interpreter_test_interpreter_logical_and_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLogicalAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOGICAL_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLogicalAndTestVtable {
        destroy: InterpreterTestInterpreterLogicalAndTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLogicalAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLogicalAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterTryCatchTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterTryCatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut catches: [pair<*const i8, Handle<Object>>; 4] = [pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<55, Handle<Smi>>(rt::literal(b"var a = 1; try { a = 2 } catch(e) { a = 3 }; return a;\0"), handle::<TaggedSmi, Smi>(Smi::from_int(2), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<53, Handle<Smi>>(rt::literal(b"var a; try { undef.x } catch(e) { a = 2 }; return a;\0"), handle::<TaggedSmi, Smi>(Smi::from_int(2), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<57, Handle<Smi>>(rt::literal(b"var a; try { throw 1 } catch(e) { a = e + 2 }; return a;\0"), handle::<TaggedSmi, Smi>(Smi::from_int(3), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<103, Handle<Smi>>(rt::literal(b"var a; try { throw 1 } catch(e) { a = e + 2 };       try { throw a } catch(e) { a = e + 3 }; return a;\0"), handle::<TaggedSmi, Smi>(Smi::from_int(6), TestWithIsolate::i_isolate(this as *const TestWithIsolate))))];
        let mut i: usize = 0;
        while i < arraysize!(catches) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut catches as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut catches as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *catches[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_TRY_CATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_try_catch_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_TRY_CATCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterTryCatch".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2545)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2545), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2545), UniquePtrInterpreterTestInterpreterTryCatchTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterTryCatchTest>, UniquePtrInterpreterTestInterpreterTryCatchTest>(TestFactoryImpl::<InterpreterTestInterpreterTryCatchTest>::new_interpreter_test_interpreter_try_catch_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterTryCatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_TRY_CATCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterTryCatchTestVtable {
        destroy: InterpreterTestInterpreterTryCatchTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterTryCatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterTryCatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterTryFinallyTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterTryFinallyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut finallies: [pair<*const i8, Handle<Object>>; 9] = [pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<64, Handle<String>>(rt::literal(b"var a = 1; try { a = a + 1; } finally { a = a + 2; }; return a;\0"), Factory::new_string_from_static_chars::<3>(factory, rt::literal(b"R4\0"), AllocationType::Young))), pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<66, Handle<String>>(rt::literal(b"var a = 1; try { a = 2; return 23; } finally { a = 3 }; return a;\0"), Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"R23\0"), AllocationType::Young))), pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<65, Handle<String>>(rt::literal(b"var a = 1; try { a = 2; throw 23; } finally { a = 3 }; return a;\0"), Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"E23\0"), AllocationType::Young))), pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<59, Handle<String>>(rt::literal(b"var a = 1; try { a = 2; throw 23; } finally { return a; };\0"), Factory::new_string_from_static_chars::<3>(factory, rt::literal(b"R2\0"), AllocationType::Young))), pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<59, Handle<String>>(rt::literal(b"var a = 1; try { a = 2; throw 23; } finally { throw 42; };\0"), Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"E42\0"), AllocationType::Young))), pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<103, Handle<String>>(rt::literal(b"var a = 1; for (var i = 10; i < 20; i += 5) {  try { a = 2; break; } finally { a = 3; }} return a + i;\0"), Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"R13\0"), AllocationType::Young))), pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<106, Handle<String>>(rt::literal(b"var a = 1; for (var i = 10; i < 20; i += 5) {  try { a = 2; continue; } finally { a = 3; }} return a + i;\0"), Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"R23\0"), AllocationType::Young))), pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<104, Handle<String>>(rt::literal(b"var a = 1; try { a = 2;  try { a = 3; throw 23; } finally { a = 4; }} catch(e) { a = a + e; } return a;\0"), Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"R27\0"), AllocationType::Young))), pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<152, Handle<String>>(rt::literal(b"var func_name;function tcf2(a) {  try { throw new Error('boom');}   catch(e) {return 153; }   finally {func_name = tcf2.name;}}tcf2();return func_name;\0"), Factory::new_string_from_static_chars::<6>(factory, rt::literal(b"Rtcf2\0"), AllocationType::Young)))];
        let try_wrapper: *const i8 = c"(function() { try { return 'R' + f() } catch(e) { return 'E' + e }})()".as_ptr();
        let mut i: usize = 0;
        while i < arraysize!(finallies) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut finallies as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                {
                    rt::temp!(t, InterpreterCallableUndefinedReceiver);
                    InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(t.p(), tester);
                    t.live();
                }
                let wrapped =
                    Utils::open_direct_handle_data(Local::<Value>::deref(&compile_run(try_wrapper)) as *const Data);
                check!(
                    Object::same_value(
                        wrapped.deref_object(),
                        (*(&raw mut finallies as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*wrapped, *finallies[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_TRY_FINALLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_try_finally_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_TRY_FINALLY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterTryFinally".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2568)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2568), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2568), UniquePtrInterpreterTestInterpreterTryFinallyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterTryFinallyTest>, UniquePtrInterpreterTestInterpreterTryFinallyTest>(TestFactoryImpl::<InterpreterTestInterpreterTryFinallyTest>::new_interpreter_test_interpreter_try_finally_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterTryFinallyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_TRY_FINALLY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterTryFinallyTestVtable {
        destroy: InterpreterTestInterpreterTryFinallyTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterTryFinallyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterTryFinallyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterThrowTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterThrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut throws: [pair<*const i8, Handle<Object>>; 6] = [
            pair::<*const i8, Handle<Object>>::from_pair_undefined(make_pair_i8::<18, Handle<Undefined>>(
                rt::literal(b"throw undefined;\n\0"),
                FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<10, Handle<Smi>>(
                rt::literal(b"throw 1;\n\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<16, Handle<String>>(
                rt::literal(b"throw 'Error';\n\0"),
                Factory::new_string_from_static_chars::<6>(factory, rt::literal(b"Error\0"), AllocationType::Young),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<41, Handle<String>>(
                rt::literal(b"var a = true; if (a) { throw 'Error'; }\n\0"),
                Factory::new_string_from_static_chars::<6>(factory, rt::literal(b"Error\0"), AllocationType::Young),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_undefined(make_pair_i8::<42, Handle<Undefined>>(
                rt::literal(b"var a = false; if (a) { throw 'Error'; }\n\0"),
                FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<32, Handle<String>>(
                rt::literal(b"throw 'Error1'; throw 'Error2'\n\0"),
                Factory::new_string_from_static_chars::<7>(factory, rt::literal(b"Error1\0"), AllocationType::Young),
            )),
        ];
        let try_wrapper: *const i8 = c"(function() { try { f(); } catch(e) { return e; }})()".as_ptr();
        let mut i: usize = 0;
        while i < arraysize!(throws) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut throws as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                {
                    rt::temp!(t, InterpreterCallableUndefinedReceiver);
                    InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(t.p(), tester);
                    t.live();
                }
                let thrown_obj =
                    Utils::open_direct_handle_data(Local::<Value>::deref(&compile_run(try_wrapper)) as *const Data);
                check!(
                    Object::same_value(
                        thrown_obj.deref_object(),
                        (*(&raw mut throws as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*thrown_obj, *throws[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_THROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_throw_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_THROW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                2623,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                2623,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                2623,
            ),
            UniquePtrInterpreterTestInterpreterThrowTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterThrowTest>,
                    UniquePtrInterpreterTestInterpreterThrowTest,
                >(
                    TestFactoryImpl::<InterpreterTestInterpreterThrowTest>::new_interpreter_test_interpreter_throw_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterTestInterpreterThrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_THROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterThrowTestVtable {
        destroy: InterpreterTestInterpreterThrowTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterThrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterThrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCountOperatorsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterCountOperatorsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut count_ops: [pair<*const i8, Handle<Object>>; 21] = [
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<23, Handle<Smi>>(
                rt::literal(b"var a = 1; return ++a;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(2), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<23, Handle<Smi>>(
                rt::literal(b"var a = 1; return a++;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<23, Handle<Smi>>(
                rt::literal(b"var a = 5; return --a;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(4), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<23, Handle<Smi>>(
                rt::literal(b"var a = 5; return a--;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(5), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_heap_number(make_pair_i8::<25, Handle<HeapNumber>>(
                rt::literal(b"var a = 5.2; return --a;\0"),
                FactoryBase::<Factory>::new_heap_number_young(factory as *mut FactoryBase<Factory>, 4.2),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_heap_number(make_pair_i8::<30, Handle<HeapNumber>>(
                rt::literal(b"var a = 'string'; return ++a;\0"),
                FactoryBase::<Factory>::nan_value(factory as *mut FactoryBase<Factory>),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_heap_number(make_pair_i8::<30, Handle<HeapNumber>>(
                rt::literal(b"var a = 'string'; return a--;\0"),
                FactoryBase::<Factory>::nan_value(factory as *mut FactoryBase<Factory>),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<26, Handle<Smi>>(
                rt::literal(b"var a = true; return ++a;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(2), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<27, Handle<Smi>>(
                rt::literal(b"var a = false; return a--;\0"),
                handle::<TaggedSmi, Smi>(Smi::zero(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<37, Handle<Smi>>(
                rt::literal(b"var a = { val: 11 }; return ++a.val;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(12), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<37, Handle<Smi>>(
                rt::literal(b"var a = { val: 11 }; return a.val--;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(11), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<37, Handle<Smi>>(
                rt::literal(b"var a = { val: 11 }; return ++a.val;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(12), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<57, Handle<Smi>>(
                rt::literal(b"var name = 'val'; var a = { val: 22 }; return --a[name];\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(21), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<57, Handle<Smi>>(
                rt::literal(b"var name = 'val'; var a = { val: 22 }; return a[name]++;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(22), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<49, Handle<Smi>>(
                rt::literal(b"var a = 1; (function() { a = 2 })(); return ++a;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(3), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<49, Handle<Smi>>(
                rt::literal(b"var a = 1; (function() { a = 2 })(); return a--;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(2), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<36, Handle<Smi>>(
                rt::literal(b"var i = 5; while(i--) {}; return i;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(-1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<53, Handle<Smi>>(
                rt::literal(b"var i = 1; if(i--) { return 1; } else { return 2; };\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<43, Handle<Smi>>(
                rt::literal(b"var i = -2; do {} while(i++) {}; return i;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<38, Handle<Smi>>(
                rt::literal(b"var i = -1; for(; i++; ) {}; return i\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<70, Handle<Smi>>(
                rt::literal(b"var i = 20; switch(i++) {\n  case 20: return 1;\n  default: return 2;\n}\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(count_ops) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut count_ops as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut count_ops as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *count_ops[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COUNT_OPERATORS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_count_operators_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COUNT_OPERATORS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterCountOperators".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2652)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2652), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2652), UniquePtrInterpreterTestInterpreterCountOperatorsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterCountOperatorsTest>, UniquePtrInterpreterTestInterpreterCountOperatorsTest>(TestFactoryImpl::<InterpreterTestInterpreterCountOperatorsTest>::new_interpreter_test_interpreter_count_operators_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterCountOperatorsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_COUNT_OPERATORS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterCountOperatorsTestVtable {
        destroy: InterpreterTestInterpreterCountOperatorsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterCountOperatorsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterCountOperatorsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterGlobalCountOperatorsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterGlobalCountOperatorsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut count_ops: [pair<*const i8, Handle<Object>>; 6] = [
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<50, Handle<Smi>>(
                rt::literal(b"var global = 100;function f(){ return ++global; }\0"),
                handle::<TaggedSmi, Smi>(
                    Smi::from_int(101),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<51, Handle<Smi>>(
                rt::literal(b"var global = 100; function f(){ return --global; }\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(99), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<51, Handle<Smi>>(
                rt::literal(b"var global = 100; function f(){ return global++; }\0"),
                handle::<TaggedSmi, Smi>(
                    Smi::from_int(100),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<57, Handle<Smi>>(
                rt::literal(b"unallocated = 200; function f(){ return ++unallocated; }\0"),
                handle::<TaggedSmi, Smi>(
                    Smi::from_int(201),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<57, Handle<Smi>>(
                rt::literal(b"unallocated = 200; function f(){ return --unallocated; }\0"),
                handle::<TaggedSmi, Smi>(
                    Smi::from_int(199),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<57, Handle<Smi>>(
                rt::literal(b"unallocated = 200; function f(){ return unallocated++; }\0"),
                handle::<TaggedSmi, Smi>(
                    Smi::from_int(200),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(count_ops) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        (*(&raw mut count_ops as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut count_ops as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *count_ops[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_GLOBAL_COUNT_OPERATORS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_global_count_operators_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_GLOBAL_COUNT_OPERATORS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterGlobalCountOperators".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2710)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2710), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2710), UniquePtrInterpreterTestInterpreterGlobalCountOperatorsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterGlobalCountOperatorsTest>, UniquePtrInterpreterTestInterpreterGlobalCountOperatorsTest>(TestFactoryImpl::<InterpreterTestInterpreterGlobalCountOperatorsTest>::new_interpreter_test_interpreter_global_count_operators_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterGlobalCountOperatorsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_GLOBAL_COUNT_OPERATORS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterGlobalCountOperatorsTestVtable {
        destroy: InterpreterTestInterpreterGlobalCountOperatorsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterGlobalCountOperatorsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterGlobalCountOperatorsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCompoundExpressionsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterCompoundExpressionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut compound_expr: [pair<*const i8, Handle<Object>>; 5] = [
            make_pair_i8::<29, Handle<Object>>(
                rt::literal(b"var a = 1; a += 2; return a;\0"),
                Handle::<Object>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::from_int(3).base),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
            ),
            make_pair_i8::<30, Handle<Object>>(
                rt::literal(b"var a = 10; a /= 2; return a;\0"),
                Handle::<Object>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::from_int(5).base),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
            ),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<38, Handle<String>>(
                rt::literal(b"var a = 'test'; a += 'ing'; return a;\0"),
                Factory::new_string_from_static_chars::<8>(factory, rt::literal(b"testing\0"), AllocationType::Young),
            )),
            make_pair_i8::<46, Handle<Object>>(
                rt::literal(b"var a = { val: 2 }; a.val *= 2; return a.val;\0"),
                Handle::<Object>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::from_int(4).base),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
            ),
            make_pair_i8::<58, Handle<Object>>(
                rt::literal(b"var a = 1; (function f() { a = 2; })(); a += 24;return a;\0"),
                Handle::<Object>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::from_int(26).base),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(compound_expr) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut compound_expr as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut compound_expr as *mut pair<*const i8, Handle<Object>>).add(i))
                            .second
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *compound_expr[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COMPOUND_EXPRESSIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_compound_expressions_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COMPOUND_EXPRESSIONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterCompoundExpressions".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2735)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2735), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2735), UniquePtrInterpreterTestInterpreterCompoundExpressionsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterCompoundExpressionsTest>, UniquePtrInterpreterTestInterpreterCompoundExpressionsTest>(TestFactoryImpl::<InterpreterTestInterpreterCompoundExpressionsTest>::new_interpreter_test_interpreter_compound_expressions_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterCompoundExpressionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_COMPOUND_EXPRESSIONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterCompoundExpressionsTestVtable {
        destroy: InterpreterTestInterpreterCompoundExpressionsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterCompoundExpressionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterCompoundExpressionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterGlobalCompoundExpressionsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterGlobalCompoundExpressionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut compound_expr: [pair<*const i8, Handle<Object>>; 2] = [
            make_pair_i8::<63, Handle<Object>>(
                rt::literal(b"var global = 100;function f() { global += 20; return global; }\0"),
                Handle::<Object>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::from_int(120).base),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
            ),
            make_pair_i8::<74, Handle<Object>>(
                rt::literal(b"unallocated = 100;function f() { unallocated -= 20; return unallocated; }\0"),
                Handle::<Object>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::from_int(80).base),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(compound_expr) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        (*(&raw mut compound_expr as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut compound_expr as *mut pair<*const i8, Handle<Object>>).add(i))
                            .second
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *compound_expr[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_GLOBAL_COMPOUND_EXPRESSIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_global_compound_expressions_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_GLOBAL_COMPOUND_EXPRESSIONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterGlobalCompoundExpressions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                2763,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                2763,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                2763,
            ),
            UniquePtrInterpreterTestInterpreterGlobalCompoundExpressionsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterGlobalCompoundExpressionsTest>,
                    UniquePtrInterpreterTestInterpreterGlobalCompoundExpressionsTest,
                >(TestFactoryImpl::<
                    InterpreterTestInterpreterGlobalCompoundExpressionsTest,
                >::new_interpreter_test_interpreter_global_compound_expressions_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterTestInterpreterGlobalCompoundExpressionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_GLOBAL_COMPOUND_EXPRESSIONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterGlobalCompoundExpressionsTestVtable {
        destroy: InterpreterTestInterpreterGlobalCompoundExpressionsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterGlobalCompoundExpressionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterGlobalCompoundExpressionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCreateArgumentsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterCreateArgumentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        // Check arguments are mapped in sloppy mode and unmapped in strict.
        // Check arguments for duplicate parameters in sloppy mode.
        // check rest parameters
        let mut create_args: [pair<*const i8, i32>; 17] = [
            make_pair_i8::<38, i32>(rt::literal(b"function f() { return arguments[0]; }\0"), 0),
            make_pair_i8::<39, i32>(rt::literal(b"function f(a) { return arguments[0]; }\0"), 0),
            make_pair_i8::<38, i32>(rt::literal(b"function f() { return arguments[2]; }\0"), 2),
            make_pair_i8::<39, i32>(rt::literal(b"function f(a) { return arguments[2]; }\0"), 2),
            make_pair_i8::<48, i32>(rt::literal(b"function f(a, b, c, d) { return arguments[2]; }\0"), 2),
            make_pair_i8::<52, i32>(rt::literal(b"function f(a) {'use strict'; return arguments[0]; }\0"), 0),
            make_pair_i8::<61, i32>(rt::literal(b"function f(a, b, c, d) {'use strict'; return arguments[2]; }\0"), 2),
            make_pair_i8::<56, i32>(rt::literal(b"function f(a, b, c, d) {  c = b; return arguments[2]; }\0"), 1),
            make_pair_i8::<70, i32>(
                rt::literal(b"function f(a, b, c, d) {  'use strict'; c = b; return arguments[2]; }\0"),
                2,
            ),
            make_pair_i8::<45, i32>(rt::literal(b"function f(a, a, b) { return arguments[1]; }\0"), 1),
            make_pair_i8::<50, i32>(rt::literal(b"function f(...restArray) { return restArray[0]; }\0"), 0),
            make_pair_i8::<53, i32>(rt::literal(b"function f(a, ...restArray) { return restArray[0]; }\0"), 1),
            make_pair_i8::<53, i32>(rt::literal(b"function f(a, ...restArray) { return arguments[0]; }\0"), 0),
            make_pair_i8::<53, i32>(rt::literal(b"function f(a, ...restArray) { return arguments[1]; }\0"), 1),
            make_pair_i8::<53, i32>(rt::literal(b"function f(a, ...restArray) { return restArray[1]; }\0"), 2),
            make_pair_i8::<53, i32>(rt::literal(b"function f(a, ...arguments) { return arguments[0]; }\0"), 1),
            make_pair_i8::<56, i32>(rt::literal(b"function f(a, b, ...restArray) { return restArray[0]; }\0"), 2),
        ];
        // Test passing no arguments.
        let mut i: usize = 0;
        while i < arraysize!(create_args) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        (*(&raw mut create_args as *mut pair<*const i8, i32>).add(i)).first,
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_val = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    return_val.is_identical_to::<Undefined>(FactoryBase::<Factory>::undefined_value(
                        factory as *mut FactoryBase<Factory>
                    )),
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
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        (*(&raw mut create_args as *mut pair<*const i8, i32>).add(i)).first,
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiverObject);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiverObject, 1>(
                    &raw mut callable,
                    tester,
                );
                let return_val = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiverObject::call(
                        &raw mut callable,
                        Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                            Smi::from_int(40),
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        )),
                    )
                    .to_handle_checked(),
                );
                if (*(&raw mut create_args as *mut pair<*const i8, i32>).add(i)).second == 0 {
                    let _cmp = cmp_eq_impl_smi_smi(
                        cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()),
                        Smi::from_int(40),
                    );
                    rt::check!(_cmp, v8_fatal, c"Cast<Smi>(*return_val) == Smi::FromInt(40)");
                } else {
                    check!(
                        return_val.is_identical_to::<Undefined>(FactoryBase::<Factory>::undefined_value(
                            factory as *mut FactoryBase<Factory>
                        )),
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
                    Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                        Smi::from_int(40),
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    )),
                    Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                        Smi::from_int(60),
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    )),
                    Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                        Smi::from_int(80),
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    )),
                ];
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        (*(&raw mut create_args as *mut pair<*const i8, i32>).add(i)).first,
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiverObjectHandleObject);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiverObjectHandleObject, 3>(
                    &raw mut callable,
                    tester,
                );
                let return_val = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiverObjectHandleObject::call(
                        &raw mut callable,
                        args[0],
                        args[1],
                        args[2],
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_val.deref_object(),
                        (*(&raw mut args as *mut Handle<Object>)
                            .offset((*(&raw mut create_args as *mut pair<*const i8, i32>).add(i)).second as isize))
                        .deref_object()
                    ),
                    c"Object::SameValue(*return_val, *args[create_args[i].second])"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CREATE_ARGUMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_create_arguments_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CREATE_ARGUMENTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterCreateArguments".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2782)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2782), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2782), UniquePtrInterpreterTestInterpreterCreateArgumentsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterCreateArgumentsTest>, UniquePtrInterpreterTestInterpreterCreateArgumentsTest>(TestFactoryImpl::<InterpreterTestInterpreterCreateArgumentsTest>::new_interpreter_test_interpreter_create_arguments_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterCreateArgumentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_CREATE_ARGUMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterCreateArgumentsTestVtable {
        destroy: InterpreterTestInterpreterCreateArgumentsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterCreateArgumentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterCreateArgumentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConditionalTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterConditionalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut conditional: [pair<*const i8, Handle<Object>>; 8] = [
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<21, Handle<Smi>>(
                rt::literal(b"return true ? 2 : 3;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(2), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<22, Handle<Smi>>(
                rt::literal(b"return false ? 2 : 3;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(3), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<31, Handle<Smi>>(
                rt::literal(b"var a = 1; return a ? 20 : 30;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(20), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<31, Handle<Smi>>(
                rt::literal(b"var a = 1; return a ? 20 : 30;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(20), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<38, Handle<Smi>>(
                rt::literal(b"var a = 'string'; return a ? 20 : 30;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(20), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<39, Handle<Smi>>(
                rt::literal(b"var a = undefined; return a ? 20 : 30;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(30), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<26, Handle<Smi>>(
                rt::literal(b"return 1 ? 2 ? 3 : 4 : 5;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(3), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<26, Handle<Smi>>(
                rt::literal(b"return 0 ? 2 ? 3 : 4 : 5;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(5), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            )),
        ];
        let mut i: usize = 0;
        while i < arraysize!(conditional) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut conditional as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut conditional as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *conditional[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONDITIONAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_conditional_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONDITIONAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterConditional".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2855)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2855), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2855), UniquePtrInterpreterTestInterpreterConditionalTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterConditionalTest>, UniquePtrInterpreterTestInterpreterConditionalTest>(TestFactoryImpl::<InterpreterTestInterpreterConditionalTest>::new_interpreter_test_interpreter_conditional_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterConditionalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_CONDITIONAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterConditionalTestVtable {
        destroy: InterpreterTestInterpreterConditionalTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterConditionalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterConditionalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterDeleteTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterDeleteTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        // Tests for delete for local variables that work both in strict
        // and sloppy modes
        let mut test_delete: [pair<*const i8, Handle<Object>>; 8] = [
            pair::<*const i8, Handle<Object>>::from_pair_undefined(make_pair_i8::<59, Handle<Undefined>>(
                rt::literal(b"var a = { x:10, y:'abc', z:30.2}; delete a.x; return a.x;\n\0"),
                FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<59, Handle<String>>(
                rt::literal(b"var b = { x:10, y:'abc', z:30.2}; delete b.x; return b.y;\n\0"),
                Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"abc\0"), AllocationType::Young),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_undefined(make_pair_i8::<70, Handle<Undefined>>(
                rt::literal(b"var c = { x:10, y:'abc', z:30.2}; var d = c; delete d.x; return c.x;\n\0"),
                FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_string(make_pair_i8::<70, Handle<String>>(
                rt::literal(b"var e = { x:10, y:'abc', z:30.2}; var g = e; delete g.x; return e.y;\n\0"),
                Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"abc\0"), AllocationType::Young),
            )),
            pair::<*const i8, Handle<Object>>::from_pair_undefined(make_pair_i8::<68, Handle<Undefined>>(
                rt::literal(b"var a = { x:10, y:'abc', z:30.2};\nvar b = a;delete b.x;return b.x;\n\0"),
                FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
            )),
            pair::<*const i8, Handle<Object>>::from_pair(make_pair_i8::<64, Handle<Boolean>>(
                rt::literal(b"var a = {1:10};\n(function f1() {return a;});return delete a[1];\0"),
                FactoryBase::<Factory>::to_boolean(factory as *mut FactoryBase<Factory>, true),
            )),
            pair::<*const i8, Handle<Object>>::from_pair(make_pair_i8::<20, Handle<Boolean>>(
                rt::literal(b"return delete this;\0"),
                FactoryBase::<Factory>::to_boolean(factory as *mut FactoryBase<Factory>, true),
            )),
            pair::<*const i8, Handle<Object>>::from_pair(make_pair_i8::<22, Handle<Boolean>>(
                rt::literal(b"return delete 'test';\0"),
                FactoryBase::<Factory>::to_boolean(factory as *mut FactoryBase<Factory>, true),
            )),
        ];
        // Test delete in sloppy mode
        let mut i: usize = 0;
        while i < arraysize!(test_delete) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut test_delete as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut test_delete as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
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
                let mut strict_test = rt::room!(string);
                add_str(
                    &raw mut strict_test,
                    c"'use strict'; ".as_ptr(),
                    &mut rt::scoped(string::with_s(
                        (*(&raw mut test_delete as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                let _strict_test = rt::guard(&raw mut strict_test);
                rt::object!(string, source = InterpreterTester::source_for_body(string::c_str(&raw const strict_test)));
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut test_delete as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *test_delete[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_DELETE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_delete_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_DELETE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterDelete".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2885)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2885), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2885), UniquePtrInterpreterTestInterpreterDeleteTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterDeleteTest>, UniquePtrInterpreterTestInterpreterDeleteTest>(TestFactoryImpl::<InterpreterTestInterpreterDeleteTest>::new_interpreter_test_interpreter_delete_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterDeleteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_DELETE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterDeleteTestVtable {
        destroy: InterpreterTestInterpreterDeleteTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterDeleteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterDeleteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        // These tests generate a syntax error for strict mode. We don't
        // test for it here.
        // TODO(mythria) When try-catch is implemented change the tests to check
        // if delete actually deletes
        // "try{return a.x;} catch(e) {return b;}\n"
        let mut test_delete: [pair<*const i8, Handle<Object>>; 3] = [make_pair_i8::<141, Handle<Object>>(rt::literal(b"var sloppy_a = { x:10, y:'abc'};\nvar sloppy_b = delete sloppy_a;\nif (delete sloppy_a) {\n  return undefined;\n} else {\n  return sloppy_a.x;\n}\n\0"), Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(10).base), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::from_pair(make_pair_i8::<78, Handle<Boolean>>(rt::literal(b"sloppy_a = { x:10, y:'abc'};\nvar sloppy_b = delete sloppy_a;\nreturn sloppy_b;\0"), FactoryBase::<Factory>::to_boolean(factory as *mut FactoryBase<Factory>, true))), pair::<*const i8, Handle<Object>>::from_pair(make_pair_i8::<78, Handle<Boolean>>(rt::literal(b"sloppy_a = { x:10, y:'abc'};\nvar sloppy_b = delete sloppy_c;\nreturn sloppy_b;\0"), FactoryBase::<Factory>::to_boolean(factory as *mut FactoryBase<Factory>, true)))];
        let mut i: usize = 0;
        while i < arraysize!(test_delete) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut test_delete as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut test_delete as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *test_delete[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_DELETE_SLOPPY_UNQUALIFIED_IDENTIFIER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_delete_sloppy_unqualified_identifier_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_DELETE_SLOPPY_UNQUALIFIED_IDENTIFIER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterDeleteSloppyUnqualifiedIdentifier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                2938,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                2938,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                2938,
            ),
            UniquePtrInterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest>,
                        UniquePtrInterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest,
                    >(TestFactoryImpl::<
                        InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest,
                    >::new_interpreter_test_interpreter_delete_sloppy_unqualified_identifier_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_DELETE_SLOPPY_UNQUALIFIED_IDENTIFIER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTestVtable {
        destroy: InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterDeleteSloppyUnqualifiedIdentifierTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterGlobalDeleteTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterGlobalDeleteTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut test_global_delete: [pair<*const i8, Handle<Object>>; 7] = [pair::<*const i8, Handle<Object>>::from_pair_undefined(make_pair_i8::<86, Handle<Undefined>>(rt::literal(b"var a = { x:10, y:'abc', z:30.2 };\nfunction f() {\n  delete a.x;\n  return a.x;\n}\nf();\n\0"), FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>))), make_pair_i8::<88, Handle<Object>>(rt::literal(b"var b = {1:10, 2:'abc', 3:30.2 };\nfunction f() {\n  delete b[2];\n  return b[1];\n }\nf();\n\0"), Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(10).base), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), make_pair_i8::<102, Handle<Object>>(rt::literal(b"var c = { x:10, y:'abc', z:30.2 };\nfunction f() {\n   var d = c;\n   delete d.y;\n   return d.x;\n}\nf();\n\0"), Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(10).base), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::from_pair(make_pair_i8::<65, Handle<Boolean>>(rt::literal(b"e = { x:10, y:'abc' };\nfunction f() {\n  return delete e;\n}\nf();\n\0"), FactoryBase::<Factory>::to_boolean(factory as *mut FactoryBase<Factory>, true))), pair::<*const i8, Handle<Object>>::from_pair(make_pair_i8::<69, Handle<Boolean>>(rt::literal(b"var g = { x:10, y:'abc' };\nfunction f() {\n  return delete g;\n}\nf();\n\0"), FactoryBase::<Factory>::to_boolean(factory as *mut FactoryBase<Factory>, false))), pair::<*const i8, Handle<Object>>::from_pair(make_pair_i8::<89, Handle<Boolean>>(rt::literal(b"function f() {\n  var obj = {h:10, f1() {return delete this;}};\n  return obj.f1();\n}\nf();\0"), FactoryBase::<Factory>::to_boolean(factory as *mut FactoryBase<Factory>, true))), pair::<*const i8, Handle<Object>>::from_pair(make_pair_i8::<147, Handle<Boolean>>(rt::literal(b"function f() {\n  var obj = {h:10,\n             f1() {\n              'use strict';\n              return delete this.h;}};\n  return obj.f1();\n}\nf();\0"), FactoryBase::<Factory>::to_boolean(factory as *mut FactoryBase<Factory>, true)))];
        let mut i: usize = 0;
        while i < arraysize!(test_global_delete) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        (*(&raw mut test_global_delete as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut test_global_delete as *mut pair<*const i8, Handle<Object>>).add(i))
                            .second
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *test_global_delete[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_GLOBAL_DELETE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_global_delete_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_GLOBAL_DELETE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterGlobalDelete".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2974)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2974), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 2974), UniquePtrInterpreterTestInterpreterGlobalDeleteTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterGlobalDeleteTest>, UniquePtrInterpreterTestInterpreterGlobalDeleteTest>(TestFactoryImpl::<InterpreterTestInterpreterGlobalDeleteTest>::new_interpreter_test_interpreter_global_delete_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterGlobalDeleteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_GLOBAL_DELETE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterGlobalDeleteTestVtable {
        destroy: InterpreterTestInterpreterGlobalDeleteTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterGlobalDeleteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterGlobalDeleteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterBasicLoopsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterBasicLoopsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut loops: [pair<*const i8, Handle<Object>>; 11] = [pair::<*const i8, Handle<Object>>::from_pair_heap_number(make_pair_i8::<75, Handle<HeapNumber>>(rt::literal(b"var a = 10; var b = 1;\nwhile (a) {\n  b = b * 2;\n  a = a - 1;\n};\nreturn b;\n\0"), FactoryBase::<Factory>::new_heap_number_young(factory as *mut FactoryBase<Factory>, 1024.0))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<70, Handle<Smi>>(rt::literal(b"var a = 1; var b = 1;\ndo {\n  b = b * 2;\n  --a;\n} while(a);\nreturn b;\n\0"), handle::<TaggedSmi, Smi>(Smi::from_int(2), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_heap_number(make_pair_i8::<61, Handle<HeapNumber>>(rt::literal(b"var b = 1;\nfor ( var a = 10; a; a--) {\n  b *= 2;\n}\nreturn b;\0"), FactoryBase::<Factory>::new_heap_number_young(factory as *mut FactoryBase<Factory>, 1024.0))), pair::<*const i8, Handle<Object>>::from_pair_heap_number(make_pair_i8::<79, Handle<HeapNumber>>(rt::literal(b"var a = 10; var b = 1;\nwhile (a > 0) {\n  b = b * 2;\n  a = a - 1;\n};\nreturn b;\n\0"), FactoryBase::<Factory>::new_heap_number_young(factory as *mut FactoryBase<Factory>, 1024.0))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<70, Handle<Smi>>(rt::literal(b"var a = 1; var b = 1;\ndo {\n  b = b * 2;\n  --a;\n} while(a);\nreturn b;\n\0"), handle::<TaggedSmi, Smi>(Smi::from_int(2), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_heap_number(make_pair_i8::<65, Handle<HeapNumber>>(rt::literal(b"var b = 1;\nfor ( var a = 10; a > 0; a--) {\n  b *= 2;\n}\nreturn b;\0"), FactoryBase::<Factory>::new_heap_number_young(factory as *mut FactoryBase<Factory>, 1024.0))), make_pair_i8::<78, Handle<Object>>(rt::literal(b"var a = 10; var b = 1;\nwhile (false) {\n  b = b * 2;\n  a = a - 1;\n}\nreturn b;\n\0"), Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(1).base), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::from_pair_heap_number(make_pair_i8::<108, Handle<HeapNumber>>(rt::literal(b"var a = 10; var b = 1;\nwhile (true) {\n  b = b * 2;\n  a = a - 1;\n  if (a == 0) break;  continue;}\nreturn b;\n\0"), FactoryBase::<Factory>::new_heap_number_young(factory as *mut FactoryBase<Factory>, 1024.0))), pair::<*const i8, Handle<Object>>::from_pair_heap_number(make_pair_i8::<100, Handle<HeapNumber>>(rt::literal(b"var a = 10; var b = 1;\ndo {\n  b = b * 2;\n  a = a - 1;\n  if (a == 0) break;} while(true);\nreturn b;\n\0"), FactoryBase::<Factory>::new_heap_number_young(factory as *mut FactoryBase<Factory>, 1024.0))), make_pair_i8::<101, Handle<Object>>(rt::literal(b"var a = 10; var b = 1;\ndo {\n  b = b * 2;\n  a = a - 1;\n  if (a == 0) break;} while(false);\nreturn b;\n\0"), Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(2).base), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), make_pair_i8::<81, Handle<Object>>(rt::literal(b"var a = 10; var b = 1;\nfor ( a = 1, b = 30; false; ) {\n  b = b * 2;\n}\nreturn b;\n\0"), Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(30).base), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))];
        let mut i: usize = 0;
        while i < arraysize!(loops) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut loops as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut loops as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *loops[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_BASIC_LOOPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_basic_loops_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_BASIC_LOOPS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterBasicLoops".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 3037)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3037), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3037), UniquePtrInterpreterTestInterpreterBasicLoopsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterBasicLoopsTest>, UniquePtrInterpreterTestInterpreterBasicLoopsTest>(TestFactoryImpl::<InterpreterTestInterpreterBasicLoopsTest>::new_interpreter_test_interpreter_basic_loops_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterBasicLoopsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_BASIC_LOOPS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterBasicLoopsTestVtable {
        destroy: InterpreterTestInterpreterBasicLoopsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterBasicLoopsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterBasicLoopsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterForInTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterForInTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This is to test if value is loaded
        // back from accumulator before storing
        // This is to test if value is loaded
        // back from accumulator before
        let mut for_in_samples: [pair<*const i8, i32>; 18] = [
            pair::<*const i8, i32>::with_u1_move::<[i8; 54]>(rt::literal(b"var r = -1;\nfor (var a in null) { r = a; }\nreturn r;\n\0"), -1),
            pair::<*const i8, i32>::with_u1_move::<[i8; 59]>(rt::literal(b"var r = -1;\nfor (var a in undefined) { r = a; }\nreturn r;\n\0"), -1),
            pair::<*const i8, i32>::with_u1_move::<[i8; 69]>(rt::literal(b"var r = 0;\nfor (var a in [0,6,7,9]) { r = r + (1 << a); }\nreturn r;\n\0"), 0xF),
            pair::<*const i8, i32>::with_u1_move::<[i8; 127]>(rt::literal(b"var r = 0;\nfor (var a in [0,6,7,9]) { r = r + (1 << a); }\nvar r = 0;\nfor (var a in [0,6,7,9]) { r = r + (1 << a); }\nreturn r;\n\0"), 0xF),
            pair::<*const i8, i32>::with_u1_move::<[i8; 68]>(rt::literal(b"var r = 0;\nfor (var a in 'foobar') { r = r + (1 << a); }\nreturn r;\n\0"), 0x3F),
            pair::<*const i8, i32>::with_u1_move::<[i8; 91]>(rt::literal(b"var r = 0;\nfor (var a in {1:0, 10:1, 100:2, 1000:3}) {\n  r = r + Number(a);\n }\n return r;\n\0"), 1111),
            pair::<*const i8, i32>::with_u1_move::<[i8; 138]>(rt::literal(b"var r = 0;\nvar data = {1:0, 10:1, 100:2, 1000:3};\nfor (var a in data) {\n  if (a == 1) delete data[1];\n  r = r + Number(a);\n }\n return r;\n\0"), 1111),
            pair::<*const i8, i32>::with_u1_move::<[i8; 141]>(rt::literal(b"var r = 0;\nvar data = {1:0, 10:1, 100:2, 1000:3};\nfor (var a in data) {\n  if (a == 10) delete data[100];\n  r = r + Number(a);\n }\n return r;\n\0"), 1011),
            pair::<*const i8, i32>::with_u1_move::<[i8; 140]>(rt::literal(b"var r = 0;\nvar data = {1:0, 10:1, 100:2, 1000:3};\nfor (var a in data) {\n  if (a == 10) data[10000] = 4;\n  r = r + Number(a);\n }\n return r;\n\0"), 1111),
            pair::<*const i8, i32>::with_u1_move::<[i8; 119]>(rt::literal(b"var r = 0;\nvar input = 'foobar';\nfor (var a in input) {\n  if (input[a] == 'b') break;\n  r = r + (1 << a);\n}\nreturn r;\n\0"), 7),
            pair::<*const i8, i32>::with_u1_move::<[i8; 120]>(rt::literal(b"var r = 0;\nvar input = 'foobar';\nfor (var a in input) {\n if (input[a] == 'b') continue;\n r = r + (1 << a);\n}\nreturn r;\n\0"), 0x37),
            pair::<*const i8, i32>::with_u1_move::<[i8; 149]>(rt::literal(b"var r = 0;\nvar data = {1:0, 10:1, 100:2, 1000:3};\nfor (var a in data) {\n  if (a == 10) {\n     data[10000] = 4;\n  }\n  r = r + Number(a);\n}\nreturn r;\n\0"), 1111),
            pair::<*const i8, i32>::with_u1_move::<[i8; 101]>(rt::literal(b"var r = [ 3 ];\nvar data = {1:0, 10:1, 100:2, 1000:3};\nfor (r[10] in data) {\n}\nreturn Number(r[10]);\n\0"), 1000),
            pair::<*const i8, i32>::with_u1_move::<[i8; 107]>(rt::literal(b"var r = [ 3 ];\nvar data = {1:0, 10:1, 100:2, 1000:3};\nfor (r['100'] in data) {\n}\nreturn Number(r['100']);\n\0"), 1000),
            pair::<*const i8, i32>::with_u1_move::<[i8; 218]>(rt::literal(b"var obj = {}\nvar descObj = new Boolean(false);\nvar accessed = 0;\ndescObj.enumerable = true;\nObject.defineProperties(obj, { prop:descObj });\nfor (var p in obj) {\n  if (p === 'prop') { accessed = 1; }\n}\nreturn accessed;\0"), 1),
            pair::<*const i8, i32>::with_u1_move::<[i8; 962]>(rt::literal(b"var appointment = {};\nObject.defineProperty(appointment, 'startTime', {\n    value: 1001,\n    writable: false,\n    enumerable: false,\n    configurable: true\n});\nObject.defineProperty(appointment, 'name', {\n    value: 'NAME',\n    writable: false,\n    enumerable: false,\n    configurable: true\n});\nvar meeting = Object.create(appointment);\nObject.defineProperty(meeting, 'conferenceCall', {\n    value: 'In-person meeting',\n    writable: false,\n    enumerable: false,\n    configurable: true\n});\n\nvar teamMeeting = Object.create(meeting);\n\nvar flags = 0;\nfor (var p in teamMeeting) {\n    if (p === 'startTime') {\n        flags |= 1;\n    }\n    if (p === 'name') {\n        flags |= 2;\n    }\n    if (p === 'conferenceCall') {\n        flags |= 4;\n    }\n}\n\nvar hasOwnProperty = !teamMeeting.hasOwnProperty('name') &&\n    !teamMeeting.hasOwnProperty('startTime') &&\n    !teamMeeting.hasOwnProperty('conferenceCall');\nif (!hasOwnProperty) {\n    flags |= 8;\n}\nreturn flags;\n\0"), 0),
            pair::<*const i8, i32>::with_u1_move::<[i8; 136]>(/* named properties. */ rt::literal(b"var data = {x:23, y:34};\n var result = 0;\nvar o = {};\nvar arr = [o];\nfor (arr[0].p in data)\n  result += data[arr[0].p];\nreturn result;\n\0"), 57),
            pair::<*const i8, i32>::with_u1_move::<[i8; 127]>(/* storing keyed properties. */ rt::literal(b"var data = {x:23, y:34};\nvar result = 0;\nvar o = {};\nvar i = 0;\nfor (o[i++] in data)\n  result += data[o[i-1]];\nreturn result;\n\0"), 57),
        ];
        // Two passes are made for this test. On the first, 8-bit register
        // operands are employed, and on the 16-bit register operands are
        // used.
        for pass in 0..2i32 {
            rt::object!(wide_os = ostringstream::construct());
            if pass == 1 {
                for i in 0..200i32 {
                    print_str(
                        ostream::shl_i32(print_str(wide_os as *mut ostream, c"var local".as_ptr()), i),
                        c" = 0;\n".as_ptr(),
                    );
                }
            }
            let mut i: usize = 0;
            while i < arraysize!(for_in_samples) {
                {
                    rt::object!(body_os = ostringstream::construct());
                    {
                        rt::temp!(t, string);
                        ostringstream::str(t.p(), wide_os);
                        print_str(
                            print_string(body_os as *mut ostream, t.live()),
                            (*(&raw mut for_in_samples as *mut pair<*const i8, i32>).add(i)).first,
                        );
                    }
                    let mut body = rt::room!(string);
                    ostringstream::str(&raw mut body, body_os);
                    let _body = rt::guard(&raw mut body);
                    rt::object!(string, function = InterpreterTester::source_for_body(string::c_str(&raw const body)));
                    rt::object!(
                        tester = InterpreterTester::construct(
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                            string::c_str(function),
                            FUNCTION_NAME.p() as *const i8
                        )
                    );
                    let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                    InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(
                        &raw mut callable,
                        tester,
                    );
                    let return_val = DirectHandle::<Object>::from_handle(
                        InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                    );
                    check_eq!(
                        cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()).value(),
                        (*(&raw mut for_in_samples as *mut pair<*const i8, i32>).add(i)).second,
                        c"Cast<Smi>(*return_val).value() == for_in_samples[i].second"
                    );
                }
                i += 1;
            }
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_FOR_IN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_for_in_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_FOR_IN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterForIn".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 3130)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3130), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3130), UniquePtrInterpreterTestInterpreterForInTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterForInTest>, UniquePtrInterpreterTestInterpreterForInTest>(TestFactoryImpl::<InterpreterTestInterpreterForInTest>::new_interpreter_test_interpreter_for_in_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterForInTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_FOR_IN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterForInTestVtable {
        destroy: InterpreterTestInterpreterForInTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterForInTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterForInTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterForOfTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterForOfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut for_of: [pair<*const i8, Handle<Object>>; 12] = [pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<81, Smi>(rt::literal(b"function f() {\n  var r = 0;\n  for (var a of [0,6,7,9]) { r += a; }\n  return r;\n}\0"), handle::<TaggedSmi, Smi>(Smi::from_int(22), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<84, String>(rt::literal(b"function f() {\n  var r = '';\n  for (var a of 'foobar') { r = a + r; }\n  return r;\n}\0"), Factory::new_string_from_static_chars::<7>(factory, rt::literal(b"raboof\0"), AllocationType::Young)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<108, Smi>(rt::literal(b"function f() {\n  var a = [1, 2, 3];\n  a.name = 4;\n  var r = 0;\n  for (var x of a) { r += x; }\n  return r;\n}\0"), handle::<TaggedSmi, Smi>(Smi::from_int(6), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<112, String>(rt::literal(b"function f() {\n  var r = '';\n  var data = [1, 2, 3]; \n  for (a of data) { delete data[0]; r += a; } return r; }\0"), Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"123\0"), AllocationType::Young)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<112, String>(rt::literal(b"function f() {\n  var r = '';\n  var data = [1, 2, 3]; \n  for (a of data) { delete data[2]; r += a; } return r; }\0"), Factory::new_string_from_static_chars::<12>(factory, rt::literal(b"12undefined\0"), AllocationType::Young)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<109, String>(rt::literal(b"function f() {\n  var r = '';\n  var data = [1, 2, 3]; \n  for (a of data) { delete data; r += a; } return r; }\0"), Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"123\0"), AllocationType::Young)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<133, String>(rt::literal(b"function f() {\n  var r = '';\n  var input = 'foobar';\n  for (var a of input) {\n    if (a == 'b') break;\n    r += a;\n  }\n  return r;\n}\0"), Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"foo\0"), AllocationType::Young)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<136, String>(rt::literal(b"function f() {\n  var r = '';\n  var input = 'foobar';\n  for (var a of input) {\n    if (a == 'b') continue;\n    r += a;\n  }\n  return r;\n}\0"), Factory::new_string_from_static_chars::<6>(factory, rt::literal(b"fooar\0"), AllocationType::Young)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<116, String>(rt::literal(b"function f() {\n  var r = '';\n  var data = [1, 2, 3, 4]; \n  for (a of data) { data[2] = 567; r += a; }\n  return r;\n}\0"), Factory::new_string_from_static_chars::<7>(factory, rt::literal(b"125674\0"), AllocationType::Young)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<116, String>(rt::literal(b"function f() {\n  var r = '';\n  var data = [1, 2, 3, 4]; \n  for (a of data) { data[4] = 567; r += a; }\n  return r;\n}\0"), Factory::new_string_from_static_chars::<8>(factory, rt::literal(b"1234567\0"), AllocationType::Young)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<116, String>(rt::literal(b"function f() {\n  var r = '';\n  var data = [1, 2, 3, 4]; \n  for (a of data) { data[5] = 567; r += a; }\n  return r;\n}\0"), Factory::new_string_from_static_chars::<17>(factory, rt::literal(b"1234undefined567\0"), AllocationType::Young)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<346, String>(rt::literal(b"function f() {\n  var r = '';\n  var obj = new Object();\n  obj[Symbol.iterator] = function() { return {\n    index: 3,\n    data: ['a', 'b', 'c', 'd'],    next: function() {      return {        done: this.index == -1,\n        value: this.index < 0 ? undefined : this.data[this.index--]\n      }\n    }\n    }}\n  for (a of obj) { r += a }\n  return r;\n}\0"), Factory::new_string_from_static_chars::<5>(factory, rt::literal(b"dcba\0"), AllocationType::Young))];
        let mut i: usize = 0;
        while i < arraysize!(for_of) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        (*(&raw mut for_of as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_val = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_val.deref_object(),
                        (*(&raw mut for_of as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_val, *for_of[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_FOR_OF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_for_of_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_FOR_OF_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterForOf".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 3317)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3317), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3317), UniquePtrInterpreterTestInterpreterForOfTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterForOfTest>, UniquePtrInterpreterTestInterpreterForOfTest>(TestFactoryImpl::<InterpreterTestInterpreterForOfTest>::new_interpreter_test_interpreter_for_of_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterForOfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_FOR_OF_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterForOfTestVtable {
        destroy: InterpreterTestInterpreterForOfTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterForOfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterForOfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterSwitchTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterSwitchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut switch_ops: [pair<*const i8, Handle<Object>>; 8] = [pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<64, Handle<Smi>>(rt::literal(b"var a = 1;\nswitch(a) {\n case 1: return 2;\n case 2: return 3;\n}\n\0"), handle::<TaggedSmi, Smi>(Smi::from_int(2), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<81, Handle<Smi>>(rt::literal(b"var a = 1;\nswitch(a) {\n case 2: a = 2; break;\n case 1: a = 3; break;\n}\nreturn a;\0"), handle::<TaggedSmi, Smi>(Smi::from_int(3), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<90, Handle<Smi>>(rt::literal(b"var a = 1;\nswitch(a) {\n case 1: a = 2; // fall-through\n case 2: a = 3; break;\n}\nreturn a;\0"), handle::<TaggedSmi, Smi>(Smi::from_int(3), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_undefined(make_pair_i8::<87, Handle<Undefined>>(rt::literal(b"var a = 100;\nswitch(a) {\n case 1: return 100;\n case 2: return 200;\n}\nreturn undefined;\0"), FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<109, Handle<Smi>>(rt::literal(b"var a = 100;\nswitch(a) {\n case 1: return 100;\n case 2: return 200;\n default: return 300;\n}\nreturn undefined;\0"), handle::<TaggedSmi, Smi>(Smi::from_int(300), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<108, Handle<Smi>>(rt::literal(b"var a = 100;\nswitch(typeof(a)) {\n case 'string': return 1;\n case 'number': return 2;\n default: return 3;\n}\n\0"), handle::<TaggedSmi, Smi>(Smi::from_int(2), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<123, Handle<Smi>>(rt::literal(b"var a = 100;\nswitch(a) {\n case a += 20: return 1;\n case a -= 10: return 2;\n case a -= 10: return 3;\n default: return 3;\n}\n\0"), handle::<TaggedSmi, Smi>(Smi::from_int(3), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<164, Handle<Smi>>(rt::literal(b"var a = 1;\nswitch(a) {\n case 1: \n   switch(a + 1) {\n      case 2 : a += 1; break;\n      default : a += 2; break;\n   }  // fall-through\n case 2: a += 3;\n}\nreturn a;\0"), handle::<TaggedSmi, Smi>(Smi::from_int(5), TestWithIsolate::i_isolate(this as *const TestWithIsolate))))];
        let mut i: usize = 0;
        while i < arraysize!(switch_ops) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut switch_ops as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut switch_ops as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *switch_ops[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_SWITCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_switch_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_SWITCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterSwitch".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 3424)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3424), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3424), UniquePtrInterpreterTestInterpreterSwitchTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterSwitchTest>, UniquePtrInterpreterTestInterpreterSwitchTest>(TestFactoryImpl::<InterpreterTestInterpreterSwitchTest>::new_interpreter_test_interpreter_switch_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterSwitchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_SWITCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterSwitchTestVtable {
        destroy: InterpreterTestInterpreterSwitchTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterSwitchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterSwitchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterSloppyThisTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterSloppyThisTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut sloppy_this: [pair<*const i8, Handle<Object>>; 5] = [pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<64, Handle<Smi>>(rt::literal(b"var global_val = 100;\nfunction f() { return this.global_val; }\n\0"), handle::<TaggedSmi, Smi>(Smi::from_int(100), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<93, Handle<Smi>>(rt::literal(b"var global_val = 110;\nfunction g() { return this.global_val; };function f() { return g(); }\n\0"), handle::<TaggedSmi, Smi>(Smi::from_int(110), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_smi(make_pair_i8::<106, Handle<Smi>>(rt::literal(b"var global_val = 110;\nfunction g() { return this.global_val };function f() { 'use strict'; return g(); }\n\0"), handle::<TaggedSmi, Smi>(Smi::from_int(110), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))), pair::<*const i8, Handle<Object>>::from_pair_undefined(make_pair_i8::<45, Handle<Undefined>>(rt::literal(b"function f() { 'use strict'; return this; }\n\0"), FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>))), pair::<*const i8, Handle<Object>>::from_pair_undefined(make_pair_i8::<74, Handle<Undefined>>(rt::literal(b"function g() { 'use strict'; return this; };function f() { return g(); }\n\0"), FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>)))];
        let mut i: usize = 0;
        while i < arraysize!(sloppy_this) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        (*(&raw mut sloppy_this as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut sloppy_this as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *sloppy_this[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_SLOPPY_THIS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_sloppy_this_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_SLOPPY_THIS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterSloppyThis".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 3501)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3501), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3501), UniquePtrInterpreterTestInterpreterSloppyThisTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterSloppyThisTest>, UniquePtrInterpreterTestInterpreterSloppyThisTest>(TestFactoryImpl::<InterpreterTestInterpreterSloppyThisTest>::new_interpreter_test_interpreter_sloppy_this_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterSloppyThisTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_SLOPPY_THIS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterSloppyThisTestVtable {
        destroy: InterpreterTestInterpreterSloppyThisTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterSloppyThisTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterSloppyThisTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterThisFunctionTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterThisFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"var f;\n f = function f() { return f.name; }".as_ptr(),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
        let return_value = DirectHandle::<Object>::from_handle(
            InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
        );
        check!(
            Object::same_value(
                return_value.deref_object(),
                TaggedObject::from_tagged_impl(
                    Factory::new_string_from_static_chars::<2>(factory, rt::literal(b"f\0"), AllocationType::Young)
                        .deref()
                        .base
                        .base
                )
            ),
            c"Object::SameValue(*return_value, *factory->NewStringFromStaticChars(\"f\"))"
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_THIS_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_this_function_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_THIS_FUNCTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterThisFunction".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 3532)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3532), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3532), UniquePtrInterpreterTestInterpreterThisFunctionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterThisFunctionTest>, UniquePtrInterpreterTestInterpreterThisFunctionTest>(TestFactoryImpl::<InterpreterTestInterpreterThisFunctionTest>::new_interpreter_test_interpreter_this_function_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterThisFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_THIS_FUNCTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterThisFunctionTestVtable {
        destroy: InterpreterTestInterpreterThisFunctionTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterThisFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterThisFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterNewTargetTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterNewTargetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        // TODO(rmcilroy): Add tests that we get the original constructor for
        // superclass constructors once we have class support.
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"function f() { this.a = new.target; }".as_ptr(),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
        InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked();
        let new_target_name = Utils::open_direct_handle_data(Local::<Value>::deref(&compile_run(
            c"(function() { return (new f()).a.name; })();".as_ptr(),
        )) as *const Data);
        check!(
            Object::same_value(
                new_target_name.deref_object(),
                TaggedObject::from_tagged_impl(
                    Factory::new_string_from_static_chars::<2>(factory, rt::literal(b"f\0"), AllocationType::Young)
                        .deref()
                        .base
                        .base
                )
            ),
            c"Object::SameValue(*new_target_name, *factory->NewStringFromStaticChars(\"f\"))"
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_NEW_TARGET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_new_target_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_NEW_TARGET_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterNewTarget".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 3544)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3544), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3544), UniquePtrInterpreterTestInterpreterNewTargetTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterNewTargetTest>, UniquePtrInterpreterTestInterpreterNewTargetTest>(TestFactoryImpl::<InterpreterTestInterpreterNewTargetTest>::new_interpreter_test_interpreter_new_target_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterNewTargetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_NEW_TARGET_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterNewTargetTestVtable {
        destroy: InterpreterTestInterpreterNewTargetTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterNewTargetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterNewTargetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterAssignmentInExpressionsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterAssignmentInExpressionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut samples: [pair<*const i8, i32>; 21] = [
            pair::<*const i8, i32>::with_u1_move::<[i8; 75]>(rt::literal(b"function f() {\n  var x = 7;\n  var y = x + (x = 1) + (x = 2);\n  return y;\n}\0"), 10),
            pair::<*const i8, i32>::with_u1_move::<[i8; 75]>(rt::literal(b"function f() {\n  var x = 7;\n  var y = x + (x = 1) + (x = 2);\n  return x;\n}\0"), 2),
            pair::<*const i8, i32>::with_u1_move::<[i8; 76]>(rt::literal(b"function f() {\n  var x = 55;\n  x = x + (x = 100) + (x = 101);\n  return x;\n}\0"), 256),
            pair::<*const i8, i32>::with_u1_move::<[i8; 54]>(rt::literal(b"function f() {\n  var x = 7;\n  return ++x + x + x++;\n}\0"), 24),
            pair::<*const i8, i32>::with_u1_move::<[i8; 71]>(rt::literal(b"function f() {\n  var x = 7;\n  var y = 1 + ++x + x + x++;\n  return x;\n}\0"), 9),
            pair::<*const i8, i32>::with_u1_move::<[i8; 67]>(rt::literal(b"function f() {\n  var x = 7;\n  var y = ++x + x + x++;\n  return x;\n}\0"), 9),
            pair::<*const i8, i32>::with_u1_move::<[i8; 103]>(rt::literal(b"function f() {\n  var x = 7, y = 100, z = 1000;\n  return x + (x += 3) + y + (y *= 10) + (z *= 7) + z;\n}\0"), 15117),
            pair::<*const i8, i32>::with_u1_move::<[i8; 102]>(rt::literal(b"function f() {\n  var inner = function (x) { return x + (x = 2) + (x = 4) + x; };\n  return inner(1);\n}\0"), 11),
            pair::<*const i8, i32>::with_u1_move::<[i8; 111]>(rt::literal(b"function f() {\n  var x = 1, y = 2;\n  x = x + (x = 3) + y + (y = 4), y = y + (y = 5) + y + x;\n  return x + y;\n}\0"), 10 + 24),
            pair::<*const i8, i32>::with_u1_move::<[i8; 75]>(rt::literal(b"function f() {\n  var x = 0;\n  var y = x | (x = 1) | (x = 2);\n  return x;\n}\0"), 2),
            pair::<*const i8, i32>::with_u1_move::<[i8; 66]>(rt::literal(b"function f() {\n  var x = 0;\n  var y = x || (x = 1);\n  return x;\n}\0"), 1),
            pair::<*const i8, i32>::with_u1_move::<[i8; 77]>(rt::literal(b"function f() {\n  var x = 1;\n  var y = x && (x = 2) && (x = 3);\n  return x;\n}\0"), 3),
            pair::<*const i8, i32>::with_u1_move::<[i8; 66]>(rt::literal(b"function f() {\n  var x = 1;\n  var y = x || (x = 2);\n  return x;\n}\0"), 1),
            pair::<*const i8, i32>::with_u1_move::<[i8; 75]>(rt::literal(b"function f() {\n  var x = 1;\n  x = (x << (x = 3)) | (x = 16);\n  return x;\n}\0"), 24),
            pair::<*const i8, i32>::with_u1_move::<[i8; 162]>(rt::literal(b"function f() {\n  var r = 7;\n  var s = 11;\n  var t = 13;\n  var u = r + s + t + (r = 10) + (s = 20) +          (t = (r + s)) + r + s + t;\n  return r + s + t + u;\n}\0"), 211),
            pair::<*const i8, i32>::with_u1_move::<[i8; 123]>(rt::literal(b"function f() {\n  var r = 7;\n  var s = 11;\n  var t = 13;\n  return r > (3 * s * (s = 1)) ? (t + (t += 1)) : (r + (r = 4));\n}\0"), 11),
            pair::<*const i8, i32>::with_u1_move::<[i8; 123]>(rt::literal(b"function f() {\n  var r = 7;\n  var s = 11;\n  var t = 13;\n  return r > (3 * s * (s = 0)) ? (t + (t += 1)) : (r + (r = 4));\n}\0"), 27),
            pair::<*const i8, i32>::with_u1_move::<[i8; 94]>(rt::literal(b"function f() {\n  var r = 7;\n  var s = 11;\n  var t = 13;\n  return (r + (r = 5)) > s ? r : t;\n}\0"), 5),
            pair::<*const i8, i32>::with_u1_move::<[i8; 52]>(rt::literal(b"function f(a) {\n  return a + (arguments[0] = 10);\n}\0"), 50),
            pair::<*const i8, i32>::with_u1_move::<[i8; 56]>(rt::literal(b"function f(a) {\n  return a + (arguments[0] = 10) + a;\n}\0"), 60),
            pair::<*const i8, i32>::with_u1_move::<[i8; 67]>(rt::literal(b"function f(a) {\n  return a + (arguments[0] = 10) + arguments[0];\n}\0"), 60),
        ];
        let arg_value: i32 = 40;
        let mut i: usize = 0;
        while i < arraysize!(samples) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        (*(&raw mut samples as *mut pair<*const i8, i32>).add(i)).first,
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiverObject);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiverObject, 1>(
                    &raw mut callable,
                    tester,
                );
                let return_val = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiverObject::call(
                        &raw mut callable,
                        Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                            Smi::from_int(arg_value),
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        )),
                    )
                    .to_handle_checked(),
                );
                check_eq!(
                    cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()).value(),
                    (*(&raw mut samples as *mut pair<*const i8, i32>).add(i)).second,
                    c"Cast<Smi>(*return_val).value() == samples[i].second"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_ASSIGNMENT_IN_EXPRESSIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_assignment_in_expressions_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_ASSIGNMENT_IN_EXPRESSIONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterAssignmentInExpressions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                3560,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                3560,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                3560,
            ),
            UniquePtrInterpreterTestInterpreterAssignmentInExpressionsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterAssignmentInExpressionsTest>,
                    UniquePtrInterpreterTestInterpreterAssignmentInExpressionsTest,
                >(TestFactoryImpl::<
                    InterpreterTestInterpreterAssignmentInExpressionsTest,
                >::new_interpreter_test_interpreter_assignment_in_expressions_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterTestInterpreterAssignmentInExpressionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_ASSIGNMENT_IN_EXPRESSIONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterAssignmentInExpressionsTestVtable {
        destroy: InterpreterTestInterpreterAssignmentInExpressionsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterAssignmentInExpressionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterAssignmentInExpressionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterToNameTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterToNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut to_name_tests: [pair<*const i8, Handle<Object>>; 8] = [pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<53, Number>(rt::literal(b"var a = 'val'; var obj = {[a] : 10}; return obj.val;\0"), FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<52, Number>(rt::literal(b"var a = 20; var obj = {[a] : 10}; return obj['20'];\0"), FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<50, Number>(rt::literal(b"var a = 20; var obj = {[a] : 10}; return obj[20];\0"), FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<55, Number>(rt::literal(b"var a = {val:23}; var obj = {[a] : 10}; return obj[a];\0"), FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<71, Number>(rt::literal(b"var a = {val:23}; var obj = {[a] : 10};\nreturn obj['[object Object]'];\0"), FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<83, Number>(rt::literal(b"var a = {toString : function() { return 'x'}};\nvar obj = {[a] : 10};\nreturn obj.x;\0"), FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<82, Undefined>(rt::literal(b"var a = {valueOf : function() { return 'x'}};\nvar obj = {[a] : 10};\nreturn obj.x;\0"), FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<95, Number>(rt::literal(b"var a = {[Symbol.toPrimitive] : function() { return 'x'}};\nvar obj = {[a] : 10};\nreturn obj.x;\0"), FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10))];
        let mut i: usize = 0;
        while i < arraysize!(to_name_tests) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut to_name_tests as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut to_name_tests as *mut pair<*const i8, Handle<Object>>).add(i))
                            .second
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *to_name_tests[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_TO_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_to_name_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_TO_NAME_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterToName".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 3698)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3698), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3698), UniquePtrInterpreterTestInterpreterToNameTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterToNameTest>, UniquePtrInterpreterTestInterpreterToNameTest>(TestFactoryImpl::<InterpreterTestInterpreterToNameTest>::new_interpreter_test_interpreter_to_name_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterToNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_TO_NAME_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterToNameTestVtable {
        destroy: InterpreterTestInterpreterToNameTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterToNameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterToNameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestTemporaryRegisterAllocationTest {
    pub base: InterpreterTest,
}

impl InterpreterTestTemporaryRegisterAllocationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut reg_tests: [pair<*const i8, Handle<Object>>; 2] = [pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<106, Number>(rt::literal(b"function add(a, b, c) {   return a + b + c;}function f() {  var a = 10, b = 10;   return add(a, b++, b);}\0"), FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 31)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<131, Number>(rt::literal(b"function add(a, b, c, d) {  return a + b + c + d;}function f() {  var x = 10, y = 20, z = 30;  return x + add(x, (y= x++), x, z);}\0"), FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 71))];
        let mut i: usize = 0;
        while i < arraysize!(reg_tests) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        (*(&raw mut reg_tests as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut reg_tests as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *reg_tests[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_TEMPORARY_REGISTER_ALLOCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_temporary_register_allocation_test_test_info() {
    *INTERPRETER_TEST_TEMPORARY_REGISTER_ALLOCATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TemporaryRegisterAllocation".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 3738)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3738), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3738), UniquePtrInterpreterTestTemporaryRegisterAllocationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestTemporaryRegisterAllocationTest>, UniquePtrInterpreterTestTemporaryRegisterAllocationTest>(TestFactoryImpl::<InterpreterTestTemporaryRegisterAllocationTest>::new_interpreter_test_temporary_register_allocation_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestTemporaryRegisterAllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_TEMPORARY_REGISTER_ALLOCATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestTemporaryRegisterAllocationTestVtable {
        destroy: InterpreterTestTemporaryRegisterAllocationTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestTemporaryRegisterAllocationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestTemporaryRegisterAllocationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLookupSlotTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLookupSlotTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        // TODO(mythria): Add more tests when we have support for eval/with.
        let function_prologue: *const i8 = c"var f;var x = 1;function f1() {  eval(\"function t() {".as_ptr();
        let function_epilogue: *const i8 = c"        }; f = t;\");}f1();".as_ptr();
        let mut lookup_slot: [pair<*const i8, Handle<Object>>; 5] = [
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<10, Smi>(
                rt::literal(b"return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<17, String>(
                rt::literal(b"return typeof x;\0"),
                Factory::new_string_from_static_chars::<7>(factory, rt::literal(b"number\0"), AllocationType::Young),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<21, String>(
                rt::literal(b"return typeof dummy;\0"),
                Factory::new_string_from_static_chars::<10>(
                    factory,
                    rt::literal(b"undefined\0"),
                    AllocationType::Young,
                ),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<18, Smi>(
                rt::literal(b"x = 10; return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(10), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<32, Smi>(
                rt::literal(b"'use strict'; x = 20; return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(20), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(lookup_slot) {
            {
                let mut script = rt::room!(string);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    add(
                        t_3.p(),
                        {
                            *t.p() = string::with_s(function_prologue, rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            *t_2.p() = string::with_s(
                                (*(&raw mut lookup_slot as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                    );
                    add(&raw mut script, t_3.live(), {
                        *t_4.p() = string::with_s(function_epilogue, rt::zeroed!(allocator<i8>));
                        t_4.live()
                    });
                }
                let _script = rt::guard(&raw mut script);
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(&raw const script),
                        c"t".as_ptr()
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut lookup_slot as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *lookup_slot[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOOKUP_SLOT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_lookup_slot_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOOKUP_SLOT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLookupSlot".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 3769)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3769), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3769), UniquePtrInterpreterTestInterpreterLookupSlotTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLookupSlotTest>, UniquePtrInterpreterTestInterpreterLookupSlotTest>(TestFactoryImpl::<InterpreterTestInterpreterLookupSlotTest>::new_interpreter_test_interpreter_lookup_slot_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLookupSlotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOOKUP_SLOT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLookupSlotTestVtable {
        destroy: InterpreterTestInterpreterLookupSlotTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLookupSlotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLookupSlotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLookupContextSlotTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLookupContextSlotTest {
    pub unsafe fn test_body(this: *mut Self) {
        let inner_function_prologue: *const i8 = c"function inner() {".as_ptr();
        let inner_function_epilogue: *const i8 = c"};".as_ptr();
        let outer_function_epilogue: *const i8 = c"return inner();".as_ptr();
        // Eval in inner context.
        // Eval in outer context.
        let mut lookup_slot: [tuple<*const i8, *const i8, Handle<Object>>; 6] = [
            tuple::<*const i8, *const i8, Handle<Object>>::from_tuple::<*const i8, *const i8, Handle<Smi>>(
                &mut make_tuple_i8_smi::<11, 20>(
                    rt::literal(b"var x = 0;\0"),
                    rt::literal(b"eval(''); return x;\0"),
                    handle::<TaggedSmi, Smi>(Smi::zero(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                ),
            ),
            tuple::<*const i8, *const i8, Handle<Object>>::from_tuple::<*const i8, *const i8, Handle<Smi>>(
                &mut make_tuple_i8_smi::<11, 29>(
                    rt::literal(b"var x = 0;\0"),
                    rt::literal(b"eval('var x = 1'); return x;\0"),
                    handle::<TaggedSmi, Smi>(
                        Smi::from_int(1),
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    ),
                ),
            ),
            tuple::<*const i8, *const i8, Handle<Object>>::from_tuple::<*const i8, *const i8, Handle<Smi>>(
                &mut make_tuple_i8_smi::<11, 43>(
                    rt::literal(b"var x = 0;\0"),
                    rt::literal(b"'use strict'; eval('var x = 1'); return x;\0"),
                    handle::<TaggedSmi, Smi>(Smi::zero(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                ),
            ),
            tuple::<*const i8, *const i8, Handle<Object>>::from_tuple::<*const i8, *const i8, Handle<Smi>>(
                &mut make_tuple_i8_smi::<21, 10>(
                    rt::literal(b"var x = 0; eval('');\0"),
                    rt::literal(b"return x;\0"),
                    handle::<TaggedSmi, Smi>(Smi::zero(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                ),
            ),
            tuple::<*const i8, *const i8, Handle<Object>>::from_tuple::<*const i8, *const i8, Handle<Smi>>(
                &mut make_tuple_i8_smi::<30, 10>(
                    rt::literal(b"var x = 0; eval('var x = 1');\0"),
                    rt::literal(b"return x;\0"),
                    handle::<TaggedSmi, Smi>(
                        Smi::from_int(1),
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    ),
                ),
            ),
            tuple::<*const i8, *const i8, Handle<Object>>::from_tuple::<*const i8, *const i8, Handle<Smi>>(
                &mut make_tuple_i8_smi::<44, 10>(
                    rt::literal(b"'use strict'; var x = 0; eval('var x = 1');\0"),
                    rt::literal(b"return x;\0"),
                    handle::<TaggedSmi, Smi>(Smi::zero(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                ),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(lookup_slot) {
            {
                let mut body = rt::room!(string);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_6, string);
                    rt::temp!(t_7, string);
                    rt::temp!(t_8, string);
                    add(
                        t_7.p(),
                        {
                            add(
                                t_2.p(),
                                {
                                    add(
                                        t_3.p(),
                                        {
                                            *t.p() = string::with_s(
                                                *get_mut_0::<*const i8, *const i8, Handle<Object>>(
                                                    (&raw mut lookup_slot
                                                        as *mut tuple<*const i8, *const i8, Handle<Object>>)
                                                        .add(i),
                                                ),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        {
                                            *t_4.p() =
                                                string::with_s(inner_function_prologue, rt::zeroed!(allocator<i8>));
                                            t_4.live()
                                        },
                                    );
                                    t_3.live()
                                },
                                {
                                    *t_5.p() = string::with_s(
                                        *get_mut_1::<*const i8, *const i8, Handle<Object>>(
                                            (&raw mut lookup_slot as *mut tuple<*const i8, *const i8, Handle<Object>>)
                                                .add(i),
                                        ),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_5.live()
                                },
                            );
                            t_2.live()
                        },
                        {
                            *t_6.p() = string::with_s(inner_function_epilogue, rt::zeroed!(allocator<i8>));
                            t_6.live()
                        },
                    );
                    add(&raw mut body, t_7.live(), {
                        *t_8.p() = string::with_s(outer_function_epilogue, rt::zeroed!(allocator<i8>));
                        t_8.live()
                    });
                }
                let _body = rt::guard(&raw mut body);
                rt::object!(string, script = InterpreterTester::source_for_body(string::c_str(&raw const body)));
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(script),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*get_mut_2_2::<*const i8, *const i8, Handle<Object>>(
                            (&raw mut lookup_slot as *mut tuple<*const i8, *const i8, Handle<Object>>).add(i)
                        ))
                        .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *std::get<2>(lookup_slot[i]))"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOOKUP_CONTEXT_SLOT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_lookup_context_slot_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOOKUP_CONTEXT_SLOT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLookupContextSlot".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 3805)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3805), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3805), UniquePtrInterpreterTestInterpreterLookupContextSlotTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLookupContextSlotTest>, UniquePtrInterpreterTestInterpreterLookupContextSlotTest>(TestFactoryImpl::<InterpreterTestInterpreterLookupContextSlotTest>::new_interpreter_test_interpreter_lookup_context_slot_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLookupContextSlotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOOKUP_CONTEXT_SLOT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLookupContextSlotTestVtable {
        destroy: InterpreterTestInterpreterLookupContextSlotTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLookupContextSlotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLookupContextSlotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLookupGlobalSlotTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLookupGlobalSlotTest {
    pub unsafe fn test_body(this: *mut Self) {
        let inner_function_prologue: *const i8 = c"function inner() {".as_ptr();
        let inner_function_epilogue: *const i8 = c"};".as_ptr();
        let outer_function_epilogue: *const i8 = c"return inner();".as_ptr();
        // Eval in inner context.
        // Eval in outer context.
        let mut lookup_slot: [tuple<*const i8, *const i8, Handle<Object>>; 6] = [
            tuple::<*const i8, *const i8, Handle<Object>>::from_tuple::<*const i8, *const i8, Handle<Smi>>(
                &mut make_tuple_i8_smi::<7, 20>(
                    rt::literal(b"x = 0;\0"),
                    rt::literal(b"eval(''); return x;\0"),
                    handle::<TaggedSmi, Smi>(Smi::zero(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                ),
            ),
            tuple::<*const i8, *const i8, Handle<Object>>::from_tuple::<*const i8, *const i8, Handle<Smi>>(
                &mut make_tuple_i8_smi::<7, 29>(
                    rt::literal(b"x = 0;\0"),
                    rt::literal(b"eval('var x = 1'); return x;\0"),
                    handle::<TaggedSmi, Smi>(
                        Smi::from_int(1),
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    ),
                ),
            ),
            tuple::<*const i8, *const i8, Handle<Object>>::from_tuple::<*const i8, *const i8, Handle<Smi>>(
                &mut make_tuple_i8_smi::<7, 43>(
                    rt::literal(b"x = 0;\0"),
                    rt::literal(b"'use strict'; eval('var x = 1'); return x;\0"),
                    handle::<TaggedSmi, Smi>(Smi::zero(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                ),
            ),
            tuple::<*const i8, *const i8, Handle<Object>>::from_tuple::<*const i8, *const i8, Handle<Smi>>(
                &mut make_tuple_i8_smi::<17, 10>(
                    rt::literal(b"x = 0; eval('');\0"),
                    rt::literal(b"return x;\0"),
                    handle::<TaggedSmi, Smi>(Smi::zero(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                ),
            ),
            tuple::<*const i8, *const i8, Handle<Object>>::from_tuple::<*const i8, *const i8, Handle<Smi>>(
                &mut make_tuple_i8_smi::<26, 10>(
                    rt::literal(b"x = 0; eval('var x = 1');\0"),
                    rt::literal(b"return x;\0"),
                    handle::<TaggedSmi, Smi>(
                        Smi::from_int(1),
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    ),
                ),
            ),
            tuple::<*const i8, *const i8, Handle<Object>>::from_tuple::<*const i8, *const i8, Handle<Smi>>(
                &mut make_tuple_i8_smi::<40, 10>(
                    rt::literal(b"'use strict'; x = 0; eval('var x = 1');\0"),
                    rt::literal(b"return x;\0"),
                    handle::<TaggedSmi, Smi>(Smi::zero(), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                ),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(lookup_slot) {
            {
                let mut body = rt::room!(string);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_6, string);
                    rt::temp!(t_7, string);
                    rt::temp!(t_8, string);
                    add(
                        t_7.p(),
                        {
                            add(
                                t_2.p(),
                                {
                                    add(
                                        t_3.p(),
                                        {
                                            *t.p() = string::with_s(
                                                *get_mut_0::<*const i8, *const i8, Handle<Object>>(
                                                    (&raw mut lookup_slot
                                                        as *mut tuple<*const i8, *const i8, Handle<Object>>)
                                                        .add(i),
                                                ),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        {
                                            *t_4.p() =
                                                string::with_s(inner_function_prologue, rt::zeroed!(allocator<i8>));
                                            t_4.live()
                                        },
                                    );
                                    t_3.live()
                                },
                                {
                                    *t_5.p() = string::with_s(
                                        *get_mut_1::<*const i8, *const i8, Handle<Object>>(
                                            (&raw mut lookup_slot as *mut tuple<*const i8, *const i8, Handle<Object>>)
                                                .add(i),
                                        ),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_5.live()
                                },
                            );
                            t_2.live()
                        },
                        {
                            *t_6.p() = string::with_s(inner_function_epilogue, rt::zeroed!(allocator<i8>));
                            t_6.live()
                        },
                    );
                    add(&raw mut body, t_7.live(), {
                        *t_8.p() = string::with_s(outer_function_epilogue, rt::zeroed!(allocator<i8>));
                        t_8.live()
                    });
                }
                let _body = rt::guard(&raw mut body);
                rt::object!(string, script = InterpreterTester::source_for_body(string::c_str(&raw const body)));
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(script),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*get_mut_2_2::<*const i8, *const i8, Handle<Object>>(
                            (&raw mut lookup_slot as *mut tuple<*const i8, *const i8, Handle<Object>>).add(i)
                        ))
                        .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *std::get<2>(lookup_slot[i]))"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOOKUP_GLOBAL_SLOT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_lookup_global_slot_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOOKUP_GLOBAL_SLOT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLookupGlobalSlot".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 3844)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3844), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3844), UniquePtrInterpreterTestInterpreterLookupGlobalSlotTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLookupGlobalSlotTest>, UniquePtrInterpreterTestInterpreterLookupGlobalSlotTest>(TestFactoryImpl::<InterpreterTestInterpreterLookupGlobalSlotTest>::new_interpreter_test_interpreter_lookup_global_slot_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLookupGlobalSlotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOOKUP_GLOBAL_SLOT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLookupGlobalSlotTestVtable {
        destroy: InterpreterTestInterpreterLookupGlobalSlotTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLookupGlobalSlotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLookupGlobalSlotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCallLookupSlotTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterCallLookupSlotTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut call_lookup: [pair<*const i8, Handle<Object>>; 3] = [
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<50, Smi>(
                rt::literal(b"g = function(){ return 2 }; eval(''); return g();\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(2), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<75, Smi>(
                rt::literal(b"g = function(){ return 2 }; eval('g = function() {return 3}');\nreturn g();\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(3), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<92, Smi>(
                rt::literal(
                    b"g = { x: function(){ return this.y }, y: 20 };\neval('g = { x: g.x, y: 30 }');\nreturn g.x();\0",
                ),
                handle::<TaggedSmi, Smi>(Smi::from_int(30), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(call_lookup) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut call_lookup as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut call_lookup as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *call_lookup[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CALL_LOOKUP_SLOT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_call_lookup_slot_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CALL_LOOKUP_SLOT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterCallLookupSlot".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 3882)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3882), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3882), UniquePtrInterpreterTestInterpreterCallLookupSlotTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterCallLookupSlotTest>, UniquePtrInterpreterTestInterpreterCallLookupSlotTest>(TestFactoryImpl::<InterpreterTestInterpreterCallLookupSlotTest>::new_interpreter_test_interpreter_call_lookup_slot_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterCallLookupSlotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_CALL_LOOKUP_SLOT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterCallLookupSlotTestVtable {
        destroy: InterpreterTestInterpreterCallLookupSlotTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterCallLookupSlotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterCallLookupSlotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLookupSlotWideTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLookupSlotWideTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let function_prologue: *const i8 = c"var f;var x = 1;function f1() {  eval(\"function t() {".as_ptr();
        let function_epilogue: *const i8 = c"        }; f = t;\");}f1();".as_ptr();
        rt::object!(str_ = ostringstream::construct());
        print_str(str_ as *mut ostream, c"var y = 2.3;".as_ptr());
        for i in 1..256i32 {
            print_str(
                ostream::shl_f64(print_str(str_ as *mut ostream, c"y = ".as_ptr()), 2.3 + i as f64),
                c";".as_ptr(),
            );
        }
        let mut init_function_body = rt::room!(string);
        ostringstream::str(&raw mut init_function_body, str_);
        let _init_function_body = rt::guard(&raw mut init_function_body);
        rt::scoped!(
            [pair<string, Handle<Object>>; 4],
            lookup_slot = {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_5, string);
                rt::temp!(t_4, string);
                add_copy_copy_str(t.p(), &raw const init_function_body, c"return x;".as_ptr());
                [
                    pair::<string, Handle<Object>>::with_u1_string_basic_string::<Smi>(
                        t.live(),
                        &mut handle::<TaggedSmi, Smi>(
                            Smi::from_int(1),
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        ),
                    ),
                    pair::<string, Handle<Object>>::with_u1_string_basic_string::<String>(
                        {
                            add_copy_copy_str(t_2.p(), &raw const init_function_body, c"return typeof x;".as_ptr());
                            t_2.live()
                        },
                        &mut Factory::new_string_from_static_chars::<7>(
                            factory,
                            rt::literal(b"number\0"),
                            AllocationType::Young,
                        ),
                    ),
                    pair::<string, Handle<Object>>::with_u1_string_basic_string::<Smi>(
                        {
                            add_copy_copy_str(t_3.p(), &raw const init_function_body, c"return x = 10;".as_ptr());
                            t_3.live()
                        },
                        &mut handle::<TaggedSmi, Smi>(
                            Smi::from_int(10),
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        ),
                    ),
                    pair::<string, Handle<Object>>::with_u1_string_basic_string::<Smi>(
                        {
                            add_str_string(
                                t_4.p(),
                                {
                                    add_str_copy(t_5.p(), c"'use strict';".as_ptr(), &raw const init_function_body);
                                    t_5.live()
                                },
                                c"x = 20; return x;".as_ptr(),
                            );
                            t_4.live()
                        },
                        &mut handle::<TaggedSmi, Smi>(
                            Smi::from_int(20),
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        ),
                    ),
                ]
            }
        );
        let mut i: usize = 0;
        while i < arraysize!(lookup_slot) {
            {
                let mut script = rt::room!(string);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    add_copy(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(function_prologue, rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        &raw const (*(&raw mut lookup_slot as *mut pair<string, Handle<Object>>).add(i)).first,
                    );
                    add(&raw mut script, t_2.live(), {
                        *t_3.p() = string::with_s(function_epilogue, rt::zeroed!(allocator<i8>));
                        t_3.live()
                    });
                }
                let _script = rt::guard(&raw mut script);
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(&raw const script),
                        c"t".as_ptr()
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut lookup_slot as *mut pair<string, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *lookup_slot[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOOKUP_SLOT_WIDE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_lookup_slot_wide_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOOKUP_SLOT_WIDE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLookupSlotWide".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 3905)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3905), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3905), UniquePtrInterpreterTestInterpreterLookupSlotWideTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLookupSlotWideTest>, UniquePtrInterpreterTestInterpreterLookupSlotWideTest>(TestFactoryImpl::<InterpreterTestInterpreterLookupSlotWideTest>::new_interpreter_test_interpreter_lookup_slot_wide_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLookupSlotWideTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_LOOKUP_SLOT_WIDE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLookupSlotWideTestVtable {
        destroy: InterpreterTestInterpreterLookupSlotWideTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLookupSlotWideTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLookupSlotWideTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterDeleteLookupSlotTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterDeleteLookupSlotTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        // TODO(mythria): Add more tests when we have support for eval/with.
        let function_prologue: *const i8 =
            c"var f;var x = 1;y = 10;var obj = {val:10};var z = 30;function f1() {  var z = 20;  eval(\"function t() {"
                .as_ptr();
        let function_epilogue: *const i8 = c"        }; f = t;\");}f1();".as_ptr();
        let mut delete_lookup_slot: [pair<*const i8, Handle<Object>>; 5] = [
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<17, False>(
                rt::literal(b"return delete x;\0"),
                FactoryBase::<Factory>::false_value(factory as *mut FactoryBase<Factory>),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<17, True>(
                rt::literal(b"return delete y;\0"),
                FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<17, False>(
                rt::literal(b"return delete z;\0"),
                FactoryBase::<Factory>::false_value(factory as *mut FactoryBase<Factory>),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<23, True>(
                rt::literal(b"return delete obj.val;\0"),
                FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<37, True>(
                rt::literal(b"'use strict'; return delete obj.val;\0"),
                FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(delete_lookup_slot) {
            {
                let mut script = rt::room!(string);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    add(
                        t_3.p(),
                        {
                            *t.p() = string::with_s(function_prologue, rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            *t_2.p() = string::with_s(
                                (*(&raw mut delete_lookup_slot as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                    );
                    add(&raw mut script, t_3.live(), {
                        *t_4.p() = string::with_s(function_epilogue, rt::zeroed!(allocator<i8>));
                        t_4.live()
                    });
                }
                let _script = rt::guard(&raw mut script);
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(&raw const script),
                        c"t".as_ptr()
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut delete_lookup_slot as *mut pair<*const i8, Handle<Object>>).add(i))
                            .second
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *delete_lookup_slot[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_DELETE_LOOKUP_SLOT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_delete_lookup_slot_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_DELETE_LOOKUP_SLOT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterDeleteLookupSlot".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 3946)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3946), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 3946), UniquePtrInterpreterTestInterpreterDeleteLookupSlotTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterDeleteLookupSlotTest>, UniquePtrInterpreterTestInterpreterDeleteLookupSlotTest>(TestFactoryImpl::<InterpreterTestInterpreterDeleteLookupSlotTest>::new_interpreter_test_interpreter_delete_lookup_slot_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterDeleteLookupSlotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_DELETE_LOOKUP_SLOT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterDeleteLookupSlotTestVtable {
        destroy: InterpreterTestInterpreterDeleteLookupSlotTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterDeleteLookupSlotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterDeleteLookupSlotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestJumpWithConstantsAndWideConstantsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestJumpWithConstantsAndWideConstantsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let step: i32 = 13;
        let mut constants: i32 = 11;
        while constants < 256 + 3 * step {
            {
                rt::object!(filler_os = ostringstream::construct());
                // Generate a string that consumes constant pool entries and
                // spread out branch distances in script below.
                for i in 0..constants {
                    print_str(
                        ostream::shl_i32(print_str(filler_os as *mut ostream, c"var x_ = 'x_".as_ptr()), i),
                        c"';\n".as_ptr(),
                    );
                }
                let mut filler = rt::room!(string);
                ostringstream::str(&raw mut filler, filler_os);
                let _filler = rt::guard(&raw mut filler);
                rt::object!(script_os = ostringstream::construct());
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(print_str(script_os as *mut ostream, c"function ".as_ptr()), {
                            InterpreterTester::function_name(t.p());
                            t.live()
                        }),
                        c"(a) {\n".as_ptr(),
                    );
                }
                print_string(print_str(script_os as *mut ostream, c"  ".as_ptr()), &raw const filler);
                print_str(script_os as *mut ostream, c"  for (var i = a; i < 2; i++) {\n".as_ptr());
                print_string(print_str(script_os as *mut ostream, c"  ".as_ptr()), &raw const filler);
                print_str(
                    print_string(
                        print_str(script_os as *mut ostream, c"    if (i == 0) { ".as_ptr()),
                        &raw const filler,
                    ),
                    c"i = 10; continue; }\n".as_ptr(),
                );
                print_str(
                    print_string(
                        print_str(script_os as *mut ostream, c"    else if (i == a) { ".as_ptr()),
                        &raw const filler,
                    ),
                    c"i = 12; break; }\n".as_ptr(),
                );
                print_str(
                    print_string(print_str(script_os as *mut ostream, c"    else { ".as_ptr()), &raw const filler),
                    c" }\n".as_ptr(),
                );
                print_str(script_os as *mut ostream, c"  }\n".as_ptr());
                print_str(script_os as *mut ostream, c"  return i;\n".as_ptr());
                print_str(script_os as *mut ostream, c"}\n".as_ptr());
                let mut script = rt::room!(string);
                ostringstream::str(&raw mut script, script_os);
                let _script = rt::guard(&raw mut script);
                for a in 0..3i32 {
                    rt::object!(
                        tester = InterpreterTester::construct(
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                            string::c_str(&raw const script),
                            FUNCTION_NAME.p() as *const i8
                        )
                    );
                    let mut callable = rt::room!(InterpreterCallableUndefinedReceiverObject);
                    InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiverObject, 1>(
                        &raw mut callable,
                        tester,
                    );
                    let argument = Handle::<Object>::from_handle::<Number>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, a),
                    );
                    let return_val = DirectHandle::<Object>::from_handle(
                        InterpreterCallableUndefinedReceiverObject::call(&raw mut callable, argument)
                            .to_handle_checked(),
                    );
                    check_eq!(
                        cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()).value(),
                        *(TEST_BODY_RESULTS.p() as *const i32).offset(a as isize),
                        c"Cast<Smi>(*return_val).value() == results[a]"
                    );
                }
            }
            constants += step;
        }
    }
}

pub static INTERPRETER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_jump_with_constants_and_wide_constants_test_test_info() {
    *INTERPRETER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"JumpWithConstantsAndWideConstants".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                3985,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                3985,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                3985,
            ),
            UniquePtrInterpreterTestJumpWithConstantsAndWideConstantsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestJumpWithConstantsAndWideConstantsTest>,
                    UniquePtrInterpreterTestJumpWithConstantsAndWideConstantsTest,
                >(TestFactoryImpl::<
                    InterpreterTestJumpWithConstantsAndWideConstantsTest,
                >::new_interpreter_test_jump_with_constants_and_wide_constants_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_RESULTS: rt::Const<[i32; 3]> = rt::Const::new([11, 12, 2]);

impl InterpreterTestJumpWithConstantsAndWideConstantsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestJumpWithConstantsAndWideConstantsTestVtable {
        destroy: InterpreterTestJumpWithConstantsAndWideConstantsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestJumpWithConstantsAndWideConstantsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestJumpWithConstantsAndWideConstantsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterEvalTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterEvalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut eval: [pair<*const i8, Handle<Object>>; 16] = [
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<19, Smi>(
                rt::literal(b"return eval('1;');\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<26, Smi>(
                rt::literal(b"return eval('100 * 20;');\0"),
                handle::<TaggedSmi, Smi>(
                    Smi::from_int(2000),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<36, Smi>(
                rt::literal(b"var x = 10; return eval('x + 20;');\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(30), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<39, Smi>(
                rt::literal(b"var x = 10; eval('x = 33;'); return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(33), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<79, Smi>(
                rt::literal(b"'use strict'; var x = 20; var z = 0;\neval('var x = 33; z = x;'); return x + z;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(53), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<59, Smi>(
                rt::literal(b"eval('var x = 33;'); eval('var y = x + 20'); return x + y;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(86), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<64, Smi>(
                rt::literal(b"var x = 1; eval('for(i = 0; i < 10; i++) x = x + 1;'); return x\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(11), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<43, Smi>(
                rt::literal(b"var x = 10; eval('var x = 20;'); return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(20), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<55, Smi>(
                rt::literal(b"var x = 1; eval('\"use strict\"; var x = 2;'); return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<55, Smi>(
                rt::literal(b"'use strict'; var x = 1; eval('var x = 2;'); return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<46, String>(
                rt::literal(b"var x = 10; eval('x + 20;'); return typeof x;\0"),
                Factory::new_string_from_static_chars::<7>(factory, rt::literal(b"number\0"), AllocationType::Young),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<48, String>(
                rt::literal(b"eval('var y = 10;'); return typeof unallocated;\0"),
                Factory::new_string_from_static_chars::<10>(
                    factory,
                    rt::literal(b"undefined\0"),
                    AllocationType::Young,
                ),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<62, String>(
                rt::literal(b"'use strict'; eval('var y = 10;'); return typeof unallocated;\0"),
                Factory::new_string_from_static_chars::<10>(
                    factory,
                    rt::literal(b"undefined\0"),
                    AllocationType::Young,
                ),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<38, String>(
                rt::literal(b"eval('var x = 10;'); return typeof x;\0"),
                Factory::new_string_from_static_chars::<7>(factory, rt::literal(b"number\0"), AllocationType::Young),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<50, String>(
                rt::literal(b"var x = {}; eval('var x = 10;'); return typeof x;\0"),
                Factory::new_string_from_static_chars::<7>(factory, rt::literal(b"number\0"), AllocationType::Young),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<64, String>(
                rt::literal(b"'use strict'; var x = {}; eval('var x = 10;'); return typeof x;\0"),
                Factory::new_string_from_static_chars::<7>(factory, rt::literal(b"object\0"), AllocationType::Young),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(eval) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut eval as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut eval as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *eval[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_EVAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_eval_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_EVAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterEval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                4019,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                4019,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                4019,
            ),
            UniquePtrInterpreterTestInterpreterEvalTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterEvalTest>,
                    UniquePtrInterpreterTestInterpreterEvalTest,
                >(
                    TestFactoryImpl::<InterpreterTestInterpreterEvalTest>::new_interpreter_test_interpreter_eval_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterTestInterpreterEvalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_EVAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterEvalTestVtable {
        destroy: InterpreterTestInterpreterEvalTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterEvalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterEvalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterEvalParamsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterEvalParamsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut eval_params: [pair<*const i8, Handle<Object>>; 3] = [
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<36, Smi>(
                rt::literal(b"var x = 10; return eval('x + p1;');\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(30), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<40, Smi>(
                rt::literal(b"var x = 10; eval('p1 = x;'); return p1;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(10), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<70, Smi>(
                rt::literal(b"var a = 10;function inner() { return eval('a + p1;');}return inner();\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(30), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(eval_params) {
            {
                let mut source = rt::room!(string);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_4, string);
                    add_str_string(
                        t_4.p(),
                        {
                            add_str_string(
                                t_2.p(),
                                {
                                    add_str(t_3.p(), c"function ".as_ptr(), {
                                        InterpreterTester::function_name(t.p());
                                        t.live()
                                    });
                                    t_3.live()
                                },
                                c"(p1) {".as_ptr(),
                            );
                            t_2.live()
                        },
                        (*(&raw mut eval_params as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                    );
                    add_str_string(&raw mut source, t_4.live(), c"}".as_ptr());
                }
                let _source = rt::guard(&raw mut source);
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(&raw const source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiverObject);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiverObject, 1>(
                    &raw mut callable,
                    tester,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiverObject::call(
                        &raw mut callable,
                        Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                            Smi::from_int(20),
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        )),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut eval_params as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *eval_params[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_EVAL_PARAMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_eval_params_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_EVAL_PARAMS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterEvalParams".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4065)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4065), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4065), UniquePtrInterpreterTestInterpreterEvalParamsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterEvalParamsTest>, UniquePtrInterpreterTestInterpreterEvalParamsTest>(TestFactoryImpl::<InterpreterTestInterpreterEvalParamsTest>::new_interpreter_test_interpreter_eval_params_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterEvalParamsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_EVAL_PARAMS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterEvalParamsTestVtable {
        destroy: InterpreterTestInterpreterEvalParamsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterEvalParamsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterEvalParamsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterEvalGlobalTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterEvalGlobalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut eval_global: [pair<*const i8, Handle<Object>>; 2] = [pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<118, Smi>(rt::literal(b"function add_global() { eval('function test() { z = 33; }; test()'); };function f() { add_global(); return z; }; f();\0"), handle::<TaggedSmi, Smi>(Smi::from_int(33), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<164, String>(rt::literal(b"function add_global() {\n eval('\"use strict\"; function test() { y = 33; };      try { test() } catch(e) {}');\n}\nfunction f() { add_global(); return typeof y; } f();\0"), Factory::new_string_from_static_chars::<10>(factory, rt::literal(b"undefined\0"), AllocationType::Young))];
        let mut i: usize = 0;
        while i < arraysize!(eval_global) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        (*(&raw mut eval_global as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                        c"test".as_ptr()
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut eval_global as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *eval_global[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_EVAL_GLOBAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_eval_global_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_EVAL_GLOBAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterEvalGlobal".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4089)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4089), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4089), UniquePtrInterpreterTestInterpreterEvalGlobalTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterEvalGlobalTest>, UniquePtrInterpreterTestInterpreterEvalGlobalTest>(TestFactoryImpl::<InterpreterTestInterpreterEvalGlobalTest>::new_interpreter_test_interpreter_eval_global_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterEvalGlobalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_EVAL_GLOBAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterEvalGlobalTestVtable {
        destroy: InterpreterTestInterpreterEvalGlobalTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterEvalGlobalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterEvalGlobalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterEvalVariableDeclTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterEvalVariableDeclTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        // TODO(mythria): Add tests with const declarations.
        let mut eval_global: [pair<*const i8, Handle<Object>>; 7] = [pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<53, Smi>(rt::literal(b"function f() { eval('var x = 10; x++;'); return x; }\0"), handle::<TaggedSmi, Smi>(Smi::from_int(11), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<65, Smi>(rt::literal(b"function f() { var x = 20; eval('var x = 10; x++;'); return x; }\0"), handle::<TaggedSmi, Smi>(Smi::from_int(11), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<79, Smi>(rt::literal(b"function f() { var x = 20; eval('\"use strict\"; var x = 10; x++;'); return x; }\0"), handle::<TaggedSmi, Smi>(Smi::from_int(20), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<75, Smi>(rt::literal(b"function f() { var y = 30; eval('var x = {1:20}; x[2]=y;'); return x[2]; }\0"), handle::<TaggedSmi, Smi>(Smi::from_int(30), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<64, String>(rt::literal(b"function f() { eval('var x = {name:\"test\"};'); return x.name; }\0"), Factory::new_string_from_static_chars::<5>(factory, rt::literal(b"test\0"), AllocationType::Young)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<94, String>(rt::literal(b"function f() {  eval('var x = [{name:\"test\"}, {type:\"cc\"}];');  return x[1].type+x[0].name; }\0"), Factory::new_string_from_static_chars::<7>(factory, rt::literal(b"cctest\0"), AllocationType::Young)), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<162, Smi>(rt::literal(b"function f() {\n var x = 3;\n var get_eval_x;\n eval('\"use strict\";       var x = 20;       get_eval_x = function func() {return x;};');\n return get_eval_x() + x;\n}\0"), handle::<TaggedSmi, Smi>(Smi::from_int(23), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))];
        let mut i: usize = 0;
        while i < arraysize!(eval_global) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        (*(&raw mut eval_global as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                        c"*".as_ptr()
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut eval_global as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *eval_global[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_EVAL_VARIABLE_DECL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_eval_variable_decl_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_EVAL_VARIABLE_DECL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterEvalVariableDecl".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4113)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4113), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4113), UniquePtrInterpreterTestInterpreterEvalVariableDeclTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterEvalVariableDeclTest>, UniquePtrInterpreterTestInterpreterEvalVariableDeclTest>(TestFactoryImpl::<InterpreterTestInterpreterEvalVariableDeclTest>::new_interpreter_test_interpreter_eval_variable_decl_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterEvalVariableDeclTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_EVAL_VARIABLE_DECL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterEvalVariableDeclTestVtable {
        destroy: InterpreterTestInterpreterEvalVariableDeclTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterEvalVariableDeclTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterEvalVariableDeclTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterEvalFunctionDeclTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterEvalFunctionDeclTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut eval_func_decl: [pair<*const i8, Handle<Object>>; 1] = [pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<108, Smi>(rt::literal(b"function f() {\n var x = 3;\n eval('var x = 20;       function get_x() {return x;};');\n return get_x() + x;\n}\0"), handle::<TaggedSmi, Smi>(Smi::from_int(40), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))];
        let mut i: usize = 0;
        while i < arraysize!(eval_func_decl) {
            {
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        (*(&raw mut eval_func_decl as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                        c"*".as_ptr()
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut eval_func_decl as *mut pair<*const i8, Handle<Object>>).add(i))
                            .second
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *eval_func_decl[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_EVAL_FUNCTION_DECL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_eval_function_decl_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_EVAL_FUNCTION_DECL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterEvalFunctionDecl".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4160)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4160), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4160), UniquePtrInterpreterTestInterpreterEvalFunctionDeclTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterEvalFunctionDeclTest>, UniquePtrInterpreterTestInterpreterEvalFunctionDeclTest>(TestFactoryImpl::<InterpreterTestInterpreterEvalFunctionDeclTest>::new_interpreter_test_interpreter_eval_function_decl_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterEvalFunctionDeclTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_EVAL_FUNCTION_DECL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterEvalFunctionDeclTestVtable {
        destroy: InterpreterTestInterpreterEvalFunctionDeclTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterEvalFunctionDeclTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterEvalFunctionDeclTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterWideRegisterArithmeticTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterWideRegisterArithmeticTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(os = ostringstream::construct());
        {
            rt::temp!(t, string);
            print_str(
                print_string(print_str(os as *mut ostream, c"function ".as_ptr()), {
                    InterpreterTester::function_name(t.p());
                    t.live()
                }),
                c"(arg) {\n".as_ptr(),
            );
        }
        print_str(os as *mut ostream, c"  var retval = -77;\n".as_ptr());
        for i in 0..MAX_REGISTER_FOR_TEST {
            print_str(
                ostream::shl_usize(
                    print_str(
                        ostream::shl_usize(print_str(os as *mut ostream, c"  var x".as_ptr()), i),
                        c" = ".as_ptr(),
                    ),
                    i,
                ),
                c";\n".as_ptr(),
            );
        }
        for i in 0..MAX_REGISTER_FOR_TEST / 2 {
            let j = MAX_REGISTER_FOR_TEST - i - 1;
            print_str(ostream::shl_usize(print_str(os as *mut ostream, c"  var tmp = x".as_ptr()), j), c";\n".as_ptr());
            print_str(
                ostream::shl_usize(
                    print_str(
                        ostream::shl_usize(print_str(os as *mut ostream, c"  var x".as_ptr()), j),
                        c" = x".as_ptr(),
                    ),
                    i,
                ),
                c";\n".as_ptr(),
            );
            print_str(ostream::shl_usize(print_str(os as *mut ostream, c"  var x".as_ptr()), i), c" = tmp;\n".as_ptr());
        }
        for i in 0..MAX_REGISTER_FOR_TEST / 2 {
            let j = MAX_REGISTER_FOR_TEST - i - 1;
            print_str(ostream::shl_usize(print_str(os as *mut ostream, c"  var tmp = x".as_ptr()), j), c";\n".as_ptr());
            print_str(
                ostream::shl_usize(
                    print_str(
                        ostream::shl_usize(print_str(os as *mut ostream, c"  var x".as_ptr()), j),
                        c" = x".as_ptr(),
                    ),
                    i,
                ),
                c";\n".as_ptr(),
            );
            print_str(ostream::shl_usize(print_str(os as *mut ostream, c"  var x".as_ptr()), i), c" = tmp;\n".as_ptr());
        }
        for i in 0..MAX_REGISTER_FOR_TEST {
            //
            //
            print_str(
                print_str(
                    ostream::shl_usize(
                        print_str(
                            print_str(
                                ostream::shl_usize(print_str(os as *mut ostream, c"  if (arg == ".as_ptr()), i),
                                c") {\n".as_ptr(),
                            ),
                            c"    retval = x".as_ptr(),
                        ),
                        i,
                    ),
                    c";\n".as_ptr(),
                ),
                c"  }\n".as_ptr(),
            ); //
        }
        print_str(os as *mut ostream, c"  return retval;\n".as_ptr());
        print_str(os as *mut ostream, c"}\n".as_ptr());
        let mut source = rt::room!(string);
        ostringstream::str(&raw mut source, os);
        let _source = rt::guard(&raw mut source);
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                string::c_str(&raw const source),
                FUNCTION_NAME.p() as *const i8
            )
        );
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiverObject);
        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiverObject, 1>(&raw mut callable, tester);
        for i in 0..MAX_REGISTER_FOR_TEST {
            let arg = Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                Smi::from_int(i as i32),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            ));
            let return_value = DirectHandle::<Object>::from_handle(
                InterpreterCallableUndefinedReceiverObject::call(&raw mut callable, arg).to_handle_checked(),
            );
            check!(
                Object::same_value(return_value.deref_object(), arg.deref_object()),
                c"Object::SameValue(*return_value, *arg)"
            );
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_WIDE_REGISTER_ARITHMETIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_wide_register_arithmetic_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_WIDE_REGISTER_ARITHMETIC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterWideRegisterArithmetic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                4180,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                4180,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                4180,
            ),
            UniquePtrInterpreterTestInterpreterWideRegisterArithmeticTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterWideRegisterArithmeticTest>,
                    UniquePtrInterpreterTestInterpreterWideRegisterArithmeticTest,
                >(TestFactoryImpl::<
                    InterpreterTestInterpreterWideRegisterArithmeticTest,
                >::new_interpreter_test_interpreter_wide_register_arithmetic_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub const MAX_REGISTER_FOR_TEST: usize = 150;

impl InterpreterTestInterpreterWideRegisterArithmeticTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_WIDE_REGISTER_ARITHMETIC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterWideRegisterArithmeticTestVtable {
        destroy: InterpreterTestInterpreterWideRegisterArithmeticTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterWideRegisterArithmeticTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterWideRegisterArithmeticTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCallWideRegistersTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterCallWideRegistersTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut pass: i32 = 0;
        while pass < 3 {
            {
                rt::object!(os = ostringstream::construct());
                let mut i: i32 = 0;
                while i < pass.wrapping_mul(97) {
                    print_str(
                        ostream::shl_i32(
                            print_str(
                                ostream::shl_i32(print_str(os as *mut ostream, c"var x".as_ptr()), i),
                                c" = ".as_ptr(),
                            ),
                            i,
                        ),
                        c"\n".as_ptr(),
                    );
                    i += 1;
                }
                print_str(os as *mut ostream, c"return String.fromCharCode(".as_ptr());
                ostream::shl_i32(os as *mut ostream, START_CHAR);
                let mut i: i32 = 1;
                while i < TEST_BODY_LENGTH {
                    ostream::shl_i32(print_str(os as *mut ostream, c",".as_ptr()), START_CHAR + i % TEST_BODY_PERIOD);
                    i += 1;
                }
                print_str(os as *mut ostream, c");".as_ptr());
                rt::local!(source, string);
                {
                    rt::temp!(t, string);
                    ostringstream::str(t.p(), os);
                    InterpreterTester::source_for_body(source, string::c_str(t.live()));
                }
                let _source = rt::guard(source);
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_val = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                let return_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(return_val);
                let _cmp =
                    cmp_eq_impl_i32_lhs::<u32>(String::length(return_string.arrow().arrow().arrow()), TEST_BODY_LENGTH);
                rt::check!(_cmp, v8_fatal, c"return_string->length() == kLength");
                let mut i: i32 = 0;
                while i < TEST_BODY_LENGTH {
                    let _cmp = cmp_eq_impl_u16(
                        String::get(return_string.arrow().arrow().arrow(), i as u32),
                        65 + i % TEST_BODY_PERIOD,
                    );
                    rt::check!(_cmp, v8_fatal, c"return_string->Get(i) == 65 + (i % kPeriod)");
                    i += 1;
                }
            }
            pass += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CALL_WIDE_REGISTERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_call_wide_registers_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CALL_WIDE_REGISTERS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterCallWideRegisters".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4218)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4218), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4218), UniquePtrInterpreterTestInterpreterCallWideRegistersTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterCallWideRegistersTest>, UniquePtrInterpreterTestInterpreterCallWideRegistersTest>(TestFactoryImpl::<InterpreterTestInterpreterCallWideRegistersTest>::new_interpreter_test_interpreter_call_wide_registers_test())).0) as *mut TestFactoryBase)
    };
}

pub const TEST_BODY_PERIOD: i32 = 25;

pub const TEST_BODY_LENGTH: i32 = 512;

pub const START_CHAR: i32 = 65;

impl InterpreterTestInterpreterCallWideRegistersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_CALL_WIDE_REGISTERS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterCallWideRegistersTestVtable {
        destroy: InterpreterTestInterpreterCallWideRegistersTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterCallWideRegistersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterCallWideRegistersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterWideParametersPickOneTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterWideParametersPickOneTest {
    pub unsafe fn test_body(this: *mut Self) {
        for parameter in 0..10i32 {
            rt::object!(os = ostringstream::construct());
            {
                rt::temp!(t, string);
                print_str(
                    print_string(print_str(os as *mut ostream, c"function ".as_ptr()), {
                        InterpreterTester::function_name(t.p());
                        t.live()
                    }),
                    c"(arg) {\n".as_ptr(),
                );
            }
            print_str(os as *mut ostream, c"  function selector(i".as_ptr());
            for i in 0..PARAMETER_COUNT {
                ostream::shl_i32(print_str(print_str(os as *mut ostream, c",".as_ptr()), c"a".as_ptr()), i);
            }
            print_str(os as *mut ostream, c") {\n".as_ptr());
            print_str(
                ostream::shl_i32(print_str(os as *mut ostream, c"  return a".as_ptr()), parameter),
                c";\n".as_ptr(),
            );
            print_str(os as *mut ostream, c"  };\n".as_ptr());
            print_str(os as *mut ostream, c"  return selector(arg".as_ptr());
            for i in 0..PARAMETER_COUNT {
                ostream::shl_i32(print_str(os as *mut ostream, c",".as_ptr()), i);
            }
            print_str(os as *mut ostream, c");".as_ptr());
            print_str(os as *mut ostream, c"}\n".as_ptr());
            let mut source = rt::room!(string);
            ostringstream::str(&raw mut source, os);
            let _source = rt::guard(&raw mut source);
            rt::object!(
                tester = InterpreterTester::construct(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    string::c_str(&raw const source),
                    c"*".as_ptr()
                )
            );
            let mut callable = rt::room!(InterpreterCallableUndefinedReceiverObject);
            InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiverObject, 1>(&raw mut callable, tester);
            let arg = Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                Smi::from_int(0xAA55),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            ));
            let return_value = DirectHandle::<Object>::from_handle(
                InterpreterCallableUndefinedReceiverObject::call(&raw mut callable, arg).to_handle_checked(),
            );
            let actual = cast::<TaggedObject, TaggedSmi, Smi, Object>(return_value.deref_object());
            check_eq!(actual.value(), parameter, c"actual.value() == parameter");
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_WIDE_PARAMETERS_PICK_ONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_wide_parameters_pick_one_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_WIDE_PARAMETERS_PICK_ONE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterWideParametersPickOne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                4246,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                4246,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                4246,
            ),
            UniquePtrInterpreterTestInterpreterWideParametersPickOneTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterWideParametersPickOneTest>,
                    UniquePtrInterpreterTestInterpreterWideParametersPickOneTest,
                >(TestFactoryImpl::<
                    InterpreterTestInterpreterWideParametersPickOneTest,
                >::new_interpreter_test_interpreter_wide_parameters_pick_one_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub const PARAMETER_COUNT: i32 = 130;

impl InterpreterTestInterpreterWideParametersPickOneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_WIDE_PARAMETERS_PICK_ONE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterWideParametersPickOneTestVtable {
        destroy: InterpreterTestInterpreterWideParametersPickOneTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterWideParametersPickOneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterWideParametersPickOneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterWideParametersSummationTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterWideParametersSummationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(os = ostringstream::construct());
        {
            rt::temp!(t, string);
            print_str(
                print_string(print_str(os as *mut ostream, c"function ".as_ptr()), {
                    InterpreterTester::function_name(t.p());
                    t.live()
                }),
                c"(arg) {\n".as_ptr(),
            );
        }
        print_str(os as *mut ostream, c"  function summation(i".as_ptr());
        let mut i: i32 = 0;
        while i < *TEST_BODY_PARAMETER_COUNT.p() {
            ostream::shl_i32(print_str(print_str(os as *mut ostream, c",".as_ptr()), c"a".as_ptr()), i);
            i += 1;
        }
        print_str(os as *mut ostream, c") {\n".as_ptr());
        print_str(
            ostream::shl_i32(print_str(os as *mut ostream, c"    var sum = ".as_ptr()), *BASE_VALUE.p()),
            c";\n".as_ptr(),
        );
        print_str(os as *mut ostream, c"    switch(i) {\n".as_ptr());
        let mut i: i32 = 0;
        while i < *TEST_BODY_PARAMETER_COUNT.p() {
            let j = (*TEST_BODY_PARAMETER_COUNT.p()).wrapping_sub(i).wrapping_sub(1);
            print_str(
                ostream::shl_i32(
                    print_str(
                        ostream::shl_i32(print_str(os as *mut ostream, c"      case ".as_ptr()), j),
                        c": sum += a".as_ptr(),
                    ),
                    j,
                ),
                c";\n".as_ptr(),
            );
            i += 1;
        }
        print_str(os as *mut ostream, c"  }\n".as_ptr());
        print_str(os as *mut ostream, c"    return sum;\n".as_ptr());
        print_str(os as *mut ostream, c"  };\n".as_ptr());
        print_str(os as *mut ostream, c"  return summation(arg".as_ptr());
        let mut i: i32 = 0;
        while i < *TEST_BODY_PARAMETER_COUNT.p() {
            ostream::shl_i32(print_str(os as *mut ostream, c",".as_ptr()), i);
            i += 1;
        }
        print_str(os as *mut ostream, c");".as_ptr());
        print_str(os as *mut ostream, c"}\n".as_ptr());
        let mut source = rt::room!(string);
        ostringstream::str(&raw mut source, os);
        let _source = rt::guard(&raw mut source);
        rt::object!(
            tester = InterpreterTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                string::c_str(&raw const source),
                c"*".as_ptr()
            )
        );
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiverObject);
        InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiverObject, 1>(&raw mut callable, tester);
        let mut i: i32 = 0;
        while i < *TEST_BODY_PARAMETER_COUNT.p() {
            let arg = Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                Smi::from_int(i),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            ));
            let return_value = DirectHandle::<Object>::from_handle(
                InterpreterCallableUndefinedReceiverObject::call(&raw mut callable, arg).to_handle_checked(),
            );
            let expected = (*BASE_VALUE.p()).wrapping_add(i.wrapping_mul(i + 1) / 2);
            let actual = cast::<TaggedObject, TaggedSmi, Smi, Object>(return_value.deref_object());
            check_eq!(actual.value(), expected, c"actual.value() == expected");
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_WIDE_PARAMETERS_SUMMATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_wide_parameters_summation_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_WIDE_PARAMETERS_SUMMATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterWideParametersSummation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                4276,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                4276,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                4276,
            ),
            UniquePtrInterpreterTestInterpreterWideParametersSummationTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterWideParametersSummationTest>,
                    UniquePtrInterpreterTestInterpreterWideParametersSummationTest,
                >(TestFactoryImpl::<
                    InterpreterTestInterpreterWideParametersSummationTest,
                >::new_interpreter_test_interpreter_wide_parameters_summation_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_PARAMETER_COUNT: rt::Global<i32> = rt::Global::new(200);

pub static BASE_VALUE: rt::Global<i32> = rt::Global::new(17000);

impl InterpreterTestInterpreterWideParametersSummationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_WIDE_PARAMETERS_SUMMATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterWideParametersSummationTestVtable {
        destroy: InterpreterTestInterpreterWideParametersSummationTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterWideParametersSummationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterWideParametersSummationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterWithStatementTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterWithStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut with_stmt: [pair<*const i8, Handle<Object>>; 4] = [
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<23, Smi>(
                rt::literal(b"with({x:42}) return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(42), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<34, Smi>(
                rt::literal(b"with({}) { var y = 10; return y;}\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(10), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<85, Smi>(
                rt::literal(b"var y = {x:42}; function inner() {   var x = 20;   with(y) return x;}return inner();\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(42), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<87, Smi>(
                rt::literal(
                    b"var y = {x:42}; function inner(o) {   var x = 20;   with(o) return x;}return inner(y);\0",
                ),
                handle::<TaggedSmi, Smi>(Smi::from_int(42), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(with_stmt) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut with_stmt as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut with_stmt as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *with_stmt[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_WITH_STATEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_with_statement_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_WITH_STATEMENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterWithStatement".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4316)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4316), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4316), UniquePtrInterpreterTestInterpreterWithStatementTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterWithStatementTest>, UniquePtrInterpreterTestInterpreterWithStatementTest>(TestFactoryImpl::<InterpreterTestInterpreterWithStatementTest>::new_interpreter_test_interpreter_with_statement_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterWithStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_WITH_STATEMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterWithStatementTestVtable {
        destroy: InterpreterTestInterpreterWithStatementTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterWithStatementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterWithStatementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterClassLiteralsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterClassLiteralsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut examples: [pair<*const i8, Handle<Object>>; 7] = [pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<104, Smi>(rt::literal(b"class C {\n  constructor(x) { this.x_ = x; }\n  method() { return this.x_; }\n}\nreturn new C(99).method();\0"), handle::<TaggedSmi, Smi>(Smi::from_int(99), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<115, Smi>(rt::literal(b"class C {\n  constructor(x) { this.x_ = x; }\n  static static_method(x) { return x; }\n}\nreturn C.static_method(101);\0"), handle::<TaggedSmi, Smi>(Smi::from_int(101), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<55, Smi>(rt::literal(b"class C {\n  get x() { return 102; }\n}\nreturn new C().x\0"), handle::<TaggedSmi, Smi>(Smi::from_int(102), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<56, Smi>(rt::literal(b"class C {\n  static get x() { return 103; }\n}\nreturn C.x\0"), handle::<TaggedSmi, Smi>(Smi::from_int(103), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<148, Smi>(rt::literal(b"class C {\n  constructor() { this.x_ = 0; }  set x(value) { this.x_ = value; }\n  get x() { return this.x_; }\n}\nvar c = new C();c.x = 104;return c.x;\0"), handle::<TaggedSmi, Smi>(Smi::from_int(104), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<112, Smi>(rt::literal(b"var x = 0;class C {\n  static set x(value) { x = value; }\n  static get x() { return x; }\n}\nC.x = 105;return C.x;\0"), handle::<TaggedSmi, Smi>(Smi::from_int(105), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<78, Smi>(rt::literal(b"var method = 'f';class C {\n  [method]() { return 106; }\n}\nreturn new C().f();\0"), handle::<TaggedSmi, Smi>(Smi::from_int(106), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))];
        let mut i: usize = 0;
        while i < arraysize!(examples) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut examples as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        c"*".as_ptr()
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut examples as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *examples[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CLASS_LITERALS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_class_literals_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CLASS_LITERALS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterClassLiterals".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4347)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4347), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4347), UniquePtrInterpreterTestInterpreterClassLiteralsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterClassLiteralsTest>, UniquePtrInterpreterTestInterpreterClassLiteralsTest>(TestFactoryImpl::<InterpreterTestInterpreterClassLiteralsTest>::new_interpreter_test_interpreter_class_literals_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterClassLiteralsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_CLASS_LITERALS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterClassLiteralsTestVtable {
        destroy: InterpreterTestInterpreterClassLiteralsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterClassLiteralsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterClassLiteralsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterClassAndSuperClassTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterClassAndSuperClassTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut examples: [pair<*const i8, Handle<Object>>; 5] = [pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<222, Smi>(rt::literal(b"class A {\n  constructor(x) { this.x_ = x; }\n  method() { return this.x_; }\n}\nclass B extends A {\n   constructor(x, y) { super(x); this.y_ = y; }\n   method() { return super.method() + 1; }\n}\nreturn new B(998, 0).method();\n\0"), handle::<TaggedSmi, Smi>(Smi::from_int(999), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<197, Smi>(rt::literal(b"class A {\n  constructor() { this.x_ = 2; this.y_ = 3; }\n}\nclass B extends A {\n  constructor() { super(); }  method() { this.x_++; this.y_++; return this.x_ + this.y_; }\n}\nreturn new B().method();\n\0"), handle::<TaggedSmi, Smi>(Smi::from_int(7), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<138, Smi>(rt::literal(b"var calls = 0;\nclass B {}\nB.prototype.x = 42;\nclass C extends B {\n  constructor() {\n    super();\n    calls++;\n  }\n}\nnew C;\nreturn calls;\n\0"), handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<168, Smi>(rt::literal(b"class A {\n  method() { return 1; }\n  get x() { return 2; }\n}\nclass B extends A {\n  method() { return super.x === 2 ? super.method() : -1; }\n}\nreturn new B().method();\n\0"), handle::<TaggedSmi, Smi>(Smi::from_int(1), TestWithIsolate::i_isolate(this as *const TestWithIsolate))), pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<77, Smi>(rt::literal(b"var object = { setY(v) { super.y = v; }};\nobject.setY(10);\nreturn object.y;\n\0"), handle::<TaggedSmi, Smi>(Smi::from_int(10), TestWithIsolate::i_isolate(this as *const TestWithIsolate)))];
        let mut i: usize = 0;
        while i < arraysize!(examples) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut examples as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        c"*".as_ptr()
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut examples as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *examples[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CLASS_AND_SUPER_CLASS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_class_and_super_class_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CLASS_AND_SUPER_CLASS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterClassAndSuperClass".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4406)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4406), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4406), UniquePtrInterpreterTestInterpreterClassAndSuperClassTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterClassAndSuperClassTest>, UniquePtrInterpreterTestInterpreterClassAndSuperClassTest>(TestFactoryImpl::<InterpreterTestInterpreterClassAndSuperClassTest>::new_interpreter_test_interpreter_class_and_super_class_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterClassAndSuperClassTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_CLASS_AND_SUPER_CLASS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterClassAndSuperClassTestVtable {
        destroy: InterpreterTestInterpreterClassAndSuperClassTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterClassAndSuperClassTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterClassAndSuperClassTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConstDeclarationTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterConstDeclarationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        // const declarations are block scoped.
        let mut const_decl: [pair<*const i8, Handle<Object>>; 12] = [
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<23, Smi>(
                rt::literal(b"const x = 3; return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(3), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<34, Smi>(
                rt::literal(b"let x = 10; x = x + 20; return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(30), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<30, Smi>(
                rt::literal(b"let x = 10; x = 20; return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(20), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<25, Smi>(
                rt::literal(b"let x; x = 20; return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(20), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<17, Undefined>(
                rt::literal(b"let x; return x;\0"),
                FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<38, Smi>(
                rt::literal(b"var x = 10; { let x = 30; } return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(10), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<38, Smi>(
                rt::literal(b"let x = 10; { let x = 20; } return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(10), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<43, Smi>(
                rt::literal(b"var x = 10; eval('let x = 20;'); return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(10), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<45, Smi>(
                rt::literal(b"var x = 10; eval('const x = 20;'); return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(10), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<40, Smi>(
                rt::literal(b"var x = 10; { const x = 20; } return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(10), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<50, Smi>(
                rt::literal(b"var x = 10; { const x = 20; return x;} return -1;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(20), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<82, Smi>(
                rt::literal(
                    b"var a = 10;\nfor (var i = 0; i < 10; ++i) {\n const x = i;\n a = a + x;\n}\nreturn a;\n\0",
                ),
                handle::<TaggedSmi, Smi>(Smi::from_int(55), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
        ];
        // Tests for sloppy mode.
        let mut i: usize = 0;
        while i < arraysize!(const_decl) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut const_decl as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut const_decl as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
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
                let mut strict_body = rt::room!(string);
                add_str(
                    &raw mut strict_body,
                    c"'use strict'; ".as_ptr(),
                    &mut rt::scoped(string::with_s(
                        (*(&raw mut const_decl as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                let _strict_body = rt::guard(&raw mut strict_body);
                rt::object!(string, source = InterpreterTester::source_for_body(string::c_str(&raw const strict_body)));
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut const_decl as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *const_decl[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONST_DECLARATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_const_declaration_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONST_DECLARATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterConstDeclaration".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4463)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4463), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4463), UniquePtrInterpreterTestInterpreterConstDeclarationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterConstDeclarationTest>, UniquePtrInterpreterTestInterpreterConstDeclarationTest>(TestFactoryImpl::<InterpreterTestInterpreterConstDeclarationTest>::new_interpreter_test_interpreter_const_declaration_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterConstDeclarationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_CONST_DECLARATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterConstDeclarationTestVtable {
        destroy: InterpreterTestInterpreterConstDeclarationTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterConstDeclarationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterConstDeclarationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConstDeclarationLookupSlotsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterConstDeclarationLookupSlotsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut const_decl: [pair<*const i8, Handle<Object>>; 4] = [
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<50, Smi>(
                rt::literal(b"const x = 3; function f1() {return x;}; return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(3), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<61, Smi>(
                rt::literal(b"let x = 10; x = x + 20; function f1() {return x;}; return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(30), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<52, Smi>(
                rt::literal(b"let x; x = 20; function f1() {return x;}; return x;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(20), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<44, Undefined>(
                rt::literal(b"let x; function f1() {return x;}; return x;\0"),
                FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
            ),
        ];
        // Tests for sloppy mode.
        let mut i: usize = 0;
        while i < arraysize!(const_decl) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut const_decl as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut const_decl as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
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
                let mut strict_body = rt::room!(string);
                add_str(
                    &raw mut strict_body,
                    c"'use strict'; ".as_ptr(),
                    &mut rt::scoped(string::with_s(
                        (*(&raw mut const_decl as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                let _strict_body = rt::guard(&raw mut strict_body);
                rt::object!(string, source = InterpreterTester::source_for_body(string::c_str(&raw const strict_body)));
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut const_decl as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *const_decl[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONST_DECLARATION_LOOKUP_SLOTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_const_declaration_lookup_slots_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONST_DECLARATION_LOOKUP_SLOTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterConstDeclarationLookupSlots".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4517)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4517), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4517), UniquePtrInterpreterTestInterpreterConstDeclarationLookupSlotsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterConstDeclarationLookupSlotsTest>, UniquePtrInterpreterTestInterpreterConstDeclarationLookupSlotsTest>(TestFactoryImpl::<InterpreterTestInterpreterConstDeclarationLookupSlotsTest>::new_interpreter_test_interpreter_const_declaration_lookup_slots_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterConstDeclarationLookupSlotsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_CONST_DECLARATION_LOOKUP_SLOTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterConstDeclarationLookupSlotsTestVtable {
        destroy: InterpreterTestInterpreterConstDeclarationLookupSlotsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterConstDeclarationLookupSlotsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterConstDeclarationLookupSlotsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterConstInLookupContextChainTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterConstInLookupContextChainTest {
    pub unsafe fn test_body(this: *mut Self) {
        let prologue: *const i8 = c"function OuterMost() {\n  const outerConst = 10;\n  let outerLet = 20;\n  function Outer() {\n    function Inner() {\n      this.innerFunc = function() { ".as_ptr();
        let epilogue: *const i8 = c"      }\n    }\n    this.getInnerFunc =         function() {return new Inner().innerFunc;}\n  }\n  this.getOuterFunc =     function() {return new Outer().getInnerFunc();}}\nvar f = new OuterMost().getOuterFunc();\nf();\n".as_ptr();
        let mut const_decl: [pair<*const i8, Handle<Object>>; 6] = [
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<19, Smi>(
                rt::literal(b"return outerConst;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(10), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<17, Smi>(
                rt::literal(b"return outerLet;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(20), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<32, Smi>(
                rt::literal(b"outerLet = 30; return outerLet;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(30), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<36, Smi>(
                rt::literal(b"var outerLet = 40; return outerLet;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(40), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<40, Smi>(
                rt::literal(b"var outerConst = 50; return outerConst;\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(50), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<48, Smi>(
                rt::literal(b"try { outerConst = 30 } catch(e) { return -1; }\0"),
                handle::<TaggedSmi, Smi>(Smi::from_int(-1), TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(const_decl) {
            {
                let mut script = rt::room!(string);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    add(
                        t_3.p(),
                        {
                            *t.p() = string::with_s(prologue, rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            *t_2.p() = string::with_s(
                                (*(&raw mut const_decl as *mut pair<*const i8, Handle<Object>>).add(i)).first,
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                    );
                    add(&raw mut script, t_3.live(), {
                        *t_4.p() = string::with_s(epilogue, rt::zeroed!(allocator<i8>));
                        t_4.live()
                    });
                }
                let _script = rt::guard(&raw mut script);
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(&raw const script),
                        c"*".as_ptr()
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut const_decl as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *const_decl[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_CONST_IN_LOOKUP_CONTEXT_CHAIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_const_in_lookup_context_chain_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_CONST_IN_LOOKUP_CONTEXT_CHAIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterConstInLookupContextChain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                4554,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                4554,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                4554,
            ),
            UniquePtrInterpreterTestInterpreterConstInLookupContextChainTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterConstInLookupContextChainTest>,
                    UniquePtrInterpreterTestInterpreterConstInLookupContextChainTest,
                >(TestFactoryImpl::<
                    InterpreterTestInterpreterConstInLookupContextChainTest,
                >::new_interpreter_test_interpreter_const_in_lookup_context_chain_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterTestInterpreterConstInLookupContextChainTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_CONST_IN_LOOKUP_CONTEXT_CHAIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterConstInLookupContextChainTestVtable {
        destroy: InterpreterTestInterpreterConstInLookupContextChainTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterConstInLookupContextChainTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterConstInLookupContextChainTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterIllegalConstDeclarationTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterIllegalConstDeclarationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut const_decl: [pair<*const i8, *const i8>; 6] = [
            pair::<*const i8, *const i8>::with_t1(
                c"const x = x = 10 + 3; return x;".as_ptr(),
                c"Uncaught ReferenceError: Cannot access 'x' before initialization".as_ptr(),
            ),
            pair::<*const i8, *const i8>::with_t1(
                c"const x = 10; x = 20; return x;".as_ptr(),
                c"Uncaught TypeError: Assignment to constant variable.".as_ptr(),
            ),
            pair::<*const i8, *const i8>::with_t1(
                c"const x = 10; { x = 20; } return x;".as_ptr(),
                c"Uncaught TypeError: Assignment to constant variable.".as_ptr(),
            ),
            pair::<*const i8, *const i8>::with_t1(
                c"const x = 10; eval('x = 20;'); return x;".as_ptr(),
                c"Uncaught TypeError: Assignment to constant variable.".as_ptr(),
            ),
            pair::<*const i8, *const i8>::with_t1(
                c"let x = x + 10; return x;".as_ptr(),
                c"Uncaught ReferenceError: Cannot access 'x' before initialization".as_ptr(),
            ),
            pair::<*const i8, *const i8>::with_t1(
                c"'use strict'; (function f1() { f1 = 123; })() ".as_ptr(),
                c"Uncaught TypeError: Assignment to constant variable.".as_ptr(),
            ),
        ];
        // Tests for sloppy mode.
        let mut i: usize = 0;
        while i < arraysize!(const_decl) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut const_decl as *mut pair<*const i8, *const i8>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let message =
                    Message::get(Local::<Message>::arrow(&InterpreterTester::check_throws_return_message(tester)));
                let expected_string = TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    (*(&raw mut const_decl as *mut pair<*const i8, *const i8>).add(i)).second,
                );
                check!(
                    Maybe::<bool>::from_just_move(&mut Value::equals(
                        Local::<v8_primitive::String>::arrow(&raw const message) as *const Value,
                        WithContextMixin::<TestWithIsolateAndZone>::context(
                            this as *const WithContextMixin<TestWithIsolateAndZone>
                        ),
                        Local::<Value>::from_local(expected_string)
                    )),
                    c"message->Equals(context(), expected_string).FromJust()"
                );
            }
            i += 1;
        }
        // Tests for strict mode.
        let mut i: usize = 0;
        while i < arraysize!(const_decl) {
            {
                let mut strict_body = rt::room!(string);
                add_str(
                    &raw mut strict_body,
                    c"'use strict'; ".as_ptr(),
                    &mut rt::scoped(string::with_s(
                        (*(&raw mut const_decl as *mut pair<*const i8, *const i8>).add(i)).first,
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                let _strict_body = rt::guard(&raw mut strict_body);
                rt::object!(string, source = InterpreterTester::source_for_body(string::c_str(&raw const strict_body)));
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let message =
                    Message::get(Local::<Message>::arrow(&InterpreterTester::check_throws_return_message(tester)));
                let expected_string = TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    (*(&raw mut const_decl as *mut pair<*const i8, *const i8>).add(i)).second,
                );
                check!(
                    Maybe::<bool>::from_just_move(&mut Value::equals(
                        Local::<v8_primitive::String>::arrow(&raw const message) as *const Value,
                        WithContextMixin::<TestWithIsolateAndZone>::context(
                            this as *const WithContextMixin<TestWithIsolateAndZone>
                        ),
                        Local::<Value>::from_local(expected_string)
                    )),
                    c"message->Equals(context(), expected_string).FromJust()"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_ILLEGAL_CONST_DECLARATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_illegal_const_declaration_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_ILLEGAL_CONST_DECLARATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterIllegalConstDeclaration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                4597,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                4597,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                4597,
            ),
            UniquePtrInterpreterTestInterpreterIllegalConstDeclarationTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterIllegalConstDeclarationTest>,
                    UniquePtrInterpreterTestInterpreterIllegalConstDeclarationTest,
                >(TestFactoryImpl::<
                    InterpreterTestInterpreterIllegalConstDeclarationTest,
                >::new_interpreter_test_interpreter_illegal_const_declaration_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterTestInterpreterIllegalConstDeclarationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_ILLEGAL_CONST_DECLARATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterIllegalConstDeclarationTestVtable {
        destroy: InterpreterTestInterpreterIllegalConstDeclarationTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterIllegalConstDeclarationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterIllegalConstDeclarationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterGeneratorsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterGeneratorsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut tests: [pair<*const i8, Handle<Object>>; 3] = [
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<43, Undefined>(
                rt::literal(b"function* f() { }; return f().next().value\0"),
                FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<52, Number>(
                rt::literal(b"function* f() { yield 42 }; return f().next().value\0"),
                FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 42),
            ),
            pair::<*const i8, Handle<Object>>::with_u1_i8_array_handle::<70, Number>(
                rt::literal(b"function* f() { for (let x of [42]) yield x}; return f().next().value\0"),
                FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 42),
            ),
        ];
        let mut i: usize = 0;
        while i < arraysize!(tests) {
            {
                rt::object!(
                    string,
                    source = InterpreterTester::source_for_body(
                        (*(&raw mut tests as *mut pair<*const i8, Handle<Object>>).add(i)).first
                    )
                );
                rt::object!(
                    tester = InterpreterTester::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        string::c_str(source),
                        FUNCTION_NAME.p() as *const i8
                    )
                );
                let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
                InterpreterTester::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, tester);
                let return_value = DirectHandle::<Object>::from_handle(
                    InterpreterCallableUndefinedReceiver::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut tests as *mut pair<*const i8, Handle<Object>>).add(i)).second.deref_object()
                    ),
                    c"Object::SameValue(*return_value, *tests[i].second)"
                );
            }
            i += 1;
        }
    }
}

pub static INTERPRETER_TEST_INTERPRETER_GENERATORS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_generators_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_GENERATORS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterGenerators".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4634)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4634), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4634), UniquePtrInterpreterTestInterpreterGeneratorsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterGeneratorsTest>, UniquePtrInterpreterTestInterpreterGeneratorsTest>(TestFactoryImpl::<InterpreterTestInterpreterGeneratorsTest>::new_interpreter_test_interpreter_generators_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterGeneratorsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_GENERATORS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterGeneratorsTestVtable {
        destroy: InterpreterTestInterpreterGeneratorsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterGeneratorsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterGeneratorsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterWithNativeStackTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterWithNativeStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        // "Always sparkplug" messes with this test.
        if V8_FLAGS.always_sparkplug.to_bool() {
            return;
        }
        rt::object!(
            code_event_logger =
                FakeCodeEventLogger::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
        );
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).interpreted_frames_native_stack, true);
        check!(
            Logger::add_listener(
                Isolate::logger(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                &raw mut (*code_event_logger).base.base
            ),
            c"i_isolate()->logger()->AddListener(&code_event_logger)"
        );
        let source_text: *const i8 = c"function testInterpreterWithNativeStack(a,b) { return a + b };".as_ptr();
        let o = DirectHandle::<Object>::from_direct_handle_js_function(Utils::open_direct_handle_script(
            Local::<Script>::deref(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                WithContextMixin::<TestWithIsolateAndZone>::context(
                    this as *const WithContextMixin<TestWithIsolateAndZone>,
                ),
                MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                    InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate)
                        as *mut v8_isolate::Isolate,
                    source_text,
                    NewStringType::Normal,
                    -1,
                )),
                std::ptr::null_mut::<ScriptOrigin>(),
            ))),
        ));
        let f = cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(o);
        check!(
            SharedFunctionInfo::has_bytecode_array(JSFunction::shared(f.arrow().arrow().arrow()).arrow()),
            c"f->shared()->HasBytecodeArray()"
        );
        let code = SharedFunctionInfo::get_code(
            JSFunction::shared(f.arrow().arrow().arrow()).arrow(),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let interpreter_entry_trampoline = DirectHandle::<Code>::from_handle(Builtins::code_handle(
            Isolate::builtins(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            builtin::InterpreterEntryTrampoline,
        ));
        check!(is_code_heap_object(code.base), c"IsCode(code)");
        check!(Code::is_interpreter_trampoline_builtin(code.arrow()), c"code->is_interpreter_trampoline_builtin()");
        let _cmp = cmp_ne_impl_usize(
            code.base.address(),
            HeapObject::address(interpreter_entry_trampoline.arrow().arrow().arrow() as *const HeapObject),
        );
        rt::check!(_cmp, v8_fatal, c"code.address() != interpreter_entry_trampoline->address()");
        check!(
            Logger::remove_listener(
                Isolate::logger(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                &raw mut (*code_event_logger).base.base
            ),
            c"i_isolate()->logger()->RemoveListener(&code_event_logger)"
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_WITH_NATIVE_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_with_native_stack_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_WITH_NATIVE_STACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterWithNativeStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4657)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4657), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4657), UniquePtrInterpreterTestInterpreterWithNativeStackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterWithNativeStackTest>, UniquePtrInterpreterTestInterpreterWithNativeStackTest>(TestFactoryImpl::<InterpreterTestInterpreterWithNativeStackTest>::new_interpreter_test_interpreter_with_native_stack_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterWithNativeStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_WITH_NATIVE_STACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterWithNativeStackTestVtable {
        destroy: InterpreterTestInterpreterWithNativeStackTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterWithNativeStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterWithNativeStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterGetBytecodeHandlerTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterGetBytecodeHandlerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let interpreter = Isolate::interpreter(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        // Test that single-width bytecode handlers deserializer correctly.
        let wide_handler = Interpreter::get_bytecode_handler(interpreter, Bytecode::Wide, operand_scale::SINGLE);
        let _cmp = cmp_eq_impl_builtin(Code::builtin_id(wide_handler.arrow()), builtin::WideHandler);
        rt::check!(_cmp, v8_fatal, c"wide_handler->builtin_id() == Builtin::kWideHandler");
        let add_handler = Interpreter::get_bytecode_handler(interpreter, Bytecode::Add, operand_scale::SINGLE);
        let _cmp = cmp_eq_impl_builtin(Code::builtin_id(add_handler.arrow()), builtin::AddHandler);
        rt::check!(_cmp, v8_fatal, c"add_handler->builtin_id() == Builtin::kAddHandler");
        // Test that double-width bytecode handlers deserializer correctly, including
        // an illegal bytecode handler since there is no Wide.Wide handler.
        let wide_wide_handler = Interpreter::get_bytecode_handler(interpreter, Bytecode::Wide, operand_scale::DOUBLE);
        let _cmp = cmp_eq_impl_builtin(Code::builtin_id(wide_wide_handler.arrow()), builtin::IllegalHandler);
        rt::check!(_cmp, v8_fatal, c"wide_wide_handler->builtin_id() == Builtin::kIllegalHandler");
        let add_wide_handler = Interpreter::get_bytecode_handler(interpreter, Bytecode::Add, operand_scale::DOUBLE);
        let _cmp = cmp_eq_impl_builtin(Code::builtin_id(add_wide_handler.arrow()), builtin::AddWideHandler);
        rt::check!(_cmp, v8_fatal, c"add_wide_handler->builtin_id() == Builtin::kAddWideHandler");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_GET_BYTECODE_HANDLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_get_bytecode_handler_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_GET_BYTECODE_HANDLER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterGetBytecodeHandler".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4691)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4691), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4691), UniquePtrInterpreterTestInterpreterGetBytecodeHandlerTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterGetBytecodeHandlerTest>, UniquePtrInterpreterTestInterpreterGetBytecodeHandlerTest>(TestFactoryImpl::<InterpreterTestInterpreterGetBytecodeHandlerTest>::new_interpreter_test_interpreter_get_bytecode_handler_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterGetBytecodeHandlerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_INTERPRETER_GET_BYTECODE_HANDLER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterGetBytecodeHandlerTestVtable {
        destroy: InterpreterTestInterpreterGetBytecodeHandlerTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterGetBytecodeHandlerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterGetBytecodeHandlerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCollectSourcePositionsTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterCollectSourcePositionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).enable_lazy_source_positions, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_lazy_source_positions, false);
        let source: *const i8 = c"(function () {\n  return 1;\n})".as_ptr();
        let function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
            Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(compile_run(source)))),
        );
        let sfi = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(function.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let bytecode_array = DirectHandle::<BytecodeArray>::with_object(
            SharedFunctionInfo::get_bytecode_array_isolate(
                sfi.arrow().arrow().arrow(),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            ),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        check!(
            !BytecodeArray::has_source_position_table(bytecode_array.arrow().arrow().arrow()),
            c"!bytecode_array->HasSourcePositionTable()"
        );
        Compiler::collect_source_positions(TestWithIsolate::i_isolate(this as *const TestWithIsolate), sfi);
        let source_position_table = BytecodeArray::source_position_table(bytecode_array.arrow().arrow().arrow());
        check!(
            BytecodeArray::has_source_position_table(bytecode_array.arrow().arrow().arrow()),
            c"bytecode_array->HasSourcePositionTable()"
        );
        let _cmp = cmp_gt_impl_lhs_u32(
            *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::length(
                source_position_table.arrow() as *const TrustedFixedArrayBase
            )),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"source_position_table->length().value() > 0u");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_collect_source_positions_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InterpreterCollectSourcePositions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                4718,
            ))
            .0,
            get_type_id_interpreter_test(),
            SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                4718,
            ),
            SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(),
                4718,
            ),
            UniquePtrInterpreterTestInterpreterCollectSourcePositionsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InterpreterTestInterpreterCollectSourcePositionsTest>,
                    UniquePtrInterpreterTestInterpreterCollectSourcePositionsTest,
                >(TestFactoryImpl::<
                    InterpreterTestInterpreterCollectSourcePositionsTest,
                >::new_interpreter_test_interpreter_collect_source_positions_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterTestInterpreterCollectSourcePositionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterCollectSourcePositionsTestVtable {
        destroy: InterpreterTestInterpreterCollectSourcePositionsTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterCollectSourcePositionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterCollectSourcePositionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).enable_lazy_source_positions, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_lazy_source_positions, false);
        let source: *const i8 = c"(function () {\n  return 1;\n})".as_ptr();
        let function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
            Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(compile_run(source)))),
        );
        let sfi = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(function.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let bytecode_array = DirectHandle::<BytecodeArray>::with_object(
            SharedFunctionInfo::get_bytecode_array_isolate(
                sfi.arrow().arrow().arrow(),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            ),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        check!(
            !BytecodeArray::has_source_position_table(bytecode_array.arrow().arrow().arrow()),
            c"!bytecode_array->HasSourcePositionTable()"
        );
        // Make the stack limit the same as the current position so recompilation
        // overflows.
        let previous_limit =
            StackGuard::real_climit(Isolate::stack_guard(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        StackGuard::set_stack_limit(
            Isolate::stack_guard(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            get_current_stack_position(),
        );
        Compiler::collect_source_positions(TestWithIsolate::i_isolate(this as *const TestWithIsolate), sfi);
        // Stack overflowed so source position table can be returned but is empty.
        let mut source_position_table = BytecodeArray::source_position_table(bytecode_array.arrow().arrow().arrow());
        check!(
            !BytecodeArray::has_source_position_table(bytecode_array.arrow().arrow().arrow()),
            c"!bytecode_array->HasSourcePositionTable()"
        );
        check_eq_2!(
            *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::length(
                source_position_table.arrow() as *const TrustedFixedArrayBase
            )),
            0,
            c"source_position_table->length().value() == 0u"
        );
        // Reset the stack limit and try again.
        StackGuard::set_stack_limit(
            Isolate::stack_guard(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            previous_limit,
        );
        Compiler::collect_source_positions(TestWithIsolate::i_isolate(this as *const TestWithIsolate), sfi);
        source_position_table = BytecodeArray::source_position_table(bytecode_array.arrow().arrow().arrow());
        check!(
            BytecodeArray::has_source_position_table(bytecode_array.arrow().arrow().arrow()),
            c"bytecode_array->HasSourcePositionTable()"
        );
        let _cmp = cmp_gt_impl_lhs_u32(
            *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::length(
                source_position_table.arrow() as *const TrustedFixedArrayBase
            )),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"source_position_table->length().value() > 0u");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_STACK_OVERFLOW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_collect_source_positions_stack_overflow_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_STACK_OVERFLOW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterCollectSourcePositions_StackOverflow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4744)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4744), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4744), UniquePtrInterpreterTestInterpreterCollectSourcePositionsStackOverflowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest>, UniquePtrInterpreterTestInterpreterCollectSourcePositionsStackOverflowTest>(TestFactoryImpl::<InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest>::new_interpreter_test_interpreter_collect_source_positions_stack_overflow_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_STACK_OVERFLOW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterCollectSourcePositionsStackOverflowTestVtable {
        destroy: InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterCollectSourcePositionsStackOverflowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).enable_lazy_source_positions, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_lazy_source_positions, false);
        let source: *const i8 = c"\n      (function () {\n        throw new Error();\n      });\n      ".as_ptr();
        let function = DirectHandle::<JSFunction>::from_handle(cast::<
            Handle<JSReceiver>,
            Handle<JSFunction>,
            JSFunction,
            JSReceiver,
        >(Utils::open_handle_function(
            Local::<Function>::deref(&Local::<Function>::cast(compile_run(source))),
        )));
        let sfi = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(function.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // This is the bytecode for the top-level iife.
        let bytecode_array = DirectHandle::<BytecodeArray>::with_object(
            SharedFunctionInfo::get_bytecode_array_isolate(
                sfi.arrow().arrow().arrow(),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            ),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        check!(
            !BytecodeArray::has_source_position_table(bytecode_array.arrow().arrow().arrow()),
            c"!bytecode_array->HasSourcePositionTable()"
        );
        {
            rt::object!(
                try_catch = TryCatch::construct(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate) as *mut v8_isolate::Isolate
                )
            );
            let result = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                DirectHandle::<Object>::from_direct_handle_js_function(function),
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                )),
                ConstVector::<DirectHandle<Object>>::new(),
            ));
            check!(result.is_null(), c"result.is_null()");
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        }
        // The exception was caught but source positions were not retrieved from it so
        // there should be no source position table.
        check!(
            !BytecodeArray::has_source_position_table(bytecode_array.arrow().arrow().arrow()),
            c"!bytecode_array->HasSourcePositionTable()"
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_THROW_FROM1ST_FRAME_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_collect_source_positions_throw_from1st_frame_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_THROW_FROM1ST_FRAME_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterCollectSourcePositions_ThrowFrom1stFrame".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4781)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4781), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4781), UniquePtrInterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest>, UniquePtrInterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest>(TestFactoryImpl::<InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest>::new_interpreter_test_interpreter_collect_source_positions_throw_from1st_frame_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_THROW_FROM1ST_FRAME_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTestVtable {
        destroy: InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterCollectSourcePositionsThrowFrom1stFrameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).enable_lazy_source_positions, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_lazy_source_positions, false);
        let source: *const i8 = c"\n      (function () {\n        (function () {\n          throw new Error();\n        })();\n      });\n      ".as_ptr();
        let function = DirectHandle::<JSFunction>::from_handle(cast::<
            Handle<JSReceiver>,
            Handle<JSFunction>,
            JSFunction,
            JSReceiver,
        >(Utils::open_handle_function(
            Local::<Function>::deref(&Local::<Function>::cast(compile_run(source))),
        )));
        let sfi = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(function.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // This is the bytecode for the top-level iife.
        let bytecode_array = DirectHandle::<BytecodeArray>::with_object(
            SharedFunctionInfo::get_bytecode_array_isolate(
                sfi.arrow().arrow().arrow(),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            ),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        check!(
            !BytecodeArray::has_source_position_table(bytecode_array.arrow().arrow().arrow()),
            c"!bytecode_array->HasSourcePositionTable()"
        );
        {
            rt::object!(
                try_catch = TryCatch::construct(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate) as *mut v8_isolate::Isolate
                )
            );
            let result = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                DirectHandle::<Object>::from_direct_handle_js_function(function),
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                )),
                ConstVector::<DirectHandle<Object>>::new(),
            ));
            check!(result.is_null(), c"result.is_null()");
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        }
        // The exception was caught but source positions were not retrieved from it so
        // there should be no source position table.
        check!(
            !BytecodeArray::has_source_position_table(bytecode_array.arrow().arrow().arrow()),
            c"!bytecode_array->HasSourcePositionTable()"
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_THROW_FROM2ND_FRAME_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_collect_source_positions_throw_from2nd_frame_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_THROW_FROM2ND_FRAME_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterCollectSourcePositions_ThrowFrom2ndFrame".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4814)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4814), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4814), UniquePtrInterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest>, UniquePtrInterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest>(TestFactoryImpl::<InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest>::new_interpreter_test_interpreter_collect_source_positions_throw_from2nd_frame_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_THROW_FROM2ND_FRAME_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTestVtable {
        destroy: InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterCollectSourcePositionsThrowFrom2ndFrameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn check_string_equal(expected_ptr: *const i8, actual_ptr: *const i8) {
    check_not_null!(expected_ptr, c"(expected_ptr) != nullptr");
    check_not_null!(actual_ptr, c"(actual_ptr) != nullptr");
    rt::scoped!(string, expected = string::with_s(expected_ptr, rt::zeroed!(allocator<i8>)));
    rt::scoped!(string, actual = string::with_s(actual_ptr, rt::zeroed!(allocator<i8>)));
    let _cmp = cmp_eq_impl_string_2(&raw const expected, &raw const actual);
    rt::check!(_cmp, v8_fatal, c"expected == actual");
}

pub unsafe fn check_string_equal_object(expected_ptr: *const i8, actual_handle: DirectHandle<Object>) {
    rt::object!(
        utf8 = Utf8Value::construct(
            v8_isolate::Isolate::get_current(),
            Local::<Value>::from_local(Utils::to_local_string(cast::<
                DirectHandle<Object>,
                DirectHandle<String>,
                String,
                Object,
            >(actual_handle)))
        )
    );
    check_string_equal(expected_ptr, Utf8Value::deref_mut(utf8));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).enable_lazy_source_positions, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_lazy_source_positions, false);
        let source: *const i8 = c"\n      (function () {\n        try {\n          throw new Error();\n        } catch (e) {\n          return e.stack;\n        }\n      });\n      ".as_ptr();
        let function = DirectHandle::<JSFunction>::from_handle(cast::<
            Handle<JSReceiver>,
            Handle<JSFunction>,
            JSFunction,
            JSReceiver,
        >(Utils::open_handle_function(
            Local::<Function>::deref(&Local::<Function>::cast(compile_run(source))),
        )));
        let sfi = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(function.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let bytecode_array = DirectHandle::<BytecodeArray>::with_object(
            SharedFunctionInfo::get_bytecode_array_isolate(
                sfi.arrow().arrow().arrow(),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            ),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        check!(
            !BytecodeArray::has_source_position_table(bytecode_array.arrow().arrow().arrow()),
            c"!bytecode_array->HasSourcePositionTable()"
        );
        let result = DirectHandle::<Object>::from_handle(
            Execution::call(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                DirectHandle::<Object>::from_direct_handle_js_function(function),
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                )),
                ConstVector::<DirectHandle<Object>>::new(),
            )
            .to_handle_checked(),
        );
        check_string_equal_object(c"Error\n    at <anonymous>:4:17".as_ptr(), result);
        check!(
            BytecodeArray::has_source_position_table(bytecode_array.arrow().arrow().arrow()),
            c"bytecode_array->HasSourcePositionTable()"
        );
        let source_position_table = BytecodeArray::source_position_table(bytecode_array.arrow().arrow().arrow());
        let _cmp = cmp_gt_impl_lhs_u32(
            *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::length(
                source_position_table.arrow() as *const TrustedFixedArrayBase
            )),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"source_position_table->length().value() > 0u");
    }
}

pub static INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_GENERATE_STACK_TRACE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_collect_source_positions_generate_stack_trace_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_GENERATE_STACK_TRACE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterCollectSourcePositions_GenerateStackTrace".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4868)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4868), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4868), UniquePtrInterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest>, UniquePtrInterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest>(TestFactoryImpl::<InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest>::new_interpreter_test_interpreter_collect_source_positions_generate_stack_trace_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_COLLECT_SOURCE_POSITIONS_GENERATE_STACK_TRACE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTestVtable {
        destroy: InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterCollectSourcePositionsGenerateStackTraceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest {
    pub base: InterpreterTest,
}

impl InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let interpreter = Isolate::interpreter(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let lda_lookup_slot =
            Interpreter::get_bytecode_handler(interpreter, Bytecode::LdaLookupSlot, operand_scale::SINGLE);
        check_string_equal(c"LdaLookupSlotHandler".as_ptr(), Builtins::name(Code::builtin_id(lda_lookup_slot.arrow())));
        let wide_lda_lookup_slot =
            Interpreter::get_bytecode_handler(interpreter, Bytecode::LdaLookupSlot, operand_scale::DOUBLE);
        check_string_equal(
            c"LdaLookupSlotWideHandler".as_ptr(),
            Builtins::name(Code::builtin_id(wide_lda_lookup_slot.arrow())),
        );
        let extra_wide_lda_lookup_slot =
            Interpreter::get_bytecode_handler(interpreter, Bytecode::LdaLookupSlot, operand_scale::QUADRUPLE);
        check_string_equal(
            c"LdaLookupSlotExtraWideHandler".as_ptr(),
            Builtins::name(Code::builtin_id(extra_wide_lda_lookup_slot.arrow())),
        );
    }
}

pub static INTERPRETER_TEST_INTERPRETER_LOOKUP_NAME_OF_BYTECODE_HANDLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_interpreter_lookup_name_of_bytecode_handler_test_test_info() {
    *INTERPRETER_TEST_INTERPRETER_LOOKUP_NAME_OF_BYTECODE_HANDLER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InterpreterLookupNameOfBytecodeHandler".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4905)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4905), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4905), UniquePtrInterpreterTestInterpreterLookupNameOfBytecodeHandlerTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest>, UniquePtrInterpreterTestInterpreterLookupNameOfBytecodeHandlerTest>(TestFactoryImpl::<InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest>::new_interpreter_test_interpreter_lookup_name_of_bytecode_handler_test())).0) as *mut TestFactoryBase)
    };
}

impl InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INTERPRETER_TEST_INTERPRETER_LOOKUP_NAME_OF_BYTECODE_HANDLER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestInterpreterLookupNameOfBytecodeHandlerTestVtable {
        destroy: InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestInterpreterLookupNameOfBytecodeHandlerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTestUnoptimizedFrameSlotAlignmentTest {
    pub base: InterpreterTest,
}

impl InterpreterTestUnoptimizedFrameSlotAlignmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.jitless.to_bool() {
            return;
        }
        rt::object!(save_flags = SaveFlags::construct());
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).always_sparkplug, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sparkplug, true);
        *CALLBACK_COUNT.p() = 0;
        let v8_isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate) as *mut v8_isolate::Isolate;
        let check_frame_tmpl = FunctionTemplate::make(
            v8_isolate,
            Some(move |info: *const FunctionCallbackInfo<Value>| {
                let isolate = FunctionCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
                rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
                check!(!JavaScriptStackFrameIterator::done(it), c"!it.done()");
                let frame = JavaScriptStackFrameIterator::frame(it);
                check_eq_2!(
                    JavaScriptFrame::type_(frame),
                    *EXPECTED_FRAME_TYPE.p(),
                    c"frame->type() == expected_frame_type"
                );
                // Between the caller's register file and frame->sp() (which is the
                // API_CALLBACK_EXIT frame's caller_sp()) are:
                // - 2 outgoing JS argument slots (receiver + 1 argument)
                // - 4 FunctionCallbackInfo implicit argument slots pushed by
                //   CallApiCallback before enter_exit_frame.
                let outgoing_call_slots: i32 =
                    2 + ApiCallbackExitFrameConstants::FUNCTION_CALLBACK_INFO_API_ARGS_LENGTH;
                let slots_below_fp = (StackFrame::fp(frame as *const StackFrame)
                    .wrapping_sub(StackFrame::sp(frame as *const StackFrame))
                    / SYSTEM_POINTER_SIZE as usize) as i32;
                let fixed_and_register_slots_below_fp = slots_below_fp.wrapping_sub(outgoing_call_slots);
                let align_register_slots = false;
                let expected_register_slots: i32 = if align_register_slots {
                    round_up_x_i32(*EXPECTED_REGISTER_COUNT.p(), 2)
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
                        let padding_addr = StackFrame::fp(frame as *const StackFrame)
                            .wrapping_sub(fixed_and_register_slots_below_fp.wrapping_mul(SYSTEM_POINTER_SIZE) as usize);
                        check_eq_3!(
                            *memory::<usize>(padding_addr),
                            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base.ptr(),
                            c"base::Memory<Address>(padding_addr) == ReadOnlyRoots(isolate).undefined_value().ptr()"
                        );
                    }
                }
                ReturnValue::<Value>::set_local::<Value>(
                    &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                    FunctionCallbackInfo::<Value>::index(info, 0),
                );
                *CALLBACK_COUNT.p() = (*CALLBACK_COUNT.p()).wrapping_add(1);
            }),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixin::<
                TestWithIsolateAndZone,
            >::context(
                this as *const WithContextMixin<TestWithIsolateAndZone>,
            )))),
            WithContextMixin::<TestWithIsolateAndZone>::context(
                this as *const WithContextMixin<TestWithIsolateAndZone>,
            ),
            Local::<Value>::from_local(MaybeLocal::<v8_primitive::String>::to_local_checked(
                &mut v8_primitive::String::new_from_utf8(
                    v8_isolate,
                    c"check_frame".as_ptr(),
                    NewStringType::Normal,
                    -1,
                ),
            )),
            Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
                &mut FunctionTemplate::get_function(
                    Local::<FunctionTemplate>::arrow(&raw const check_frame_tmpl),
                    WithContextMixin::<TestWithIsolateAndZone>::context(
                        this as *const WithContextMixin<TestWithIsolateAndZone>,
                    ),
                ),
            )),
        ));
        // Include functions with:
        // - small register counts (< 16, unrolled prologue_fill_frame path), even & odd
        // - incoming new.target register, even & odd
        // - large register counts (>= 16, looped prologue_fill_frame path), even & odd
        let sources: [*const i8; 7] = [c"(function(a) { return check_frame(a); })".as_ptr(), c"(function(a) { let x = a + 1; return check_frame(x); })".as_ptr(), c"(function(a) { let x = a + 1, y = x + 2; return check_frame(x + y); })".as_ptr(), c"(function(a) { let x = new.target ? 1 : a; return check_frame(x); })".as_ptr(), c"(function(a) { let x = new.target ? 1 : a, y = x + 1;  return check_frame(y); })".as_ptr(), c"(function(a) {  let r0 = a, r1 = a + 1, r2 = a + 2, r3 = a + 3,      r4 = a + 4, r5 = a + 5, r6 = a + 6, r7 = a + 7,      r8 = a + 8, r9 = a + 9, r10 = a + 10, r11 = a + 11,      r12 = a + 12, r13 = a + 13, r14 = a + 14, r15 = a + 15;  return check_frame(r0 + r15);})".as_ptr(), c"(function(a) {  let r0 = a, r1 = a + 1, r2 = a + 2, r3 = a + 3,      r4 = a + 4, r5 = a + 5, r6 = a + 6, r7 = a + 7,      r8 = a + 8, r9 = a + 9, r10 = a + 10, r11 = a + 11,      r12 = a + 12, r13 = a + 13, r14 = a + 14, r15 = a + 15,      r16 = a + 16;  return check_frame(r0 + r16);})".as_ptr()];
        for src in rt::values_in(&raw const sources) {
            let func = cast::<Handle<JSReceiver>, Handle<JSFunction>, JSFunction, JSReceiver>(
                Utils::open_handle_function(Local::<Function>::deref(&Local::<Function>::cast(compile_run(src)))),
            );
            *EXPECTED_REGISTER_COUNT.p() = BytecodeArray::register_count(
                SharedFunctionInfo::get_bytecode_array_isolate(
                    JSFunction::shared(func.arrow().arrow()).arrow(),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                )
                .arrow(),
            );
            let mut args: [DirectHandle<Object>; 1] =
                [DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                    Smi::from_int(41),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ))];
            // 1. Call in Ignition (func starts with InterpreterEntryTrampoline).
            *EXPECTED_FRAME_TYPE.p() = StackFrame::INTERPRETED;
            Execution::call(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                DirectHandle::<Object>::from_handle_js_function(func),
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                )),
                vector_of_with_size::<*mut DirectHandle<Object>, Vector<DirectHandle<Object>>>(
                    &raw mut args as *mut DirectHandle<Object>,
                    1,
                )
                .to_object_direct_handle_vector(),
            )
            .to_handle_checked();
            // 2. Compile to Sparkplug and call again (func now has BASELINE code).
            let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(
                JSFunction::shared(func.arrow().arrow()).arrow(),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            JSFunction::ensure_feedback_vector(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                DirectHandle::<JSFunction>::from_handle(func),
                &raw mut is_compiled_scope,
            );
            check!(
                Compiler::compile_baseline(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    DirectHandle::<JSFunction>::from_handle(func),
                    ClearExceptionFlag::CLEAR_EXCEPTION,
                    &raw mut is_compiled_scope
                ),
                c"Compiler::CompileBaseline( i_isolate(), func, Compiler::CLEAR_EXCEPTION, &is_compiled_scope)"
            );
            *EXPECTED_FRAME_TYPE.p() = StackFrame::BASELINE;
            Execution::call(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                DirectHandle::<Object>::from_handle_js_function(func),
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        as *mut FactoryBase<Factory>,
                )),
                vector_of_with_size::<*mut DirectHandle<Object>, Vector<DirectHandle<Object>>>(
                    &raw mut args as *mut DirectHandle<Object>,
                    1,
                )
                .to_object_direct_handle_vector(),
            )
            .to_handle_checked();
        }
        check_eq!(
            *CALLBACK_COUNT.p(),
            (rt::len(&raw const sources) * 2) as i32,
            c"callback_count == static_cast<int>((sizeof(ArraySizeHelper(sources))) * 2)"
        );
    }
}

pub static INTERPRETER_TEST_UNOPTIMIZED_FRAME_SLOT_ALIGNMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interpreter_test_unoptimized_frame_slot_alignment_test_test_info() {
    *INTERPRETER_TEST_UNOPTIMIZED_FRAME_SLOT_ALIGNMENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InterpreterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"UnoptimizedFrameSlotAlignment".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 4922)).0, get_type_id_interpreter_test(), SuiteApiResolver::<InterpreterTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4922), SuiteApiResolver::<InterpreterTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-unittest.cc".as_ptr(), 4922), UniquePtrInterpreterTestUnoptimizedFrameSlotAlignmentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InterpreterTestUnoptimizedFrameSlotAlignmentTest>, UniquePtrInterpreterTestUnoptimizedFrameSlotAlignmentTest>(TestFactoryImpl::<InterpreterTestUnoptimizedFrameSlotAlignmentTest>::new_interpreter_test_unoptimized_frame_slot_alignment_test())).0) as *mut TestFactoryBase)
    };
}

pub static EXPECTED_FRAME_TYPE: rt::Global<StackFrameType> = rt::Global::new(StackFrame::INTERPRETED);

pub static EXPECTED_REGISTER_COUNT: rt::Global<i32> = rt::Global::new(0);

pub static CALLBACK_COUNT: rt::Global<i32> = rt::Global::new(0);

impl InterpreterTestUnoptimizedFrameSlotAlignmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterTest::construct(this as *mut InterpreterTest);
        *(this as *mut *const rt::Table) = rt::table!(INTERPRETER_TEST_UNOPTIMIZED_FRAME_SLOT_ALIGNMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterTest::destroy(this as *mut InterpreterTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterTestUnoptimizedFrameSlotAlignmentTestVtable {
        destroy: InterpreterTestUnoptimizedFrameSlotAlignmentTest::destroy,
        delete: |p0| unsafe {
            InterpreterTestUnoptimizedFrameSlotAlignmentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterTestUnoptimizedFrameSlotAlignmentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
