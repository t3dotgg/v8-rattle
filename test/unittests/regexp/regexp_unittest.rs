// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regexp/regexp-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::imports::{
    add, add_with_end, close_over, construct_4, construct_copy_unicode_set, construct_from_i32, construct_with_start,
    contains, eq_unicode_set, get_root, strcmp, to_upper, u_fold_case_78,
};
use crate::include::{v8_isolate, v8_primitive, v8_regexp};
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_persistent_handle::{Global, Persistent};
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, NewStringType,
    SharedMemoryUsageRecorder, StringEncoding, Utf8Value,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_unwinder::RegisterState;
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_SEQ_CST, __cxx_atomic_base_impl};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrRegExpTestAssertionMergingToNodeTest, UniquePtrRegExpTestCanonicalizeCharacterSetsTest,
    UniquePtrRegExpTestCaseClosureMixedSetsTest, UniquePtrRegExpTestCharacterClassEscapesTest,
    UniquePtrRegExpTestCharacterRangeCaseIndependenceTest, UniquePtrRegExpTestCharacterRangeMergeTest,
    UniquePtrRegExpTestErrorsTest, UniquePtrRegExpTestGraphTest,
    UniquePtrRegExpTestMacroAssemblerNativeBackRefNoCaseTest,
    UniquePtrRegExpTestMacroAssemblerNativeBackReferenceLATIN1Test,
    UniquePtrRegExpTestMacroAssemblerNativeBackReferenceUC16Test, UniquePtrRegExpTestMacroAssemblerNativeBacktrackTest,
    UniquePtrRegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest,
    UniquePtrRegExpTestMacroAssemblerNativeLotsOfRegistersTest, UniquePtrRegExpTestMacroAssemblerNativeRegistersTest,
    UniquePtrRegExpTestMacroAssemblerNativeSimpleTest, UniquePtrRegExpTestMacroAssemblerNativeSimpleUC16Test,
    UniquePtrRegExpTestMacroAssemblerNativeSuccessTest, UniquePtrRegExpTestMacroAssemblerStackOverflowTest,
    UniquePtrRegExpTestMacroAssemblerTest, UniquePtrRegExpTestMacroAssemblernativeAtStartTest,
    UniquePtrRegExpTestNonUnicodeCaseEquivalenceTest, UniquePtrRegExpTestParserRegressionTest,
    UniquePtrRegExpTestParserTest, UniquePtrRegExpTestPeepholeLabelFixupsComplexTest,
    UniquePtrRegExpTestPeepholeLabelFixupsInsideTest, UniquePtrRegExpTestPeepholeNoChangeTest,
    UniquePtrRegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest,
    UniquePtrRegExpTestPeepholeSkipUntilBitInTableTest, UniquePtrRegExpTestPeepholeSkipUntilCharAndTest,
    UniquePtrRegExpTestPeepholeSkipUntilCharOrCharTest, UniquePtrRegExpTestPeepholeSkipUntilCharTest,
    UniquePtrRegExpTestPeepholeSkipUntilGtOrNotBitInTableTest, UniquePtrRegExpTestQuickCheckDeterminesPerfectlyTest,
    UniquePtrRegExpTestSupplementaryCaseEquivalentsTest, UniquePtrRegExpTestUnicodeRangeSplitterTest,
    UniquePtrRegExpTestWithContextInterruptAndInvokeMajorGCTest,
    UniquePtrRegExpTestWithContextInterruptAndIterateStackTest,
    UniquePtrRegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest,
    UniquePtrRegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest,
    UniquePtrRegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest,
    UniquePtrRegExpTestWithContextRegExpInterruptReentrantExecutionTest,
    UniquePtrRegExpTestWithContextUncachedExternalStringTest,
    UniquePtrRegExpTestWithContextUnicodePropertyEscapeCodeSizeTest, UniquePtrRegExpTestWithContextUseCountRegExpTest,
    UniquePtrTestWithNativeContextConvertFlagsToStringAllFlagsTest,
    UniquePtrTestWithNativeContextConvertFlagsToStringNoFlagsTest,
    UniquePtrTestWithNativeContextConvertFlagsToStringTest, allocator, make_unique,
};
use crate::lib::ostream::print_str;
use crate::lib::set::SetNodeAllocator_2;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uset::USET_SIMPLE_CASE_INSENSITIVE;
use crate::lib::vector::{VectorI32Vector, vector};
use crate::src::api::api::Utils;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, check_eq_4, check_lt, check_not_null, check_null, unreachable, v8_fatal};
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{Vector, one_byte_vector};
use crate::src::codegen::label::Label;
use crate::src::common::globals::{AllocationAlignment, AllocationType, NewJSObjectType};
use crate::src::copies::base::logging::cmp_eq_impl_lhs_map;
use crate::src::execution::frames::StackFrameIteratorForProfilerForTesting;
use crate::src::execution::isolate::{Isolate, PauseApiInterruptScopeForTesting};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::{cast, checked_cast_tagged, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedByteArray};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp, JSRegExpFlag, RegExpData};
use crate::src::objects::objects::{CastTraitsIrRegExpData, Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_null_object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::regexp::regexp::{CompilationTarget, CompileData, RegExp, RegExpCallOrigin};
use crate::src::regexp::regexp_ast::{CharacterRange, CharacterSet, StandardCharacterSet, standard_character_set};
use crate::src::regexp::regexp_bytecode_generator::BytecodeGenerator;
use crate::src::regexp::regexp_bytecodes::{Bytecode, Bytecodes};
use crate::src::regexp::regexp_compiler::{Compiler, QuickCheckDetails, UnicodeRangeSplitter};
use crate::src::regexp::regexp_error::{Error, error_string};
use crate::src::regexp::regexp_flags::flag;
use crate::src::regexp::regexp_interpreter::{IrregexpInterpreter, IrregexpInterpreterResult};
use crate::src::regexp::regexp_macro_assembler::{
    NativeRegExpMacroAssembler, NativeRegExpMacroAssemblerResult, RegExpMacroAssembler, StackCheckFlag,
};
use crate::src::regexp::regexp_nodes::{EndNodeAction, Node, TextNode};
use crate::src::regexp::regexp_parser::Parser;
use crate::src::regexp::special_case::{CaseFolding, CaseFoldingMode};
use crate::src::regexp::x64::regexp_macro_assembler_x64::RegExpMacroAssemblerX64;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::char_predicates::{is_regexp_word, is_white_space_or_line_terminator};
use crate::src::strings::unicode::is_line_terminator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_list::ZoneList;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_i32, cmp_helper_le_i32_i32, cmp_helper_ne_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_context, get_type_id_test_with_isolate_with_internal_isolate_mixin,
    get_type_id_test_with_native_context,
};
use crate::test_::unittests::heap::heap_utils::invoke_atomic_major_gc;
use crate::test_::unittests::test_utils::{
    InternalTestWithIsolate, TestWithContext, TestWithIsolate, TestWithNativeContext,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_ne_2, expect_eq, expect_false_2,
    expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn get_bytecode(bytecode_array: DirectHandle<TrustedByteArray>, i: i32) -> Bytecode {
    Bytecodes::from_byte(bytecode_array.get(i))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextConvertFlagsToStringTest {
    pub base: TestWithNativeContext,
}

rt::derives!(TestWithNativeContextConvertFlagsToStringTest, base: TestWithNativeContext);

impl TestWithNativeContextConvertFlagsToStringTest {
    pub unsafe fn test_body(&self) {
        self.run_js(c"let regexp = new RegExp(/ab+c/ig);".p());
        let regexp = <DirectHandle<JSRegExp>>::from_handle(self.run_js_js_regexp(c"regexp".p()));
        let flags = <DirectHandle<String>>::from_handle(self.run_js_string(c"regexp.flags".p()));
        let converted_flags = JSRegExp::string_from_flags(self.isolate(), regexp.flags());
        expect_true_2!(
            String::equals_isolate(self.isolate(), flags, converted_flags),
            c"../../test/unittests/regexp/regexp-unittest.cc",
            c"String::Equals(isolate(), flags, converted_flags)",
            73
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestWithNativeContext".p(), rt::zeroed!(allocator<i8>))).0), c"ConvertFlagsToString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 67)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 67), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 67), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestWithNativeContextConvertFlagsToStringTest>(TestFactoryImpl::<TestWithNativeContextConvertFlagsToStringTest>::new_test_with_native_context_convert_flags_to_string_test())).0).release().cast())
    };
}

impl TestWithNativeContextConvertFlagsToStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextConvertFlagsToStringTestVtable {
    pub destroy: unsafe fn(*mut TestWithNativeContextConvertFlagsToStringTest),
    pub delete: unsafe fn(*mut TestWithNativeContextConvertFlagsToStringTest),
    pub set_up: unsafe fn(*mut TestWithNativeContextConvertFlagsToStringTest),
    pub tear_down: unsafe fn(*mut TestWithNativeContextConvertFlagsToStringTest),
    pub test_body: unsafe fn(*mut TestWithNativeContextConvertFlagsToStringTest),
    pub setup: unsafe fn(*mut TestWithNativeContextConvertFlagsToStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContextConvertFlagsToStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestWithNativeContextConvertFlagsToStringTestVtable {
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
pub struct TestWithNativeContextConvertFlagsToStringNoFlagsTest {
    pub base: TestWithNativeContext,
}

rt::derives!(TestWithNativeContextConvertFlagsToStringNoFlagsTest, base: TestWithNativeContext);

impl TestWithNativeContextConvertFlagsToStringNoFlagsTest {
    pub unsafe fn test_body(&self) {
        self.run_js(c"let regexp = new RegExp(/ab+c/);".p());
        let regexp = <DirectHandle<JSRegExp>>::from_handle(self.run_js_js_regexp(c"regexp".p()));
        let flags = <DirectHandle<String>>::from_handle(self.run_js_string(c"regexp.flags".p()));
        let converted_flags = JSRegExp::string_from_flags(self.isolate(), regexp.flags());
        expect_true_2!(
            String::equals_isolate(self.isolate(), flags, converted_flags),
            c"../../test/unittests/regexp/regexp-unittest.cc",
            c"String::Equals(isolate(), flags, converted_flags)",
            82
        );
    }
}

pub static TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_NO_FLAGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_test_with_native_context_convert_flags_to_string_no_flags_test_test_info() {
    *TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_NO_FLAGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestWithNativeContext".p(), rt::zeroed!(allocator<i8>))).0), c"ConvertFlagsToStringNoFlags".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 76)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 76), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 76), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestWithNativeContextConvertFlagsToStringNoFlagsTest>(TestFactoryImpl::<TestWithNativeContextConvertFlagsToStringNoFlagsTest>::new_test_with_native_context_convert_flags_to_string_no_flags_test())).0).release().cast())
    };
}

impl TestWithNativeContextConvertFlagsToStringNoFlagsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_NO_FLAGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextConvertFlagsToStringNoFlagsTestVtable {
    pub destroy: unsafe fn(*mut TestWithNativeContextConvertFlagsToStringNoFlagsTest),
    pub delete: unsafe fn(*mut TestWithNativeContextConvertFlagsToStringNoFlagsTest),
    pub set_up: unsafe fn(*mut TestWithNativeContextConvertFlagsToStringNoFlagsTest),
    pub tear_down: unsafe fn(*mut TestWithNativeContextConvertFlagsToStringNoFlagsTest),
    pub test_body: unsafe fn(*mut TestWithNativeContextConvertFlagsToStringNoFlagsTest),
    pub setup:
        unsafe fn(*mut TestWithNativeContextConvertFlagsToStringNoFlagsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_NO_FLAGS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContextConvertFlagsToStringNoFlagsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestWithNativeContextConvertFlagsToStringNoFlagsTestVtable {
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
pub struct TestWithNativeContextConvertFlagsToStringAllFlagsTest {
    pub base: TestWithNativeContext,
}

rt::derives!(TestWithNativeContextConvertFlagsToStringAllFlagsTest, base: TestWithNativeContext);

impl TestWithNativeContextConvertFlagsToStringAllFlagsTest {
    pub unsafe fn test_body(&self) {
        self.run_js(c"let regexp = new RegExp(/ab+c/dgimsuy);".p());
        let regexp = <DirectHandle<JSRegExp>>::from_handle(self.run_js_js_regexp(c"regexp".p()));
        let flags = <DirectHandle<String>>::from_handle(self.run_js_string(c"regexp.flags".p()));
        let converted_flags = JSRegExp::string_from_flags(self.isolate(), regexp.flags());
        expect_true_2!(
            String::equals_isolate(self.isolate(), flags, converted_flags),
            c"../../test/unittests/regexp/regexp-unittest.cc",
            c"String::Equals(isolate(), flags, converted_flags)",
            91
        );
    }
}

pub static TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_ALL_FLAGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_test_with_native_context_convert_flags_to_string_all_flags_test_test_info() {
    *TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_ALL_FLAGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestWithNativeContext".p(), rt::zeroed!(allocator<i8>))).0), c"ConvertFlagsToStringAllFlags".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 85)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 85), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 85), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestWithNativeContextConvertFlagsToStringAllFlagsTest>(TestFactoryImpl::<TestWithNativeContextConvertFlagsToStringAllFlagsTest>::new_test_with_native_context_convert_flags_to_string_all_flags_test())).0).release().cast())
    };
}

impl TestWithNativeContextConvertFlagsToStringAllFlagsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_ALL_FLAGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextConvertFlagsToStringAllFlagsTestVtable {
    pub destroy: unsafe fn(*mut TestWithNativeContextConvertFlagsToStringAllFlagsTest),
    pub delete: unsafe fn(*mut TestWithNativeContextConvertFlagsToStringAllFlagsTest),
    pub set_up: unsafe fn(*mut TestWithNativeContextConvertFlagsToStringAllFlagsTest),
    pub tear_down: unsafe fn(*mut TestWithNativeContextConvertFlagsToStringAllFlagsTest),
    pub test_body: unsafe fn(*mut TestWithNativeContextConvertFlagsToStringAllFlagsTest),
    pub setup:
        unsafe fn(*mut TestWithNativeContextConvertFlagsToStringAllFlagsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_ALL_FLAGS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContextConvertFlagsToStringAllFlagsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestWithNativeContextConvertFlagsToStringAllFlagsTestVtable {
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

pub unsafe fn create_regexp_data(isolate: Ptr<Isolate>, source: DirectHandle<String>) -> DirectHandle<RegExpData> {
    // All IrRegExpData field except original_source are unused for these tests.
    let flags = Flags::<JSRegExpFlag, u32, u32> { mask: 0, _of: PhantomData };
    let capture_count: i32 = 0;
    let backtrack_limit = JSRegExp::NO_BACKTRACK_LIMIT;
    let bit_field: u32 = 0;
    isolate.factory().new_ir_regexp_data(
        source,
        DirectHandle::from_handle_internalized_string(isolate.factory().empty_string()),
        flags,
        capture_count,
        backtrack_limit,
        bit_field,
        DirectHandle::new(),
    )
}

pub unsafe fn check_parse(input: Ptr<i8>) -> bool {
    let isolate = v8_isolate::Isolate::get_current().cast::<Isolate>();
    let _scope = rt::scoped(HandleScope::new(v8_isolate::Isolate::get_current()));
    rt::object!(zone = Zone::construct(isolate.allocator(), c"CheckParse".p()));
    let str_ = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(input, AllocationType::Young),
    );
    let mut result = CompileData::new();
    let flags = Flags::<i32, i32, i32>::new();
    Parser::parse_regexp_from_heap_string(isolate, zone, str_, flags, result.p())
}

pub unsafe fn check_parse_eq(input: Ptr<i8>, expected: Ptr<i8>, unicode: bool) {
    let isolate = v8_isolate::Isolate::get_current().cast::<Isolate>();
    let _scope = rt::scoped(HandleScope::new(v8_isolate::Isolate::get_current()));
    rt::object!(zone = Zone::construct(isolate.allocator(), c"CheckParseEq".p()));
    let str_ = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(input, AllocationType::Young),
    );
    let mut result = CompileData::new();
    let flags = Flags::<i32, i32, i32>::new();
    if unicode {
        flags.bitor_assign(flag::UNICODE);
    }
    check!(
        Parser::parse_regexp_from_heap_string(isolate, zone, str_, flags, result.p()),
        c"regexp::Parser::ParseRegExpFromHeapString(isolate, &zone, str, flags, &result)"
    );
    check_not_null!(result.tree, c"(result.tree) != nullptr");
    let _cmp = matches!(result.error, Error::None);
    rt::check!(_cmp, v8_fatal, c"regexp::Error::kNone == result.error");
}

pub unsafe fn check_simple(input: Ptr<i8>) -> bool {
    let isolate = v8_isolate::Isolate::get_current().cast::<Isolate>();
    let _scope = rt::scoped(HandleScope::new(v8_isolate::Isolate::get_current()));
    rt::object!(zone = Zone::construct(isolate.allocator(), c"CheckSimple".p()));
    let str_ = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(input, AllocationType::Young),
    );
    let mut result = CompileData::new();
    check!(
        Parser::parse_regexp_from_heap_string(isolate, zone, str_, Flags::<i32, i32, i32>::new(), result.p()),
        c"regexp::Parser::ParseRegExpFromHeapString(isolate, &zone, str, {}, &result)"
    );
    check_not_null!(result.tree, c"(result.tree) != nullptr");
    let _cmp = matches!(result.error, Error::None);
    rt::check!(_cmp, v8_fatal, c"regexp::Error::kNone == result.error");
    result.simple
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinMaxPair {
    pub min_match: i32,
    pub max_match: i32,
}

pub unsafe fn check_min_max_match(input: Ptr<i8>) -> MinMaxPair {
    let isolate = v8_isolate::Isolate::get_current().cast::<Isolate>();
    let _scope = rt::scoped(HandleScope::new(v8_isolate::Isolate::get_current()));
    rt::object!(zone = Zone::construct(isolate.allocator(), c"CheckMinMaxMatch".p()));
    let str_ = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(input, AllocationType::Young),
    );
    let mut result = CompileData::new();
    check!(
        Parser::parse_regexp_from_heap_string(isolate, zone, str_, Flags::<i32, i32, i32>::new(), result.p()),
        c"regexp::Parser::ParseRegExpFromHeapString(isolate, &zone, str, {}, &result)"
    );
    check_not_null!(result.tree, c"(result.tree) != nullptr");
    let _cmp = matches!(result.error, Error::None);
    rt::check!(_cmp, v8_fatal, c"regexp::Error::kNone == result.error");
    let min_match = result.tree.min_match();
    let max_match = result.tree.max_match();
    let pair = MinMaxPair { min_match, max_match };
    pair
}

macro_rules! check_min_max {
    ($_cmp:ident, $input:expr, $min:expr, $max:expr, $text:literal, $text_2:literal) => {
        let min_max = crate::test_::unittests::regexp::regexp_unittest::check_min_max_match($input);
        let $_cmp = $min == min_max.min_match;
        rt::check!($_cmp, crate::src::base::logging::v8_fatal, $text);
        let $_cmp = $max == min_max.max_match;
        rt::check!($_cmp, crate::src::base::logging::v8_fatal, $text_2);
    };
    ($_cmp:ident, $input:expr, $min:expr, $text:literal) => {
        let min_max = crate::test_::unittests::regexp::regexp_unittest::check_min_max_match($input);
        let $_cmp = $min == min_max.min_match;
        rt::check!($_cmp, crate::src::base::logging::v8_fatal, $text);
        let $_cmp = crate::src::regexp::regexp_ast::Tree::INFINITY == min_max.max_match;
        rt::check!($_cmp, crate::src::base::logging::v8_fatal, c"regexp::Tree::kInfinity == min_max.max_match");
    };
}
pub(crate) use check_min_max;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestParserTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestParserTest, base: InternalTestWithIsolate);

impl RegExpTestParserTest {
    pub unsafe fn test_body(&self) {
        rt::check!(!check_parse(c"?".p()), v8_fatal, c"!CheckParse(\"?\")");
        check_parse_eq(c"abc".p(), c"'abc'".p(), false);
        check_parse_eq(Ptr::new(rt::EMPTY.as_ptr()), c"%".p(), false);
        check_parse_eq(c"abc|def".p(), c"(| 'abc' 'def')".p(), false);
        check_parse_eq(c"abc|def|ghi".p(), c"(| 'abc' 'def' 'ghi')".p(), false);
        check_parse_eq(c"^xxx$".p(), c"(: @^i 'xxx' @$i)".p(), false);
        check_parse_eq(c"ab\\b\\d\\bcd".p(), c"(: 'ab' @b [0-9] @b 'cd')".p(), false);
        check_parse_eq(c"\\w|\\d".p(), c"(| [0-9 A-Z _ a-z] [0-9])".p(), false);
        check_parse_eq(c"a*".p(), c"(# 0 - g 'a')".p(), false);
        check_parse_eq(c"a*?".p(), c"(# 0 - n 'a')".p(), false);
        check_parse_eq(c"abc+".p(), c"(: 'ab' (# 1 - g 'c'))".p(), false);
        check_parse_eq(c"abc+?".p(), c"(: 'ab' (# 1 - n 'c'))".p(), false);
        check_parse_eq(c"xyz?".p(), c"(: 'xy' (# 0 1 g 'z'))".p(), false);
        check_parse_eq(c"xyz??".p(), c"(: 'xy' (# 0 1 n 'z'))".p(), false);
        check_parse_eq(c"xyz{0,1}".p(), c"(: 'xy' (# 0 1 g 'z'))".p(), false);
        check_parse_eq(c"xyz{0,1}?".p(), c"(: 'xy' (# 0 1 n 'z'))".p(), false);
        check_parse_eq(c"xyz{93}".p(), c"(: 'xy' (# 93 93 g 'z'))".p(), false);
        check_parse_eq(c"xyz{93}?".p(), c"(: 'xy' (# 93 93 n 'z'))".p(), false);
        check_parse_eq(c"xyz{1,32}".p(), c"(: 'xy' (# 1 32 g 'z'))".p(), false);
        check_parse_eq(c"xyz{1,32}?".p(), c"(: 'xy' (# 1 32 n 'z'))".p(), false);
        check_parse_eq(c"xyz{1,}".p(), c"(: 'xy' (# 1 - g 'z'))".p(), false);
        check_parse_eq(c"xyz{1,}?".p(), c"(: 'xy' (# 1 - n 'z'))".p(), false);
        check_parse_eq(c"a\\fb\\nc\\rd\\te\\vf".p(), c"'a\\x0cb\\x0ac\\x0dd\\x09e\\x0bf'".p(), false);
        check_parse_eq(c"a\\nb\\bc".p(), c"(: 'a\\x0ab' @b 'c')".p(), false);
        check_parse_eq(c"(?:foo)".p(), c"(?: 'foo')".p(), false);
        check_parse_eq(c"(?: foo )".p(), c"(?: ' foo ')".p(), false);
        check_parse_eq(c"(foo|bar|baz)".p(), c"(^ (| 'foo' 'bar' 'baz'))".p(), false);
        check_parse_eq(c"foo|(bar|baz)|quux".p(), c"(| 'foo' (^ (| 'bar' 'baz')) 'quux')".p(), false);
        check_parse_eq(c"foo(?=bar)baz".p(), c"(: 'foo' (-> + 'bar') 'baz')".p(), false);
        check_parse_eq(c"foo(?!bar)baz".p(), c"(: 'foo' (-> - 'bar') 'baz')".p(), false);
        check_parse_eq(c"foo(?<=bar)baz".p(), c"(: 'foo' (<- + 'bar') 'baz')".p(), false);
        check_parse_eq(c"foo(?<!bar)baz".p(), c"(: 'foo' (<- - 'bar') 'baz')".p(), false);
        check_parse_eq(c"()".p(), c"(^ %)".p(), false);
        check_parse_eq(c"(?=)".p(), c"(-> + %)".p(), false);
        check_parse_eq(c"[]".p(), c"^[\\x00-\\u{10ffff}]".p(), false); // Doesn't compile on windows
        check_parse_eq(c"[^]".p(), c"[\\x00-\\u{10ffff}]".p(), false); // \uffff isn't in codepage 1252
        check_parse_eq(c"[x]".p(), c"[x]".p(), false);
        check_parse_eq(c"[xyz]".p(), c"[x y z]".p(), false);
        check_parse_eq(c"[a-zA-Z0-9]".p(), c"[a-z A-Z 0-9]".p(), false);
        check_parse_eq(c"[-123]".p(), c"[- 1 2 3]".p(), false);
        check_parse_eq(c"[^123]".p(), c"^[1 2 3]".p(), false);
        check_parse_eq(c"]".p(), c"']'".p(), false);
        check_parse_eq(c"}".p(), c"'}'".p(), false);
        check_parse_eq(c"[a-b-c]".p(), c"[a-b - c]".p(), false);
        check_parse_eq(c"[\\d]".p(), c"[0-9]".p(), false);
        check_parse_eq(c"[x\\dz]".p(), c"[x 0-9 z]".p(), false);
        check_parse_eq(c"[\\d-z]".p(), c"[0-9 - z]".p(), false);
        check_parse_eq(c"[\\d-\\d]".p(), c"[0-9 0-9 -]".p(), false);
        check_parse_eq(c"[z-\\d]".p(), c"[0-9 z -]".p(), false);
        // Control character outside character class.
        check_parse_eq(c"\\cj\\cJ\\ci\\cI\\ck\\cK".p(), c"'\\x0a\\x0a\\x09\\x09\\x0b\\x0b'".p(), false);
        check_parse_eq(c"\\c!".p(), c"'\\c!'".p(), false);
        check_parse_eq(c"\\c_".p(), c"'\\c_'".p(), false);
        check_parse_eq(c"\\c~".p(), c"'\\c~'".p(), false);
        check_parse_eq(c"\\c1".p(), c"'\\c1'".p(), false);
        // Control character inside character class.
        check_parse_eq(c"[\\c!]".p(), c"[\\ c !]".p(), false);
        check_parse_eq(c"[\\c_]".p(), c"[\\x1f]".p(), false);
        check_parse_eq(c"[\\c~]".p(), c"[\\ c ~]".p(), false);
        check_parse_eq(c"[\\ca]".p(), c"[\\x01]".p(), false);
        check_parse_eq(c"[\\cz]".p(), c"[\\x1a]".p(), false);
        check_parse_eq(c"[\\cA]".p(), c"[\\x01]".p(), false);
        check_parse_eq(c"[\\cZ]".p(), c"[\\x1a]".p(), false);
        check_parse_eq(c"[\\c1]".p(), c"[\\x11]".p(), false);
        check_parse_eq(c"[a\\]c]".p(), c"[a ] c]".p(), false);
        check_parse_eq(c"\\[\\]\\{\\}\\(\\)\\%\\^\\#\\ ".p(), c"'[]{}()%^# '".p(), false);
        check_parse_eq(c"[\\[\\]\\{\\}\\(\\)\\%\\^\\#\\ ]".p(), c"[[ ] { } ( ) % ^ #  ]".p(), false);
        check_parse_eq(c"\\0".p(), c"'\\x00'".p(), false);
        check_parse_eq(c"\\8".p(), c"'8'".p(), false);
        check_parse_eq(c"\\9".p(), c"'9'".p(), false);
        check_parse_eq(c"\\11".p(), c"'\\x09'".p(), false);
        check_parse_eq(c"\\11a".p(), c"'\\x09a'".p(), false);
        check_parse_eq(c"\\011".p(), c"'\\x09'".p(), false);
        check_parse_eq(c"\\00011".p(), c"'\\x0011'".p(), false);
        check_parse_eq(c"\\118".p(), c"'\\x098'".p(), false);
        check_parse_eq(c"\\111".p(), c"'I'".p(), false);
        check_parse_eq(c"\\1111".p(), c"'I1'".p(), false);
        check_parse_eq(c"(x)(x)(x)\\1".p(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 1))".p(), false);
        check_parse_eq(c"(x)(x)(x)\\2".p(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 2))".p(), false);
        check_parse_eq(c"(x)(x)(x)\\3".p(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 3))".p(), false);
        check_parse_eq(c"(x)(x)(x)\\4".p(), c"(: (^ 'x') (^ 'x') (^ 'x') '\\x04')".p(), false);
        check_parse_eq(c"(x)(x)(x)\\1*".p(), c"(: (^ 'x') (^ 'x') (^ 'x') (# 0 - g (<- 1)))".p(), false);
        check_parse_eq(c"(x)(x)(x)\\2*".p(), c"(: (^ 'x') (^ 'x') (^ 'x') (# 0 - g (<- 2)))".p(), false);
        check_parse_eq(c"(x)(x)(x)\\3*".p(), c"(: (^ 'x') (^ 'x') (^ 'x') (# 0 - g (<- 3)))".p(), false);
        check_parse_eq(c"(x)(x)(x)\\4*".p(), c"(: (^ 'x') (^ 'x') (^ 'x') (# 0 - g '\\x04'))".p(), false);
        check_parse_eq(
            c"(x)(x)(x)(x)(x)(x)(x)(x)(x)(x)\\10".p(),
            c"(: (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (<- 10))".p(),
            false,
        );
        check_parse_eq(
            c"(x)(x)(x)(x)(x)(x)(x)(x)(x)(x)\\11".p(),
            c"(: (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') '\\x09')".p(),
            false,
        );
        check_parse_eq(c"(a)\\1".p(), c"(: (^ 'a') (<- 1))".p(), false);
        check_parse_eq(c"(a\\1)".p(), c"(^ 'a')".p(), false);
        check_parse_eq(c"(\\1a)".p(), c"(^ 'a')".p(), false);
        check_parse_eq(c"(\\2)(\\1)".p(), c"(: (^ (<- 2)) (^ (<- 1)))".p(), false);
        check_parse_eq(c"(?=a)?a".p(), c"'a'".p(), false);
        check_parse_eq(c"(?=a){0,10}a".p(), c"'a'".p(), false);
        check_parse_eq(c"(?=a){1,10}a".p(), c"(: (-> + 'a') 'a')".p(), false);
        check_parse_eq(c"(?=a){9,10}a".p(), c"(: (-> + 'a') 'a')".p(), false);
        check_parse_eq(c"(?!a)?a".p(), c"'a'".p(), false);
        check_parse_eq(c"\\1(a)".p(), c"(: (<- 1) (^ 'a'))".p(), false);
        check_parse_eq(c"(?!(a))\\1".p(), c"(: (-> - (^ 'a')) (<- 1))".p(), false);
        check_parse_eq(c"(?!\\1(a\\1)\\1)\\1".p(), c"(: (-> - (: (<- 1) (^ 'a') (<- 1))) (<- 1))".p(), false);
        check_parse_eq(
            c"\\1\\2(a(?:\\1(b\\1\\2))\\2)\\1".p(),
            c"(: (<- 1) (<- 2) (^ (: 'a' (?: (^ 'b')) (<- 2))) (<- 1))".p(),
            false,
        );
        check_parse_eq(
            c"\\1\\2(a(?<=\\1(b\\1\\2))\\2)\\1".p(),
            c"(: (<- 1) (<- 2) (^ (: 'a' (<- + (^ 'b')) (<- 2))) (<- 1))".p(),
            false,
        );
        check_parse_eq(c"[\\0]".p(), c"[\\x00]".p(), false);
        check_parse_eq(c"[\\11]".p(), c"[\\x09]".p(), false);
        check_parse_eq(c"[\\11a]".p(), c"[\\x09 a]".p(), false);
        check_parse_eq(c"[\\011]".p(), c"[\\x09]".p(), false);
        check_parse_eq(c"[\\00011]".p(), c"[\\x00 1 1]".p(), false);
        check_parse_eq(c"[\\118]".p(), c"[\\x09 8]".p(), false);
        check_parse_eq(c"[\\111]".p(), c"[I]".p(), false);
        check_parse_eq(c"[\\1111]".p(), c"[I 1]".p(), false);
        check_parse_eq(c"\\x34".p(), c"'4'".p(), false);
        check_parse_eq(c"\\x60".p(), c"'`'".p(), false);
        check_parse_eq(c"\\x3z".p(), c"'x3z'".p(), false);
        check_parse_eq(c"\\c".p(), c"'\\c'".p(), false);
        check_parse_eq(c"\\u0034".p(), c"'4'".p(), false);
        check_parse_eq(c"\\u003z".p(), c"'u003z'".p(), false);
        check_parse_eq(c"foo[z]*".p(), c"(: 'foo' (# 0 - g [z]))".p(), false);
        check_parse_eq(c"^^^$$$\\b\\b\\b\\b".p(), c"(: @^i @^i @^i @$i @$i @$i @b @b @b @b)".p(), false);
        check_parse_eq(
            c"\\b\\b\\b\\b\\B\\B\\B\\B\\b\\b\\b\\b".p(),
            c"(: @b @b @b @b @B @B @B @B @b @b @b @b)".p(),
            false,
        );
        check_parse_eq(c"\\b\\B\\b".p(), c"(: @b @B @b)".p(), false);
        // Lookarounds are not simple Assertions and must not be merged.
        check_parse_eq(c"(?=a)(?=a)".p(), c"(: (-> + 'a') (-> + 'a'))".p(), false);
        // Unicode regexps
        check_parse_eq(c"\\u{12345}".p(), c"'\\ud808\\udf45'".p(), true);
        check_parse_eq(c"\\u{12345}\\u{23456}".p(), c"(! '\\ud808\\udf45' '\\ud84d\\udc56')".p(), true);
        check_parse_eq(c"\\u{12345}|\\u{23456}".p(), c"(| '\\ud808\\udf45' '\\ud84d\\udc56')".p(), true);
        check_parse_eq(c"\\u{12345}{3}".p(), c"(# 3 3 g '\\ud808\\udf45')".p(), true);
        check_parse_eq(c"\\u{12345}*".p(), c"(# 0 - g '\\ud808\\udf45')".p(), true);
        check_parse_eq(c"\\ud808\\udf45*".p(), c"(# 0 - g '\\ud808\\udf45')".p(), true);
        check_parse_eq(c"[\\ud808\\udf45-\\ud809\\udccc]".p(), c"[\\u{012345}-\\u{0124cc}]".p(), true);
        let _cmp = false == check_simple(Ptr::new(rt::EMPTY.as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"\")");
        let _cmp = true == check_simple(c"a".p());
        rt::check!(_cmp, v8_fatal, c"true == CheckSimple(\"a\")");
        let _cmp = false == check_simple(c"a|b".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a|b\")");
        let _cmp = false == check_simple(c"a\\n".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\n\")");
        let _cmp = false == check_simple(c"^a".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"^a\")");
        let _cmp = false == check_simple(c"a$".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a$\")");
        let _cmp = false == check_simple(c"a\\b!".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\b!\")");
        let _cmp = false == check_simple(c"a\\Bb".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\Bb\")");
        let _cmp = false == check_simple(c"a*".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a*\")");
        let _cmp = false == check_simple(c"a*?".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a*?\")");
        let _cmp = false == check_simple(c"a?".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a?\")");
        let _cmp = false == check_simple(c"a??".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a??\")");
        let _cmp = false == check_simple(c"a{0,1}?".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a{0,1}?\")");
        let _cmp = false == check_simple(c"a{1,1}?".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a{1,1}?\")");
        let _cmp = false == check_simple(c"a{1,2}?".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a{1,2}?\")");
        let _cmp = false == check_simple(c"a+?".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a+?\")");
        let _cmp = false == check_simple(c"(a)".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"(a)\")");
        let _cmp = false == check_simple(c"(a)\\1".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"(a)\\\\1\")");
        let _cmp = false == check_simple(c"(\\1a)".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"(\\\\1a)\")");
        let _cmp = false == check_simple(c"\\1(a)".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"\\\\1(a)\")");
        let _cmp = false == check_simple(c"a\\s".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\s\")");
        let _cmp = false == check_simple(c"a\\S".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\S\")");
        let _cmp = false == check_simple(c"a\\d".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\d\")");
        let _cmp = false == check_simple(c"a\\D".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\D\")");
        let _cmp = false == check_simple(c"a\\w".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\w\")");
        let _cmp = false == check_simple(c"a\\W".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\W\")");
        let _cmp = false == check_simple(c"a.".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a.\")");
        let _cmp = false == check_simple(c"a\\q".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\q\")");
        let _cmp = false == check_simple(c"a[a]".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a[a]\")");
        let _cmp = false == check_simple(c"a[^a]".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a[^a]\")");
        let _cmp = false == check_simple(c"a[a-z]".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a[a-z]\")");
        let _cmp = false == check_simple(c"a[\\q]".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a[\\\\q]\")");
        let _cmp = false == check_simple(c"a(?:b)".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a(?:b)\")");
        let _cmp = false == check_simple(c"a(?=b)".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a(?=b)\")");
        let _cmp = false == check_simple(c"a(?!b)".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a(?!b)\")");
        let _cmp = false == check_simple(c"\\x60".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"\\\\x60\")");
        let _cmp = false == check_simple(c"\\u0060".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"\\\\u0060\")");
        let _cmp = false == check_simple(c"\\cA".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"\\\\cA\")");
        let _cmp = false == check_simple(c"\\q".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"\\\\q\")");
        let _cmp = false == check_simple(c"\\1112".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"\\\\1112\")");
        let _cmp = false == check_simple(c"\\0".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"\\\\0\")");
        let _cmp = false == check_simple(c"(a)\\1".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"(a)\\\\1\")");
        let _cmp = false == check_simple(c"(?=a)?a".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"(?=a)?a\")");
        let _cmp = false == check_simple(c"(?!a)?a\\1".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"(?!a)?a\\\\1\")");
        let _cmp = false == check_simple(c"(?:(?=a))a\\1".p());
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"(?:(?=a))a\\\\1\")");
        check_parse_eq(c"a{}".p(), c"'a{}'".p(), false);
        check_parse_eq(c"a{,}".p(), c"'a{,}'".p(), false);
        check_parse_eq(c"a{".p(), c"'a{'".p(), false);
        check_parse_eq(c"a{z}".p(), c"'a{z}'".p(), false);
        check_parse_eq(c"a{1z}".p(), c"'a{1z}'".p(), false);
        check_parse_eq(c"a{12z}".p(), c"'a{12z}'".p(), false);
        check_parse_eq(c"a{12,".p(), c"'a{12,'".p(), false);
        check_parse_eq(c"a{12,3b".p(), c"'a{12,3b'".p(), false);
        check_parse_eq(c"{}".p(), c"'{}'".p(), false);
        check_parse_eq(c"{,}".p(), c"'{,}'".p(), false);
        check_parse_eq(c"{".p(), c"'{'".p(), false);
        check_parse_eq(c"{z}".p(), c"'{z}'".p(), false);
        check_parse_eq(c"{1z}".p(), c"'{1z}'".p(), false);
        check_parse_eq(c"{12z}".p(), c"'{12z}'".p(), false);
        check_parse_eq(c"{12,".p(), c"'{12,'".p(), false);
        check_parse_eq(c"{12,3b".p(), c"'{12,3b'".p(), false);
        check_min_max!(_cmp, c"a".p(), 1, 1, c"1 == min_max.min_match", c"1 == min_max.max_match");
        check_min_max!(_cmp, c"abc".p(), 3, 3, c"3 == min_max.min_match", c"3 == min_max.max_match");
        check_min_max!(_cmp, c"a[bc]d".p(), 3, 3, c"3 == min_max.min_match", c"3 == min_max.max_match");
        check_min_max!(_cmp, c"a|bc".p(), 1, 2, c"1 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"ab|c".p(), 1, 2, c"1 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"a||bc".p(), 0, 2, c"0 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"|".p(), 0, 0, c"0 == min_max.min_match", c"0 == min_max.max_match");
        check_min_max!(_cmp, c"(?:ab)".p(), 2, 2, c"2 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"(?:ab|cde)".p(), 2, 3, c"2 == min_max.min_match", c"3 == min_max.max_match");
        check_min_max!(_cmp, c"(?:ab)|cde".p(), 2, 3, c"2 == min_max.min_match", c"3 == min_max.max_match");
        check_min_max!(_cmp, c"(ab)".p(), 2, 2, c"2 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"(ab|cde)".p(), 2, 3, c"2 == min_max.min_match", c"3 == min_max.max_match");
        check_min_max!(_cmp, c"(ab)\\1".p(), 2, c"2 == min_max.min_match");
        check_min_max!(_cmp, c"(ab|cde)\\1".p(), 2, c"2 == min_max.min_match");
        check_min_max!(_cmp, c"(?:ab)?".p(), 0, 2, c"0 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"(?:ab)*".p(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"(?:ab)+".p(), 2, c"2 == min_max.min_match");
        check_min_max!(_cmp, c"a?".p(), 0, 1, c"0 == min_max.min_match", c"1 == min_max.max_match");
        check_min_max!(_cmp, c"a*".p(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"a+".p(), 1, c"1 == min_max.min_match");
        check_min_max!(_cmp, c"a??".p(), 0, 1, c"0 == min_max.min_match", c"1 == min_max.max_match");
        check_min_max!(_cmp, c"a*?".p(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"a+?".p(), 1, c"1 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a?)?".p(), 0, 1, c"0 == min_max.min_match", c"1 == min_max.max_match");
        check_min_max!(_cmp, c"(?:a*)?".p(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a+)?".p(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a?)+".p(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a*)+".p(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a+)+".p(), 1, c"1 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a?)*".p(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a*)*".p(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a+)*".p(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"a{0}".p(), 0, 0, c"0 == min_max.min_match", c"0 == min_max.max_match");
        check_min_max!(_cmp, c"(?:a+){0}".p(), 0, 0, c"0 == min_max.min_match", c"0 == min_max.max_match");
        check_min_max!(_cmp, c"(?:a+){0,0}".p(), 0, 0, c"0 == min_max.min_match", c"0 == min_max.max_match");
        check_min_max!(_cmp, c"a*b".p(), 1, c"1 == min_max.min_match");
        check_min_max!(_cmp, c"a+b".p(), 2, c"2 == min_max.min_match");
        check_min_max!(_cmp, c"a*b|c".p(), 1, c"1 == min_max.min_match");
        check_min_max!(_cmp, c"a+b|c".p(), 1, c"1 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a{5,1000000}){3,1000000}".p(), 15, c"15 == min_max.min_match");
        check_min_max!(_cmp, c"(?:ab){4,7}".p(), 8, 14, c"8 == min_max.min_match", c"14 == min_max.max_match");
        check_min_max!(_cmp, c"a\\bc".p(), 2, 2, c"2 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"a\\Bc".p(), 2, 2, c"2 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"a\\sc".p(), 3, 3, c"3 == min_max.min_match", c"3 == min_max.max_match");
        check_min_max!(_cmp, c"a\\Sc".p(), 3, 3, c"3 == min_max.min_match", c"3 == min_max.max_match");
        check_min_max!(_cmp, c"a(?=b)c".p(), 2, 2, c"2 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"a(?=bbb|bb)c".p(), 2, 2, c"2 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"a(?!bbb|bb)c".p(), 2, 2, c"2 == min_max.min_match", c"2 == min_max.max_match");
        check_parse_eq(c"(?<a>x)(?<b>x)(?<c>x)\\k<a>".p(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 1))".p(), true);
        check_parse_eq(c"(?<a>x)(?<b>x)(?<c>x)\\k<b>".p(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 2))".p(), true);
        check_parse_eq(c"(?<a>x)(?<b>x)(?<c>x)\\k<c>".p(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 3))".p(), true);
        check_parse_eq(c"(?<a>a)\\k<a>".p(), c"(: (^ 'a') (<- 1))".p(), true);
        check_parse_eq(c"(?<a>a\\k<a>)".p(), c"(^ 'a')".p(), true);
        check_parse_eq(c"(?<a>\\k<a>a)".p(), c"(^ 'a')".p(), true);
        check_parse_eq(c"(?<a>\\k<b>)(?<b>\\k<a>)".p(), c"(: (^ (<- 2)) (^ (<- 1)))".p(), true);
        check_parse_eq(c"\\k<a>(?<a>a)".p(), c"(: (<- 1) (^ 'a'))".p(), true);
        check_parse_eq(c"(?<\\u{03C0}>a)".p(), c"(^ 'a')".p(), true);
        check_parse_eq(c"(?<\\u03C0>a)".p(), c"(^ 'a')".p(), true);
    }
}

pub static REGEXP_TEST_PARSER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_parser_test_test_info() {
    *REGEXP_TEST_PARSER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Parser".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    194,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                194,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                194,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRegExpTestParserTest>(
                    TestFactoryImpl::<RegExpTestParserTest>::new_regexp_test_parser_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RegExpTestParserTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REGEXP_TEST_PARSER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestParserTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestParserTest),
    pub delete: unsafe fn(*mut RegExpTestParserTest),
    pub set_up: unsafe fn(*mut RegExpTestParserTest),
    pub tear_down: unsafe fn(*mut RegExpTestParserTest),
    pub test_body: unsafe fn(*mut RegExpTestParserTest),
    pub setup: unsafe fn(*mut RegExpTestParserTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_PARSER_TEST_VTABLE: rt::Const<(rt::VTable<RegExpTestParserTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpTestParserTestVtable {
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
pub struct RegExpTestParserRegressionTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestParserRegressionTest, base: InternalTestWithIsolate);

impl RegExpTestParserRegressionTest {
    pub unsafe fn test_body(&self) {
        check_parse_eq(c"[A-Z$-][x]".p(), c"(! [A-Z $ -] [x])".p(), false);
        check_parse_eq(c"a{3,4*}".p(), c"(: 'a{3,' (# 0 - g '4') '}')".p(), false);
        check_parse_eq(c"{".p(), c"'{'".p(), false);
        check_parse_eq(c"a|".p(), c"(| 'a' %)".p(), false);
    }
}

pub static REGEXP_TEST_PARSER_REGRESSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_parser_regression_test_test_info() {
    *REGEXP_TEST_PARSER_REGRESSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ParserRegression".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    477,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                477,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                477,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRegExpTestParserRegressionTest>(
                    TestFactoryImpl::<RegExpTestParserRegressionTest>::new_regexp_test_parser_regression_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RegExpTestParserRegressionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REGEXP_TEST_PARSER_REGRESSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestParserRegressionTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestParserRegressionTest),
    pub delete: unsafe fn(*mut RegExpTestParserRegressionTest),
    pub set_up: unsafe fn(*mut RegExpTestParserRegressionTest),
    pub tear_down: unsafe fn(*mut RegExpTestParserRegressionTest),
    pub test_body: unsafe fn(*mut RegExpTestParserRegressionTest),
    pub setup: unsafe fn(*mut RegExpTestParserRegressionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_PARSER_REGRESSION_TEST_VTABLE: rt::Const<(rt::VTable<RegExpTestParserRegressionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpTestParserRegressionTestVtable {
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

pub unsafe fn expect_error(input: Ptr<i8>, expected: Ptr<i8>, unicode: bool) {
    let isolate = v8_isolate::Isolate::get_current().cast::<Isolate>();
    let _scope = rt::scoped(HandleScope::new(v8_isolate::Isolate::get_current()));
    rt::object!(zone = Zone::construct(isolate.allocator(), c"ExpectError".p()));
    let str_ = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(input, AllocationType::Young),
    );
    let mut result = CompileData::new();
    let flags = Flags::<i32, i32, i32>::new();
    if unicode {
        flags.bitor_assign(flag::UNICODE);
    }
    check!(
        !Parser::parse_regexp_from_heap_string(isolate, zone, str_, flags, result.p()),
        c"!regexp::Parser::ParseRegExpFromHeapString(isolate, &zone, str, flags, &result)"
    );
    check_null!(result.tree, c"(result.tree) == nullptr");
    let _cmp = !matches!(result.error, Error::None);
    rt::check!(_cmp, v8_fatal, c"regexp::Error::kNone != result.error");
    check_eq!(
        0,
        strcmp(expected.raw(), error_string(result.error).raw()),
        c"0 == strcmp(expected, ErrorString(result.error))"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestErrorsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestErrorsTest, base: InternalTestWithIsolate);

impl RegExpTestErrorsTest {
    pub unsafe fn test_body(&self) {
        let end_backslash = c"\\ at end of pattern".p();
        expect_error(c"\\".p(), end_backslash, false);
        let unterminated_group = c"Unterminated group".p();
        expect_error(c"(foo".p(), unterminated_group, false);
        let invalid_group = c"Invalid group".p();
        expect_error(c"(?".p(), invalid_group, false);
        let unterminated_character_class = c"Unterminated character class".p();
        expect_error(c"[".p(), unterminated_character_class, false);
        expect_error(c"[a-".p(), unterminated_character_class, false);
        let nothing_to_repeat = c"Nothing to repeat".p();
        expect_error(c"*".p(), nothing_to_repeat, false);
        expect_error(c"?".p(), nothing_to_repeat, false);
        expect_error(c"+".p(), nothing_to_repeat, false);
        expect_error(c"{1}".p(), nothing_to_repeat, false);
        expect_error(c"{1,2}".p(), nothing_to_repeat, false);
        expect_error(c"{1,}".p(), nothing_to_repeat, false);
        // Check that we don't allow more than kMaxCapture captures
        let max_captures: i32 = 1 << 16; // Must match regexp::Parser::MAX_CAPTURES.
        let too_many_captures = c"Too many captures".p();
        rt::object!(os = ostringstream::construct());
        let mut i: i32 = 0;
        while i <= max_captures {
            print_str(os.cast(), c"()".p());
            i += 1;
        }
        {
            rt::object!(string, t = os.str());
            expect_error(t.c_str(), too_many_captures, false);
        }
        let invalid_capture_name = c"Invalid capture group name".p();
        expect_error(c"(?<>.)".p(), invalid_capture_name, true);
        expect_error(c"(?<1>.)".p(), invalid_capture_name, true);
        expect_error(c"(?<_%>.)".p(), invalid_capture_name, true);
        expect_error(c"\\k<a".p(), invalid_capture_name, true);
        let duplicate_capture_name = c"Duplicate capture group name".p();
        expect_error(c"(?<a>.)(?<a>.)".p(), duplicate_capture_name, true);
        let invalid_unicode_escape = c"Invalid Unicode escape".p();
        expect_error(c"(?<\\u{FISK}".p(), invalid_unicode_escape, true);
        let invalid_capture_referenced = c"Invalid named capture referenced".p();
        expect_error(c"\\k<a>".p(), invalid_capture_referenced, true);
        expect_error(c"(?<b>)\\k<a>".p(), invalid_capture_referenced, true);
        let invalid_named_reference = c"Invalid named reference".p();
        expect_error(c"\\ka".p(), invalid_named_reference, true);
    }
}

pub static REGEXP_TEST_ERRORS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_errors_test_test_info() {
    *REGEXP_TEST_ERRORS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Errors".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    502,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                502,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                502,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRegExpTestErrorsTest>(
                    TestFactoryImpl::<RegExpTestErrorsTest>::new_regexp_test_errors_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RegExpTestErrorsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REGEXP_TEST_ERRORS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestErrorsTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestErrorsTest),
    pub delete: unsafe fn(*mut RegExpTestErrorsTest),
    pub set_up: unsafe fn(*mut RegExpTestErrorsTest),
    pub tear_down: unsafe fn(*mut RegExpTestErrorsTest),
    pub test_body: unsafe fn(*mut RegExpTestErrorsTest),
    pub setup: unsafe fn(*mut RegExpTestErrorsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_ERRORS_TEST_VTABLE: rt::Const<(rt::VTable<RegExpTestErrorsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpTestErrorsTestVtable {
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

pub unsafe fn is_digit(c: u32) -> bool { b'0' as u32 <= c && c <= b'9' as u32 }

pub unsafe fn not_digit(c: u32) -> bool { !is_digit(c) }

pub unsafe fn not_white_space_nor_line_termiantor(c: u32) -> bool { !is_white_space_or_line_terminator(c) }

pub unsafe fn not_word(c: u32) -> bool { !is_regexp_word(c) }

pub unsafe fn not_line_terminator(c: u32) -> bool { !is_line_terminator(c) }

pub unsafe fn test_character_class_escapes(c: StandardCharacterSet, pred: Option<unsafe fn(u32) -> bool>) {
    rt::object!(
        zone = Zone::construct(
            v8_isolate::Isolate::get_current().cast::<Isolate>().allocator(),
            c"TestCharacterClassEscapes".p()
        )
    );
    let ranges = zone.make(ZoneList::<CharacterRange>::new(2, zone));
    CharacterRange::add_class_escape(c, ranges, false, zone);
    for i in 0..1u32 << 16 {
        let mut in_class = false;
        let mut j: i32 = 0;
        while !in_class && j < ranges.length() {
            let range = ranges.at(j);
            in_class = range.from() <= i && i <= range.to();
            j += 1;
        }
        check_eq!(rt::known(pred)(i), in_class, c"pred(i) == in_class");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestCharacterClassEscapesTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestCharacterClassEscapesTest, base: InternalTestWithIsolate);

impl RegExpTestCharacterClassEscapesTest {
    pub unsafe fn test_body(&self) {
        test_character_class_escapes(standard_character_set::NOT_LINE_TERMINATOR, Some(not_line_terminator));
        test_character_class_escapes(standard_character_set::DIGIT, Some(is_digit));
        test_character_class_escapes(standard_character_set::NOT_DIGIT, Some(not_digit));
        test_character_class_escapes(standard_character_set::WHITESPACE, Some(is_white_space_or_line_terminator));
        test_character_class_escapes(standard_character_set::NOT_WHITESPACE, Some(not_white_space_nor_line_termiantor));
        test_character_class_escapes(standard_character_set::WORD, Some(is_regexp_word));
        test_character_class_escapes(standard_character_set::NOT_WORD, Some(not_word));
    }
}

pub static REGEXP_TEST_CHARACTER_CLASS_ESCAPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_character_class_escapes_test_test_info() {
    *REGEXP_TEST_CHARACTER_CLASS_ESCAPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"CharacterClassEscapes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 577)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 577), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 577), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestCharacterClassEscapesTest>(TestFactoryImpl::<RegExpTestCharacterClassEscapesTest>::new_regexp_test_character_class_escapes_test())).0).release().cast())
    };
}

impl RegExpTestCharacterClassEscapesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REGEXP_TEST_CHARACTER_CLASS_ESCAPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestCharacterClassEscapesTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestCharacterClassEscapesTest),
    pub delete: unsafe fn(*mut RegExpTestCharacterClassEscapesTest),
    pub set_up: unsafe fn(*mut RegExpTestCharacterClassEscapesTest),
    pub tear_down: unsafe fn(*mut RegExpTestCharacterClassEscapesTest),
    pub test_body: unsafe fn(*mut RegExpTestCharacterClassEscapesTest),
    pub setup: unsafe fn(*mut RegExpTestCharacterClassEscapesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_CHARACTER_CLASS_ESCAPES_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestCharacterClassEscapesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestCharacterClassEscapesTestVtable {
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

pub unsafe fn compile(input: Ptr<i8>, multiline: bool, unicode: bool, is_one_byte: bool, zone: Ptr<Zone>) -> Ptr<Node> {
    let isolate = v8_isolate::Isolate::get_current().cast::<Isolate>();
    let str_ = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(input, AllocationType::Young),
    );
    let mut compile_data = CompileData::new();
    compile_data.compilation_target = CompilationTarget::Native;
    let flags = Flags::<i32, i32, i32>::new();
    if multiline {
        flags.bitor_assign(flag::MULTILINE);
    }
    if unicode {
        flags.bitor_assign(flag::UNICODE);
    }
    if !Parser::parse_regexp_from_heap_string(isolate, zone, str_, flags, compile_data.p()) {
        return Ptr::null();
    }
    let pattern = <DirectHandle<String>>::from_handle(
        isolate
            .factory()
            .new_string_from_utf8(string_view::from_value(input), AllocationType::Young)
            .to_handle_checked(),
    );
    let sample_subject = <DirectHandle<String>>::from_handle(
        isolate
            .factory()
            .new_string_from_utf8(
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                AllocationType::Young,
            )
            .to_handle_checked(),
    );
    let re_data =
        trusted_cast::<IrRegExpData, RegExpData, _, DirectHandle<IrRegExpData>>(isolate.factory().new_ir_regexp_data(
            pattern,
            pattern,
            JSRegExp::as_js_regexp_flags(flags),
            compile_data.capture_count,
            JSRegExp::NO_BACKTRACK_LIMIT,
            0,
            DirectHandle::new(),
        ));
    RegExp::compile_for_testing(isolate, zone, compile_data.p(), flags, pattern, sample_subject, re_data, is_one_byte);
    compile_data.node
}

pub unsafe fn execute(input: Ptr<i8>, multiline: bool, unicode: bool, is_one_byte: bool) {
    let _scope = rt::scoped(HandleScope::new(v8_isolate::Isolate::get_current()));
    rt::object!(
        zone = Zone::construct(v8_isolate::Isolate::get_current().cast::<Isolate>().allocator(), c"Execute".p())
    );
    compile(input, multiline, unicode, is_one_byte, zone);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextInitializer {
    pub scope: HandleScope,
    pub env: Local<Context>,
}

impl ContextInitializer {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().scope = HandleScope::new(v8_isolate::Isolate::get_current());
        self.m().env = Context::make(
            v8_isolate::Isolate::get_current(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.env.enter();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.env.exit();
        self.scope.destroy();
    }
}

impl rt::Destroy for ContextInitializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextInitializer) { ContextInitializer::destroy(&*this) }
}

/// Create new JSRegExp object with only necessary fields (for this tests)
/// initialized.
pub unsafe fn create_js_regexp(
    source: DirectHandle<String>,
    code: DirectHandle<Code>,
    is_unicode: bool,
) -> DirectHandle<JSRegExp> {
    let isolate = v8_isolate::Isolate::get_current().cast::<Isolate>();
    let factory = isolate.factory();
    let constructor = <DirectHandle<JSFunction>>::from_handle(isolate.regexp_function());
    let regexp = <DirectHandle<JSRegExp>>::from_handle(cast::<JSRegExp, JSObject, _, Handle_2<JSRegExp>>(
        factory.new_js_object(constructor, AllocationType::Young, NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper),
    ));
    regexp.set_flags(TaggedObject::from_tagged_impl(Smi::from_int(0).base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    factory.set_regexp_irregexp_data(
        regexp,
        source,
        source,
        <Flags<JSRegExpFlag, u32>>::new(),
        0,
        JSRegExp::NO_BACKTRACK_LIMIT,
        true as u32,
        DirectHandle::new(),
    );
    let data = trusted_cast::<IrRegExpData, RegExpData, _, Tagged<IrRegExpData>>(
        regexp.data(IsolateForSandbox::from_isolate(isolate)),
    );
    let is_latin1 = !is_unicode;
    data.set_code(is_latin1, code.deref());
    regexp
}

pub unsafe fn execute_js_regexp(
    regexp: Tagged<JSRegExp>,
    input: Tagged<String>,
    start_offset: i32,
    input_start: usize,
    input_end: usize,
    captures: Ptr<i32>,
) -> NativeRegExpMacroAssemblerResult {
    // For testing, we don't bother to pass in the `captures` size. This is okay
    // as long as the caller knows what they're doing, and avoids having the
    // engine write OOB or exiting a global execution loop early.
    NativeRegExpMacroAssemblerResult::from_raw(NativeRegExpMacroAssembler::execute_for_testing(
        input,
        start_offset,
        Ptr::new(input_start as *mut u8),
        Ptr::new(input_end as *mut u8),
        captures,
        CAPTURES_SIZE,
        v8_isolate::Isolate::get_current().cast(),
        regexp,
    ))
}

/// For testing, we don't bother to pass in the `captures` size. This is okay
/// as long as the caller knows what they're doing, and avoids having the
/// engine write OOB or exiting a global execution loop early.
pub const CAPTURES_SIZE: i32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeSuccessTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestMacroAssemblerNativeSuccessTest, base: InternalTestWithIsolate);

impl RegExpTestMacroAssemblerNativeSuccessTest {
    pub unsafe fn test_body(&self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        rt::object!(
            m = RegExpMacroAssemblerX64::construct(
                TestWithIsolate::i_isolate(self),
                zone,
                RegExpMacroAssembler::LATIN1,
                4
            )
        );
        m.succeed();
        let source = <DirectHandle<String>>::from_handle(
            factory
                .new_string_from_static_chars::<1>(Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]), AllocationType::Young),
        );
        let code_object = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(
            m.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let code = trusted_cast::<Code, Object, _, DirectHandle<Code>>(code_object);
        let regexp = create_js_regexp(source, code, false);
        let mut captures: [i32; 4] = [42, 37, 87, 117];
        let input = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<7>(Ptr::new(rt::literal(b"foofoo\0")), AllocationType::Young),
        );
        let seq_input = cast::<SeqOneByteString, String, _, DirectHandle<SeqOneByteString>>(input);
        let start_adr = seq_input.get_chars_address();
        let result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(seq_input.length() as usize),
            captures.p().cast(),
        );
        check_eq!(result);
        check_eq!(-1, captures[0], c"-1 == captures[0]");
        check_eq!(-1, captures[1], c"-1 == captures[1]");
        check_eq!(-1, captures[2], c"-1 == captures[2]");
        check_eq!(-1, captures[3], c"-1 == captures[3]");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SUCCESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_success_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SUCCESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"MacroAssemblerNativeSuccess".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 733)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 733), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 733), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestMacroAssemblerNativeSuccessTest>(TestFactoryImpl::<RegExpTestMacroAssemblerNativeSuccessTest>::new_regexp_test_macro_assembler_native_success_test())).0).release().cast())
    };
}

impl RegExpTestMacroAssemblerNativeSuccessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SUCCESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeSuccessTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestMacroAssemblerNativeSuccessTest),
    pub delete: unsafe fn(*mut RegExpTestMacroAssemblerNativeSuccessTest),
    pub set_up: unsafe fn(*mut RegExpTestMacroAssemblerNativeSuccessTest),
    pub tear_down: unsafe fn(*mut RegExpTestMacroAssemblerNativeSuccessTest),
    pub test_body: unsafe fn(*mut RegExpTestMacroAssemblerNativeSuccessTest),
    pub setup: unsafe fn(*mut RegExpTestMacroAssemblerNativeSuccessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SUCCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestMacroAssemblerNativeSuccessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestMacroAssemblerNativeSuccessTestVtable {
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
pub struct RegExpTestMacroAssemblerNativeSimpleTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestMacroAssemblerNativeSimpleTest, base: InternalTestWithIsolate);

impl RegExpTestMacroAssemblerNativeSimpleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        rt::object!(
            m = RegExpMacroAssemblerX64::construct(
                TestWithIsolate::i_isolate(self),
                zone,
                RegExpMacroAssembler::LATIN1,
                4
            )
        );
        let mut fail = Label::new();
        let mut backtrack = Label::new();
        m.push_backtrack(fail.p());
        m.check_not_at_start(0, Ptr::null());
        m.load_current_character(2, Ptr::null(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.check_not_character(b'o' as u32, Ptr::null());
        m.load_current_character(1, Ptr::null(), false, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.check_not_character(b'o' as u32, Ptr::null());
        m.load_current_character(0, Ptr::null(), false, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.check_not_character(b'f' as u32, Ptr::null());
        m.write_current_position_to_register(0, 0);
        m.write_current_position_to_register(1, 3);
        m.advance_current_position(3);
        m.push_backtrack(backtrack.p());
        m.succeed();
        m.bind_jump_target(backtrack.p());
        m.backtrack();
        m.bind_jump_target(fail.p());
        m.fail();
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<5>(Ptr::new(rt::literal(b"^foo\0")), AllocationType::Young),
        );
        let code_object = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(
            m.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let code = trusted_cast::<Code, Object, _, DirectHandle<Code>>(code_object);
        let regexp = create_js_regexp(source, code, false);
        let mut captures: [i32; 4] = [42, 37, 87, 117];
        let mut input = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<7>(Ptr::new(rt::literal(b"foofoo\0")), AllocationType::Young),
        );
        let mut seq_input = cast::<SeqOneByteString, String, _, DirectHandle<SeqOneByteString>>(input);
        let mut start_adr = seq_input.get_chars_address();
        let mut result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(input.length() as usize),
            captures.p().cast(),
        );
        check_eq!(result);
        check_eq!(0, captures[0], c"0 == captures[0]");
        check_eq!(3, captures[1], c"3 == captures[1]");
        check_eq!(-1, captures[2], c"-1 == captures[2]");
        check_eq!(-1, captures[3], c"-1 == captures[3]");
        input = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<10>(Ptr::new(rt::literal(b"barbarbar\0")), AllocationType::Young),
        );
        seq_input = cast::<SeqOneByteString, String, _, DirectHandle<SeqOneByteString>>(input);
        start_adr = seq_input.get_chars_address();
        result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(input.length() as usize),
            captures.p().cast(),
        );
        let _cmp = matches!(result, NativeRegExpMacroAssemblerResult::FAILURE);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::FAILURE == result");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SIMPLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_simple_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SIMPLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"MacroAssemblerNativeSimple".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 764)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 764), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 764), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestMacroAssemblerNativeSimpleTest>(TestFactoryImpl::<RegExpTestMacroAssemblerNativeSimpleTest>::new_regexp_test_macro_assembler_native_simple_test())).0).release().cast())
    };
}

impl RegExpTestMacroAssemblerNativeSimpleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SIMPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeSimpleTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestMacroAssemblerNativeSimpleTest),
    pub delete: unsafe fn(*mut RegExpTestMacroAssemblerNativeSimpleTest),
    pub set_up: unsafe fn(*mut RegExpTestMacroAssemblerNativeSimpleTest),
    pub tear_down: unsafe fn(*mut RegExpTestMacroAssemblerNativeSimpleTest),
    pub test_body: unsafe fn(*mut RegExpTestMacroAssemblerNativeSimpleTest),
    pub setup: unsafe fn(*mut RegExpTestMacroAssemblerNativeSimpleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SIMPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestMacroAssemblerNativeSimpleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestMacroAssemblerNativeSimpleTestVtable {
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
pub struct RegExpTestMacroAssemblerNativeSimpleUC16Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestMacroAssemblerNativeSimpleUC16Test, base: InternalTestWithIsolate);

impl RegExpTestMacroAssemblerNativeSimpleUC16Test {
    pub unsafe fn test_body(&self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        rt::object!(
            m = RegExpMacroAssemblerX64::construct(
                TestWithIsolate::i_isolate(self),
                zone,
                RegExpMacroAssembler::UC16,
                4
            )
        );
        let mut fail = Label::new();
        let mut backtrack = Label::new();
        m.push_backtrack(fail.p());
        m.check_not_at_start(0, Ptr::null());
        m.load_current_character(2, Ptr::null(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.check_not_character(b'o' as u32, Ptr::null());
        m.load_current_character(1, Ptr::null(), false, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.check_not_character(b'o' as u32, Ptr::null());
        m.load_current_character(0, Ptr::null(), false, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.check_not_character(b'f' as u32, Ptr::null());
        m.write_current_position_to_register(0, 0);
        m.write_current_position_to_register(1, 3);
        m.advance_current_position(3);
        m.push_backtrack(backtrack.p());
        m.succeed();
        m.bind_jump_target(backtrack.p());
        m.backtrack();
        m.bind_jump_target(fail.p());
        m.fail();
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<5>(Ptr::new(rt::literal(b"^foo\0")), AllocationType::Young),
        );
        let code_object = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(
            m.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let code = trusted_cast::<Code, Object, _, DirectHandle<Code>>(code_object);
        let regexp = create_js_regexp(source, code, true);
        let mut captures: [i32; 4] = [42, 37, 87, 117];
        let mut input = <DirectHandle<String>>::from_handle(
            factory
                .new_string_from_two_byte(Vector::with_data(INPUT_DATA.p().cast(), 6), AllocationType::Young)
                .to_handle_checked(),
        );
        let mut seq_input = cast::<SeqTwoByteString, String, _, DirectHandle<SeqTwoByteString>>(input);
        let mut start_adr = seq_input.get_chars_address();
        let mut result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(input.length() as usize),
            captures.p().cast(),
        );
        check_eq!(result);
        check_eq!(0, captures[0], c"0 == captures[0]");
        check_eq!(3, captures[1], c"3 == captures[1]");
        check_eq!(-1, captures[2], c"-1 == captures[2]");
        check_eq!(-1, captures[3], c"-1 == captures[3]");
        input = <DirectHandle<String>>::from_handle(
            factory
                .new_string_from_two_byte(Vector::with_data(INPUT_DATA2.p().cast(), 9), AllocationType::Young)
                .to_handle_checked(),
        );
        seq_input = cast::<SeqTwoByteString, String, _, DirectHandle<SeqTwoByteString>>(input);
        start_adr = seq_input.get_chars_address();
        result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(input.length().wrapping_mul(2) as usize),
            captures.p().cast(),
        );
        let _cmp = matches!(result, NativeRegExpMacroAssemblerResult::FAILURE);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::FAILURE == result");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SIMPLE_UC16_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_simple_uc16_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SIMPLE_UC16_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"MacroAssemblerNativeSimpleUC16".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 821)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 821), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 821), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestMacroAssemblerNativeSimpleUC16Test>(TestFactoryImpl::<RegExpTestMacroAssemblerNativeSimpleUC16Test>::new_regexp_test_macro_assembler_native_simple_uc16_test())).0).release().cast())
    };
}

pub static INPUT_DATA: rt::Const<[u16; 6]> =
    rt::Const::new([b'f' as u16, b'o' as u16, b'o' as u16, b'f' as u16, b'o' as u16, 0x2603]);

pub static INPUT_DATA2: rt::Const<[u16; 9]> = rt::Const::new([
    b'b' as u16,
    b'a' as u16,
    b'r' as u16,
    b'b' as u16,
    b'a' as u16,
    b'r' as u16,
    b'b' as u16,
    b'a' as u16,
    0x2603,
]);

impl RegExpTestMacroAssemblerNativeSimpleUC16Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SIMPLE_UC16_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeSimpleUC16TestVtable {
    pub destroy: unsafe fn(*mut RegExpTestMacroAssemblerNativeSimpleUC16Test),
    pub delete: unsafe fn(*mut RegExpTestMacroAssemblerNativeSimpleUC16Test),
    pub set_up: unsafe fn(*mut RegExpTestMacroAssemblerNativeSimpleUC16Test),
    pub tear_down: unsafe fn(*mut RegExpTestMacroAssemblerNativeSimpleUC16Test),
    pub test_body: unsafe fn(*mut RegExpTestMacroAssemblerNativeSimpleUC16Test),
    pub setup: unsafe fn(*mut RegExpTestMacroAssemblerNativeSimpleUC16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SIMPLE_UC16_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestMacroAssemblerNativeSimpleUC16TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestMacroAssemblerNativeSimpleUC16TestVtable {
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
pub struct RegExpTestMacroAssemblerNativeBacktrackTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestMacroAssemblerNativeBacktrackTest, base: InternalTestWithIsolate);

impl RegExpTestMacroAssemblerNativeBacktrackTest {
    pub unsafe fn test_body(&self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        rt::object!(
            m = RegExpMacroAssemblerX64::construct(
                TestWithIsolate::i_isolate(self),
                zone,
                RegExpMacroAssembler::LATIN1,
                0
            )
        );
        let mut fail = Label::new();
        let mut backtrack = Label::new();
        m.load_current_character(10, fail.p(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.succeed();
        m.bind_jump_target(fail.p());
        m.push_backtrack(backtrack.p());
        m.load_current_character(10, Ptr::null(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.succeed();
        m.bind_jump_target(backtrack.p());
        m.fail();
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<11>(Ptr::new(rt::literal(b"..........\0")), AllocationType::Young),
        );
        let code_object = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(
            m.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let code = trusted_cast::<Code, Object, _, DirectHandle<Code>>(code_object);
        let regexp = create_js_regexp(source, code, false);
        let input = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<7>(Ptr::new(rt::literal(b"foofoo\0")), AllocationType::Young),
        );
        let seq_input = cast::<SeqOneByteString, String, _, DirectHandle<SeqOneByteString>>(input);
        let start_adr = seq_input.get_chars_address();
        let result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(input.length() as usize),
            Ptr::null(),
        );
        let _cmp = matches!(result, NativeRegExpMacroAssemblerResult::FAILURE);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::FAILURE == result");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACKTRACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_backtrack_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACKTRACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"MacroAssemblerNativeBacktrack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 888)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 888), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 888), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestMacroAssemblerNativeBacktrackTest>(TestFactoryImpl::<RegExpTestMacroAssemblerNativeBacktrackTest>::new_regexp_test_macro_assembler_native_backtrack_test())).0).release().cast())
    };
}

impl RegExpTestMacroAssemblerNativeBacktrackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACKTRACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeBacktrackTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestMacroAssemblerNativeBacktrackTest),
    pub delete: unsafe fn(*mut RegExpTestMacroAssemblerNativeBacktrackTest),
    pub set_up: unsafe fn(*mut RegExpTestMacroAssemblerNativeBacktrackTest),
    pub tear_down: unsafe fn(*mut RegExpTestMacroAssemblerNativeBacktrackTest),
    pub test_body: unsafe fn(*mut RegExpTestMacroAssemblerNativeBacktrackTest),
    pub setup: unsafe fn(*mut RegExpTestMacroAssemblerNativeBacktrackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACKTRACK_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestMacroAssemblerNativeBacktrackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestMacroAssemblerNativeBacktrackTestVtable {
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

/// A power-of-two mask compared against zero or against itself tests a single
/// bit of the loaded characters; arm64 folds each such check into tbz/tbnz.
/// Cover c == 0 and c == mask for both checks, with an explicit label and with
/// the implicit backtrack target, and bits above 7 through multi-character
/// loads. Every exit records itself in register 2 so the test can tell which
/// check fired.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest, base: InternalTestWithIsolate);

impl RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest {
    pub unsafe fn test_body(&self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        rt::object!(
            m = RegExpMacroAssemblerX64::construct(
                TestWithIsolate::i_isolate(self),
                zone,
                RegExpMacroAssembler::LATIN1,
                4
            )
        );
        let matched: i32 = 1;
        let label: i32 = 2;
        let backtrack: i32 = 3;
        let mut on_label = Label::new();
        let mut on_backtrack = Label::new();
        m.push_backtrack(on_backtrack.p());
        // All four characters as one word: bit 31 is bit 7 of the last character.
        m.load_current_character(0, Ptr::null(), true, 4, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.check_character_after_and(0x80000000, 0x80000000, on_label.p());
        // Two characters as a half-word: bit 15 is bit 7 of the second character.
        m.load_current_character(0, Ptr::null(), false, 2, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.check_not_character_after_and(0, 0x8000, Ptr::null());
        // Single characters.
        m.load_current_character(0, Ptr::null(), false, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.check_not_character_after_and(0, 0x80, Ptr::null());
        m.check_not_character_after_and(1, 1, on_label.p());
        m.load_current_character(1, Ptr::null(), false, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.check_character_after_and(0, 0x40, Ptr::null());
        m.check_character_after_and(0x20, 0x20, on_label.p());
        m.write_current_position_to_register(0, 0);
        m.write_current_position_to_register(1, 4);
        m.write_current_position_to_register(2, matched);
        m.succeed();
        m.bind(on_label.p());
        m.write_current_position_to_register(2, label);
        m.succeed();
        m.bind_jump_target(on_backtrack.p());
        m.write_current_position_to_register(2, backtrack);
        m.succeed();
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<5>(Ptr::new(rt::literal(b"....\0")), AllocationType::Young),
        );
        let code_object = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(
            m.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let code = trusted_cast::<Code, Object, _, DirectHandle<Code>>(code_object);
        let regexp = create_js_regexp(source, code, false);
        // 'a' (0x61) has bit 7 clear and bit 0 set, 'B' (0x42) has bit 6 set and
        // bit 5 clear, and no character has bit 7 set.
        let mut cases: [RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct; 7] = [
            RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct {
                input: c"aBcD".p(),
                exit: matched,
            },
            /* Bit 31 of the word set. */
            RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct {
                input: c"aBc\xc4".p(),
                exit: label,
            },
            /* Bit 15 of the half-word set. */
            RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct {
                input: c"a\xc2cD".p(),
                exit: backtrack,
            },
            /* Bit 7 of the first character set. */
            RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct {
                input: c"\xe1BcD".p(),
                exit: backtrack,
            },
            /* Bit 0 of the first character clear. */
            RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct {
                input: c"bBcD".p(),
                exit: label,
            },
            /* Bit 6 of the second character clear. */
            RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct {
                input: c"a\x02cD".p(),
                exit: backtrack,
            },
            /* Bit 5 of the second character set. */
            RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct {
                input: c"abcD".p(),
                exit: label,
            },
        ];
        for c in rt::each_in(cases.p()) {
            let input = <DirectHandle<String>>::from_handle(
                factory.new_string_from_one_byte(one_byte_vector(c.input), AllocationType::Young).to_handle_checked(),
            );
            let seq_input = cast::<SeqOneByteString, String, _, DirectHandle<SeqOneByteString>>(input);
            let start_adr = seq_input.get_chars_address();
            let mut captures: [i32; 4] = [42, 37, 87, 117];
            let result = execute_js_regexp(
                regexp.deref(),
                input.deref(),
                0,
                start_adr,
                start_adr.wrapping_add(input.length() as usize),
                captures.p().cast(),
            );
            check_eq!(result);
            check_eq!(c.exit, captures[2], c"c.exit == captures[2]");
            check_eq!(
                (if c.exit == matched { 0 } else { -1 }),
                captures[0],
                c"c.exit == kMatched ? 0 : -1 == captures[0]"
            );
            check_eq!(
                (if c.exit == matched { 4 } else { -1 }),
                captures[1],
                c"c.exit == kMatched ? 4 : -1 == captures[1]"
            );
            check_eq!(-1, captures[3], c"-1 == captures[3]");
        }
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_CHECK_CHARACTER_AFTER_AND_SINGLE_BIT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_check_character_after_and_single_bit_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_CHECK_CHARACTER_AFTER_AND_SINGLE_BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"MacroAssemblerNativeCheckCharacterAfterAndSingleBit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 929)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 929), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 929), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest>(TestFactoryImpl::<RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest>::new_regexp_test_macro_assembler_native_check_character_after_and_single_bit_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct {
    pub input: Ptr<i8>,
    pub exit: i32,
}

impl RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_CHECK_CHARACTER_AFTER_AND_SINGLE_BIT_TEST_VTABLE));
        // A power-of-two mask compared against zero or against itself tests a single
        // bit of the loaded characters; arm64 folds each such check into tbz/tbnz.
        // Cover c == 0 and c == mask for both checks, with an explicit label and with
        // the implicit backtrack target, and bits above 7 through multi-character
        // loads. Every exit records itself in register 2 so the test can tell which
        // check fired.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest),
    pub delete: unsafe fn(*mut RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest),
    pub set_up: unsafe fn(*mut RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest),
    pub tear_down: unsafe fn(*mut RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest),
    pub test_body: unsafe fn(*mut RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest),
    pub setup: unsafe fn(
        *mut RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_CHECK_CHARACTER_AFTER_AND_SINGLE_BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestVtable {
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
pub struct RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test, base: InternalTestWithIsolate);

impl RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test {
    pub unsafe fn test_body(&self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        rt::object!(
            m = RegExpMacroAssemblerX64::construct(
                TestWithIsolate::i_isolate(self),
                zone,
                RegExpMacroAssembler::LATIN1,
                4
            )
        );
        m.write_current_position_to_register(0, 0);
        m.advance_current_position(2);
        m.write_current_position_to_register(1, 0);
        let mut nomatch = Label::new();
        m.check_not_back_reference(0, false, nomatch.p());
        m.fail();
        m.bind(nomatch.p());
        m.advance_current_position(2);
        let mut missing_match = Label::new();
        m.check_not_back_reference(0, false, missing_match.p());
        m.write_current_position_to_register(2, 0);
        m.succeed();
        m.bind(missing_match.p());
        m.fail();
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<9>(Ptr::new(rt::literal(b"^(..)..\x01\0")), AllocationType::Young),
        );
        let code_object = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(
            m.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let code = trusted_cast::<Code, Object, _, DirectHandle<Code>>(code_object);
        let regexp = create_js_regexp(source, code, false);
        let input = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<7>(Ptr::new(rt::literal(b"fooofo\0")), AllocationType::Young),
        );
        let seq_input = cast::<SeqOneByteString, String, _, DirectHandle<SeqOneByteString>>(input);
        let start_adr = seq_input.get_chars_address();
        let mut output = rt::room!([i32; 4]);
        let result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(input.length() as usize),
            output.p().cast(),
        );
        check_eq!(result);
        check_eq!(0, output[0], c"0 == output[0]");
        check_eq!(2, output[1], c"2 == output[1]");
        check_eq!(6, output[2], c"6 == output[2]");
        check_eq!(-1, output[3], c"-1 == output[3]");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REFERENCE_LATIN1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_back_reference_latin1_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REFERENCE_LATIN1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"MacroAssemblerNativeBackReferenceLATIN1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1012)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1012), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1012), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestMacroAssemblerNativeBackReferenceLATIN1Test>(TestFactoryImpl::<RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test>::new_regexp_test_macro_assembler_native_back_reference_latin1_test())).0).release().cast())
    };
}

impl RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REFERENCE_LATIN1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeBackReferenceLATIN1TestVtable {
    pub destroy: unsafe fn(*mut RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test),
    pub delete: unsafe fn(*mut RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test),
    pub set_up: unsafe fn(*mut RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test),
    pub tear_down: unsafe fn(*mut RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test),
    pub test_body: unsafe fn(*mut RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test),
    pub setup:
        unsafe fn(*mut RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REFERENCE_LATIN1_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestMacroAssemblerNativeBackReferenceLATIN1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestMacroAssemblerNativeBackReferenceLATIN1TestVtable {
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
pub struct RegExpTestMacroAssemblerNativeBackReferenceUC16Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestMacroAssemblerNativeBackReferenceUC16Test, base: InternalTestWithIsolate);

impl RegExpTestMacroAssemblerNativeBackReferenceUC16Test {
    pub unsafe fn test_body(&self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        rt::object!(
            m = RegExpMacroAssemblerX64::construct(
                TestWithIsolate::i_isolate(self),
                zone,
                RegExpMacroAssembler::UC16,
                4
            )
        );
        m.write_current_position_to_register(0, 0);
        m.advance_current_position(2);
        m.write_current_position_to_register(1, 0);
        let mut nomatch = Label::new();
        m.check_not_back_reference(0, false, nomatch.p());
        m.fail();
        m.bind(nomatch.p());
        m.advance_current_position(2);
        let mut missing_match = Label::new();
        m.check_not_back_reference(0, false, missing_match.p());
        m.write_current_position_to_register(2, 0);
        m.succeed();
        m.bind(missing_match.p());
        m.fail();
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<9>(Ptr::new(rt::literal(b"^(..)..\x01\0")), AllocationType::Young),
        );
        let code_object = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(
            m.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let code = trusted_cast::<Code, Object, _, DirectHandle<Code>>(code_object);
        let regexp = create_js_regexp(source, code, true);
        let input = <DirectHandle<String>>::from_handle(
            factory
                .new_string_from_two_byte(Vector::with_data(TEST_BODY_INPUT_DATA.p().cast(), 6), AllocationType::Young)
                .to_handle_checked(),
        );
        let seq_input = cast::<SeqTwoByteString, String, _, DirectHandle<SeqTwoByteString>>(input);
        let start_adr = seq_input.get_chars_address();
        let mut output = rt::room!([i32; 4]);
        let result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(input.length().wrapping_mul(2) as usize),
            output.p().cast(),
        );
        check_eq!(result);
        check_eq!(0, output[0], c"0 == output[0]");
        check_eq!(2, output[1], c"2 == output[1]");
        check_eq!(6, output[2], c"6 == output[2]");
        check_eq!(-1, output[3], c"-1 == output[3]");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REFERENCE_UC16_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_back_reference_uc16_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REFERENCE_UC16_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"MacroAssemblerNativeBackReferenceUC16".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1056)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1056), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1056), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestMacroAssemblerNativeBackReferenceUC16Test>(TestFactoryImpl::<RegExpTestMacroAssemblerNativeBackReferenceUC16Test>::new_regexp_test_macro_assembler_native_back_reference_uc16_test())).0).release().cast())
    };
}

pub static TEST_BODY_INPUT_DATA: rt::Const<[u16; 6]> =
    rt::Const::new([b'f' as u16, 0x2028, b'o' as u16, b'o' as u16, b'f' as u16, 0x2028]);

impl RegExpTestMacroAssemblerNativeBackReferenceUC16Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REFERENCE_UC16_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeBackReferenceUC16TestVtable {
    pub destroy: unsafe fn(*mut RegExpTestMacroAssemblerNativeBackReferenceUC16Test),
    pub delete: unsafe fn(*mut RegExpTestMacroAssemblerNativeBackReferenceUC16Test),
    pub set_up: unsafe fn(*mut RegExpTestMacroAssemblerNativeBackReferenceUC16Test),
    pub tear_down: unsafe fn(*mut RegExpTestMacroAssemblerNativeBackReferenceUC16Test),
    pub test_body: unsafe fn(*mut RegExpTestMacroAssemblerNativeBackReferenceUC16Test),
    pub setup:
        unsafe fn(*mut RegExpTestMacroAssemblerNativeBackReferenceUC16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REFERENCE_UC16_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestMacroAssemblerNativeBackReferenceUC16TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestMacroAssemblerNativeBackReferenceUC16TestVtable {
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
pub struct RegExpTestMacroAssemblernativeAtStartTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestMacroAssemblernativeAtStartTest, base: InternalTestWithIsolate);

impl RegExpTestMacroAssemblernativeAtStartTest {
    pub unsafe fn test_body(&self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        rt::object!(
            m = RegExpMacroAssemblerX64::construct(
                TestWithIsolate::i_isolate(self),
                zone,
                RegExpMacroAssembler::LATIN1,
                0
            )
        );
        let mut not_at_start = Label::new();
        let mut newline = Label::new();
        let mut fail = Label::new();
        m.check_not_at_start(0, not_at_start.p());
        // Check that prevchar = '\n' and current = 'f'.
        m.check_character(b'\n' as u32, newline.p());
        m.bind_jump_target(fail.p());
        m.fail();
        m.bind(newline.p());
        m.load_current_character(0, fail.p(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.check_not_character(b'f' as u32, fail.p());
        m.succeed();
        m.bind(not_at_start.p());
        // Check that prevchar = 'o' and current = 'b'.
        let mut prevo = Label::new();
        m.check_character(b'o' as u32, prevo.p());
        m.fail();
        m.bind(prevo.p());
        m.load_current_character(0, fail.p(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.check_not_character(b'b' as u32, fail.p());
        m.succeed();
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<8>(Ptr::new(rt::literal(b"(^f|ob)\0")), AllocationType::Young),
        );
        let code_object = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(
            m.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let code = trusted_cast::<Code, Object, _, DirectHandle<Code>>(code_object);
        let regexp = create_js_regexp(source, code, false);
        let input = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<7>(Ptr::new(rt::literal(b"foobar\0")), AllocationType::Young),
        );
        let seq_input = cast::<SeqOneByteString, String, _, DirectHandle<SeqOneByteString>>(input);
        let start_adr = seq_input.get_chars_address();
        let mut result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(input.length() as usize),
            Ptr::null(),
        );
        check_eq!(result);
        result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            3,
            start_adr.wrapping_add(3),
            start_adr.wrapping_add(input.length() as usize),
            Ptr::null(),
        );
        check_eq!(result);
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLERNATIVE_AT_START_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assemblernative_at_start_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLERNATIVE_AT_START_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"MacroAssemblernativeAtStart".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1104)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1104), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1104), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestMacroAssemblernativeAtStartTest>(TestFactoryImpl::<RegExpTestMacroAssemblernativeAtStartTest>::new_regexp_test_macro_assemblernative_at_start_test())).0).release().cast())
    };
}

impl RegExpTestMacroAssemblernativeAtStartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_MACRO_ASSEMBLERNATIVE_AT_START_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblernativeAtStartTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestMacroAssemblernativeAtStartTest),
    pub delete: unsafe fn(*mut RegExpTestMacroAssemblernativeAtStartTest),
    pub set_up: unsafe fn(*mut RegExpTestMacroAssemblernativeAtStartTest),
    pub tear_down: unsafe fn(*mut RegExpTestMacroAssemblernativeAtStartTest),
    pub test_body: unsafe fn(*mut RegExpTestMacroAssemblernativeAtStartTest),
    pub setup: unsafe fn(*mut RegExpTestMacroAssemblernativeAtStartTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_MACRO_ASSEMBLERNATIVE_AT_START_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestMacroAssemblernativeAtStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestMacroAssemblernativeAtStartTestVtable {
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
pub struct RegExpTestMacroAssemblerNativeBackRefNoCaseTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestMacroAssemblerNativeBackRefNoCaseTest, base: InternalTestWithIsolate);

impl RegExpTestMacroAssemblerNativeBackRefNoCaseTest {
    pub unsafe fn test_body(&self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        rt::object!(
            m = RegExpMacroAssemblerX64::construct(
                TestWithIsolate::i_isolate(self),
                zone,
                RegExpMacroAssembler::LATIN1,
                4
            )
        );
        let mut fail = Label::new();
        let mut succ = Label::new();
        m.write_current_position_to_register(0, 0);
        m.write_current_position_to_register(2, 0);
        m.advance_current_position(3);
        m.write_current_position_to_register(3, 0);
        m.check_not_back_reference_ignore_case(2, false, false, fail.p()); // Match "AbC".
        m.check_not_back_reference_ignore_case(2, false, false, fail.p()); // Match "ABC".
        let mut expected_fail = Label::new();
        m.check_not_back_reference_ignore_case(2, false, false, expected_fail.p());
        m.bind_jump_target(fail.p());
        m.fail();
        m.bind(expected_fail.p());
        m.advance_current_position(3); // Skip "xYz"
        m.check_not_back_reference_ignore_case(2, false, false, succ.p());
        m.fail();
        m.bind(succ.p());
        m.write_current_position_to_register(1, 0);
        m.succeed();
        let source = <DirectHandle<String>>::from_handle(factory.new_string_from_static_chars::<22>(
            Ptr::new(rt::literal(b"^(abc)\x01\x01(?!\x01)...(?!\x01)\0")),
            AllocationType::Young,
        ));
        let code_object = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(
            m.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let code = trusted_cast::<Code, Object, _, DirectHandle<Code>>(code_object);
        let regexp = create_js_regexp(source, code, false);
        let input = <DirectHandle<String>>::from_handle(
            factory
                .new_string_from_static_chars::<15>(Ptr::new(rt::literal(b"aBcAbCABCxYzab\0")), AllocationType::Young),
        );
        let seq_input = cast::<SeqOneByteString, String, _, DirectHandle<SeqOneByteString>>(input);
        let start_adr = seq_input.get_chars_address();
        let mut output = rt::room!([i32; 4]);
        let result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(input.length() as usize),
            output.p().cast(),
        );
        check_eq!(result);
        check_eq!(0, output[0], c"0 == output[0]");
        check_eq!(12, output[1], c"12 == output[1]");
        check_eq!(0, output[2], c"0 == output[2]");
        check_eq!(3, output[3], c"3 == output[3]");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REF_NO_CASE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_back_ref_no_case_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REF_NO_CASE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"MacroAssemblerNativeBackRefNoCase".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1154)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1154), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1154), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestMacroAssemblerNativeBackRefNoCaseTest>(TestFactoryImpl::<RegExpTestMacroAssemblerNativeBackRefNoCaseTest>::new_regexp_test_macro_assembler_native_back_ref_no_case_test())).0).release().cast())
    };
}

impl RegExpTestMacroAssemblerNativeBackRefNoCaseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REF_NO_CASE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeBackRefNoCaseTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestMacroAssemblerNativeBackRefNoCaseTest),
    pub delete: unsafe fn(*mut RegExpTestMacroAssemblerNativeBackRefNoCaseTest),
    pub set_up: unsafe fn(*mut RegExpTestMacroAssemblerNativeBackRefNoCaseTest),
    pub tear_down: unsafe fn(*mut RegExpTestMacroAssemblerNativeBackRefNoCaseTest),
    pub test_body: unsafe fn(*mut RegExpTestMacroAssemblerNativeBackRefNoCaseTest),
    pub setup: unsafe fn(*mut RegExpTestMacroAssemblerNativeBackRefNoCaseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REF_NO_CASE_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestMacroAssemblerNativeBackRefNoCaseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestMacroAssemblerNativeBackRefNoCaseTestVtable {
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
pub struct RegExpTestMacroAssemblerNativeRegistersTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestMacroAssemblerNativeRegistersTest, base: InternalTestWithIsolate);

impl RegExpTestMacroAssemblerNativeRegistersTest {
    pub unsafe fn test_body(&self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        rt::object!(
            m = RegExpMacroAssemblerX64::construct(
                TestWithIsolate::i_isolate(self),
                zone,
                RegExpMacroAssembler::LATIN1,
                6
            )
        );
        let mut foo_chars: [u16; 3] = [b'f' as u16, b'o' as u16, b'o' as u16];
        Vector::<u16>::with_data(foo_chars.p().cast(), 3);
        let mut fail = Label::new();
        let mut backtrack = Label::new();
        m.write_current_position_to_register(TestBodyRegisters::Out1 as i32, 0); // Output: [0]
        m.push_register(TestBodyRegisters::Out1 as i32, StackCheckFlag::NoStackLimitCheck);
        m.push_backtrack(backtrack.p());
        m.write_stack_pointer_to_register(TestBodyRegisters::Sp as i32);
        // Fill stack and registers
        m.advance_current_position(2);
        m.write_current_position_to_register(TestBodyRegisters::Out1 as i32, 0);
        m.push_register(TestBodyRegisters::Out1 as i32, StackCheckFlag::NoStackLimitCheck);
        m.push_backtrack(fail.p());
        // Drop backtrack stack frames.
        m.read_stack_pointer_from_register(TestBodyRegisters::Sp as i32);
        // And take the first backtrack (to &backtrack)
        m.backtrack();
        m.push_current_position();
        m.advance_current_position(2);
        m.pop_current_position();
        m.bind_jump_target(backtrack.p());
        m.pop_register(TestBodyRegisters::Out1 as i32);
        m.read_current_position_from_register(TestBodyRegisters::Out1 as i32);
        m.advance_current_position(3);
        m.write_current_position_to_register(TestBodyRegisters::Out2 as i32, 0); // [0,3]
        let mut loop_ = Label::new();
        m.set_register(TestBodyRegisters::LoopCnt as i32, 0); // loop counter
        m.bind(loop_.p());
        m.advance_register(TestBodyRegisters::LoopCnt as i32, 1);
        m.advance_current_position(1);
        m.if_register_lt(TestBodyRegisters::LoopCnt as i32, 3, loop_.p());
        m.write_current_position_to_register(TestBodyRegisters::Out3 as i32, 0); // [0,3,6]
        let mut loop2 = Label::new();
        m.set_register(TestBodyRegisters::LoopCnt as i32, 2); // loop counter
        m.bind(loop2.p());
        m.advance_register(TestBodyRegisters::LoopCnt as i32, -1);
        m.advance_current_position(1);
        m.if_register_ge(TestBodyRegisters::LoopCnt as i32, 0, loop2.p());
        m.write_current_position_to_register(TestBodyRegisters::Out4 as i32, 0); // [0,3,6,9]
        let mut loop3 = Label::new();
        let mut exit_loop3 = Label::new();
        m.push_register(TestBodyRegisters::Out4 as i32, StackCheckFlag::NoStackLimitCheck);
        m.push_register(TestBodyRegisters::Out4 as i32, StackCheckFlag::NoStackLimitCheck);
        m.read_current_position_from_register(TestBodyRegisters::Out3 as i32);
        m.bind(loop3.p());
        m.advance_current_position(1);
        m.check_fixed_length_loop(exit_loop3.p());
        m.go_to(loop3.p());
        m.bind(exit_loop3.p());
        m.pop_current_position();
        m.write_current_position_to_register(TestBodyRegisters::Out5 as i32, 0); // [0,3,6,9,9,-1]
        m.succeed();
        m.bind_jump_target(fail.p());
        m.fail();
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<12>(Ptr::new(rt::literal(b"<loop test>\0")), AllocationType::Young),
        );
        let code_object = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(
            m.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let code = trusted_cast::<Code, Object, _, DirectHandle<Code>>(code_object);
        let regexp = create_js_regexp(source, code, false);
        // String long enough for test (content doesn't matter).
        let input = <DirectHandle<String>>::from_handle(
            factory
                .new_string_from_static_chars::<16>(Ptr::new(rt::literal(b"foofoofoofoofoo\0")), AllocationType::Young),
        );
        let seq_input = cast::<SeqOneByteString, String, _, DirectHandle<SeqOneByteString>>(input);
        let start_adr = seq_input.get_chars_address();
        rt::local!(output, [i32; 6]);
        let result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(input.length() as usize),
            output.cast(),
        );
        check_eq!(result);
        check_eq!(0, output[0], c"0 == output[0]");
        check_eq!(3, output[1], c"3 == output[1]");
        check_eq!(6, output[2], c"6 == output[2]");
        check_eq!(9, output[3], c"9 == output[3]");
        check_eq!(9, output[4], c"9 == output[4]");
        check_eq!(-1, output[5], c"-1 == output[5]");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_REGISTERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_registers_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_REGISTERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"MacroAssemblerNativeRegisters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1207)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1207), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1207), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestMacroAssemblerNativeRegistersTest>(TestFactoryImpl::<RegExpTestMacroAssemblerNativeRegistersTest>::new_regexp_test_macro_assembler_native_registers_test())).0).release().cast())
    };
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestBodyRegisters {
    Out1,
    Out2,
    Out3,
    Out4,
    Out5,
    Out6,
    Sp,
    LoopCnt,
}

impl RegExpTestMacroAssemblerNativeRegistersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_REGISTERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeRegistersTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestMacroAssemblerNativeRegistersTest),
    pub delete: unsafe fn(*mut RegExpTestMacroAssemblerNativeRegistersTest),
    pub set_up: unsafe fn(*mut RegExpTestMacroAssemblerNativeRegistersTest),
    pub tear_down: unsafe fn(*mut RegExpTestMacroAssemblerNativeRegistersTest),
    pub test_body: unsafe fn(*mut RegExpTestMacroAssemblerNativeRegistersTest),
    pub setup: unsafe fn(*mut RegExpTestMacroAssemblerNativeRegistersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_REGISTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestMacroAssemblerNativeRegistersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestMacroAssemblerNativeRegistersTestVtable {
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
pub struct RegExpTestMacroAssemblerStackOverflowTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestMacroAssemblerStackOverflowTest, base: InternalTestWithIsolate);

impl RegExpTestMacroAssemblerStackOverflowTest {
    pub unsafe fn test_body(&self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        rt::object!(
            m = RegExpMacroAssemblerX64::construct(
                TestWithIsolate::i_isolate(self),
                zone,
                RegExpMacroAssembler::LATIN1,
                0
            )
        );
        let mut loop_ = Label::new();
        m.bind(loop_.p());
        m.push_backtrack(loop_.p());
        m.go_to(loop_.p());
        let source = <DirectHandle<String>>::from_handle(factory.new_string_from_static_chars::<22>(
            Ptr::new(rt::literal(b"<stack overflow test>\0")),
            AllocationType::Young,
        ));
        let code_object = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(
            m.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let code = trusted_cast::<Code, Object, _, DirectHandle<Code>>(code_object);
        let regexp = create_js_regexp(source, code, false);
        // String long enough for test (content doesn't matter).
        let input = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"dummy\0")), AllocationType::Young),
        );
        let seq_input = cast::<SeqOneByteString, String, _, DirectHandle<SeqOneByteString>>(input);
        let start_adr = seq_input.get_chars_address();
        let result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(input.length() as usize),
            Ptr::null(),
        );
        let _cmp = matches!(result, NativeRegExpMacroAssemblerResult::EXCEPTION);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::EXCEPTION == result");
        check!(self.isolate().has_exception(), c"isolate()->has_exception()");
        self.isolate().clear_exception();
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_STACK_OVERFLOW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_stack_overflow_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_STACK_OVERFLOW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"MacroAssemblerStackOverflow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1309)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1309), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1309), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestMacroAssemblerStackOverflowTest>(TestFactoryImpl::<RegExpTestMacroAssemblerStackOverflowTest>::new_regexp_test_macro_assembler_stack_overflow_test())).0).release().cast())
    };
}

impl RegExpTestMacroAssemblerStackOverflowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_MACRO_ASSEMBLER_STACK_OVERFLOW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerStackOverflowTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestMacroAssemblerStackOverflowTest),
    pub delete: unsafe fn(*mut RegExpTestMacroAssemblerStackOverflowTest),
    pub set_up: unsafe fn(*mut RegExpTestMacroAssemblerStackOverflowTest),
    pub tear_down: unsafe fn(*mut RegExpTestMacroAssemblerStackOverflowTest),
    pub test_body: unsafe fn(*mut RegExpTestMacroAssemblerStackOverflowTest),
    pub setup: unsafe fn(*mut RegExpTestMacroAssemblerStackOverflowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_STACK_OVERFLOW_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestMacroAssemblerStackOverflowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestMacroAssemblerStackOverflowTestVtable {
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
pub struct RegExpTestMacroAssemblerNativeLotsOfRegistersTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestMacroAssemblerNativeLotsOfRegistersTest, base: InternalTestWithIsolate);

impl RegExpTestMacroAssemblerNativeLotsOfRegistersTest {
    pub unsafe fn test_body(&self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        rt::object!(
            m = RegExpMacroAssemblerX64::construct(
                TestWithIsolate::i_isolate(self),
                zone,
                RegExpMacroAssembler::LATIN1,
                2
            )
        );
        // At least 2048, to ensure the allocated space for registers
        // span one full page.
        let large_number: i32 = 8000;
        m.write_current_position_to_register(large_number, 42);
        m.write_current_position_to_register(0, 0);
        m.write_current_position_to_register(1, 1);
        let mut done = Label::new();
        m.check_not_back_reference(0, false, done.p()); // Performs a system-stack push.
        m.bind(done.p());
        m.push_register(large_number, StackCheckFlag::NoStackLimitCheck);
        m.pop_register(1);
        m.succeed();
        let source = <DirectHandle<String>>::from_handle(factory.new_string_from_static_chars::<27>(
            Ptr::new(rt::literal(b"<huge register space test>\0")),
            AllocationType::Young,
        ));
        let code_object = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(
            m.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let code = trusted_cast::<Code, Object, _, DirectHandle<Code>>(code_object);
        let regexp = create_js_regexp(source, code, false);
        // String long enough for test (content doesn't matter).
        let input = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<12>(Ptr::new(rt::literal(b"sample text\0")), AllocationType::Young),
        );
        let seq_input = cast::<SeqOneByteString, String, _, DirectHandle<SeqOneByteString>>(input);
        let start_adr = seq_input.get_chars_address();
        let mut captures = rt::room!([i32; 2]);
        let result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(input.length() as usize),
            captures.p().cast(),
        );
        check_eq!(result);
        check_eq!(0, captures[0], c"0 == captures[0]");
        check_eq!(42, captures[1], c"42 == captures[1]");
        self.isolate().clear_exception();
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_LOTS_OF_REGISTERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_lots_of_registers_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_LOTS_OF_REGISTERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"MacroAssemblerNativeLotsOfRegisters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1342)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1342), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1342), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestMacroAssemblerNativeLotsOfRegistersTest>(TestFactoryImpl::<RegExpTestMacroAssemblerNativeLotsOfRegistersTest>::new_regexp_test_macro_assembler_native_lots_of_registers_test())).0).release().cast())
    };
}

impl RegExpTestMacroAssemblerNativeLotsOfRegistersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_LOTS_OF_REGISTERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeLotsOfRegistersTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestMacroAssemblerNativeLotsOfRegistersTest),
    pub delete: unsafe fn(*mut RegExpTestMacroAssemblerNativeLotsOfRegistersTest),
    pub set_up: unsafe fn(*mut RegExpTestMacroAssemblerNativeLotsOfRegistersTest),
    pub tear_down: unsafe fn(*mut RegExpTestMacroAssemblerNativeLotsOfRegistersTest),
    pub test_body: unsafe fn(*mut RegExpTestMacroAssemblerNativeLotsOfRegistersTest),
    pub setup: unsafe fn(*mut RegExpTestMacroAssemblerNativeLotsOfRegistersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_LOTS_OF_REGISTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestMacroAssemblerNativeLotsOfRegistersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestMacroAssemblerNativeLotsOfRegistersTestVtable {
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
pub struct RegExpTestMacroAssemblerTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestMacroAssemblerTest, base: InternalTestWithIsolate);

impl RegExpTestMacroAssemblerTest {
    pub unsafe fn test_body(&self) {
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        rt::object!(
            m = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        // ^f(o)o.
        let mut start = Label::new();
        let mut fail = Label::new();
        let mut backtrack = Label::new();
        m.set_register(4, 42);
        m.push_register(4, StackCheckFlag::NoStackLimitCheck);
        m.advance_register(4, 42);
        m.go_to(start.p());
        m.fail();
        m.bind(start.p());
        m.push_backtrack(fail.p());
        m.check_not_at_start(0, Ptr::null());
        m.load_current_character(0, Ptr::null(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.check_not_character(b'f' as u32, Ptr::null());
        m.load_current_character(1, Ptr::null(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.check_not_character(b'o' as u32, Ptr::null());
        m.load_current_character(2, Ptr::null(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
        m.check_not_character(b'o' as u32, Ptr::null());
        m.write_current_position_to_register(0, 0);
        m.write_current_position_to_register(1, 3);
        m.write_current_position_to_register(2, 1);
        m.write_current_position_to_register(3, 2);
        m.advance_current_position(3);
        m.push_backtrack(backtrack.p());
        m.succeed();
        m.bind_jump_target(backtrack.p());
        m.clear_registers(2, 3);
        m.backtrack();
        m.bind_jump_target(fail.p());
        m.pop_register(0);
        m.fail();
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(handles::HandleScope::new(TestWithIsolate::i_isolate(self)));
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<7>(Ptr::new(rt::literal(b"^f(o)o\0")), AllocationType::Young),
        );
        let array = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            m.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        rt::local!(captures, [i32; 5]);
        rt::memset_inline(captures.cast::<rt::c_void>(), 0i32, rt::len(captures) * size_of::<i32>());
        let f1_16 = <DirectHandle<String>>::from_handle(
            factory
                .new_string_from_two_byte(Vector::with_data(TEST_BODY_STR1.p().cast(), 6), AllocationType::Young)
                .to_handle_checked(),
        );
        let mut array_unhandlified = array.deref();
        let mut subject_unhandlified = f1_16.deref();
        let _cmp = matches!(
            IrregexpInterpreter::match_internal(
                self.isolate(),
                array_unhandlified.p(),
                subject_unhandlified.p(),
                captures.cast(),
                5,
                5,
                0,
                RegExpCallOrigin::FromRuntime,
                JSRegExp::NO_BACKTRACK_LIMIT
            ),
            IrregexpInterpreterResult::SUCCESS
        );
        rt::check!(_cmp, v8_fatal, c"regexp::IrregexpInterpreter::SUCCESS == regexp::IrregexpInterpreter::MatchInternal( isolate(), &array_unhandlified, &subject_unhandlified, captures, 5, 5, 0, RegExp::CallOrigin::kFromRuntime, JSRegExp::kNoBacktrackLimit)");
        check_eq!(0, captures[0], c"0 == captures[0]");
        check_eq!(3, captures[1], c"3 == captures[1]");
        check_eq!(1, captures[2], c"1 == captures[2]");
        check_eq!(2, captures[3], c"2 == captures[3]");
        check_eq!(84, captures[4], c"84 == captures[4]");
        let f2_16 = <DirectHandle<String>>::from_handle(
            factory
                .new_string_from_two_byte(Vector::with_data(TEST_BODY_STR2.p().cast(), 6), AllocationType::Young)
                .to_handle_checked(),
        );
        let mut array_unhandlified = array.deref();
        let mut subject_unhandlified = f2_16.deref();
        rt::memset_inline(captures.cast::<rt::c_void>(), 0i32, rt::len(captures) * size_of::<i32>());
        let _cmp = matches!(
            IrregexpInterpreter::match_internal(
                self.isolate(),
                array_unhandlified.p(),
                subject_unhandlified.p(),
                captures.cast(),
                5,
                5,
                0,
                RegExpCallOrigin::FromRuntime,
                JSRegExp::NO_BACKTRACK_LIMIT
            ),
            IrregexpInterpreterResult::FAILURE
        );
        rt::check!(_cmp, v8_fatal, c"regexp::IrregexpInterpreter::FAILURE == regexp::IrregexpInterpreter::MatchInternal( isolate(), &array_unhandlified, &subject_unhandlified, captures, 5, 5, 0, RegExp::CallOrigin::kFromRuntime, JSRegExp::kNoBacktrackLimit)");
        // Failed matches don't alter output registers.
        check_eq!(0, captures[0], c"0 == captures[0]");
        check_eq!(0, captures[1], c"0 == captures[1]");
        check_eq!(0, captures[2], c"0 == captures[2]");
        check_eq!(0, captures[3], c"0 == captures[3]");
        check_eq!(0, captures[4], c"0 == captures[4]");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MacroAssembler".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1388,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                1388,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                1388,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRegExpTestMacroAssemblerTest>(
                    TestFactoryImpl::<RegExpTestMacroAssemblerTest>::new_regexp_test_macro_assembler_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static TEST_BODY_STR1: rt::Const<[u16; 6]> =
    rt::Const::new([b'f' as u16, b'o' as u16, b'o' as u16, b'b' as u16, b'a' as u16, b'r' as u16]);

pub static TEST_BODY_STR2: rt::Const<[u16; 6]> =
    rt::Const::new([b'b' as u16, b'a' as u16, b'r' as u16, b'f' as u16, b'o' as u16, b'o' as u16]);

impl RegExpTestMacroAssemblerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REGEXP_TEST_MACRO_ASSEMBLER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestMacroAssemblerTest),
    pub delete: unsafe fn(*mut RegExpTestMacroAssemblerTest),
    pub set_up: unsafe fn(*mut RegExpTestMacroAssemblerTest),
    pub tear_down: unsafe fn(*mut RegExpTestMacroAssemblerTest),
    pub test_body: unsafe fn(*mut RegExpTestMacroAssemblerTest),
    pub setup: unsafe fn(*mut RegExpTestMacroAssemblerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_TEST_VTABLE: rt::Const<(rt::VTable<RegExpTestMacroAssemblerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpTestMacroAssemblerTestVtable {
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

pub unsafe fn canonicalize_non_unicode_for_test(c: i32) -> i32 {
    rt::local!(upper, UnicodeString);
    construct_from_i32(upper.raw(), c);
    let _upper = rt::guard(upper);
    to_upper(upper.raw(), get_root());
    if upper.length() != 1 {
        return c;
    }
    let result = upper.char_at(0) as i32;
    if c >= 128 && result < 128 { c } else { result }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestNonUnicodeCaseEquivalenceTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestNonUnicodeCaseEquivalenceTest, base: InternalTestWithIsolate);

impl RegExpTestNonUnicodeCaseEquivalenceTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<i32, allocator<i32>>, canonical = vector::<i32, allocator<i32>>::with_n(0x10000));
        rt::scoped!(VectorI32Vector, classes = VectorI32Vector::with_n(0x10000));
        let mut c: i32 = 0;
        while c <= 0xffff {
            *canonical.index_mut(c as usize).m() = canonicalize_non_unicode_for_test(c);
            classes.index_mut(*canonical.index_mut(c as usize) as usize).push_back_copy(c);
            c = c.wrapping_add(1);
        }
        rt::scoped!(vector<i32, allocator<i32>>, canonical_to_key = vector::<i32, allocator<i32>>::with_n_and_value_2(0x10000, Ptr::to(&mut -1)));
        rt::scoped!(vector<i32, allocator<i32>>, key_to_canonical = vector::<i32, allocator<i32>>::with_n_and_value_2(0x10000, Ptr::to(&mut -1)));
        let mut c: i32 = 0;
        while c <= 0xffff {
            {
                let key = CaseFolding::equivalence_key(c, CaseFoldingMode::NonUnicode);
                {
                    rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"key".p(), c"0".p(), key.p(), Ptr::to(&mut 0)));
                    if !gtest_ar.to_bool() {
                        {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                                    1503,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                        return;
                    }
                }
                {
                    rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"key".p(), c"0xffff".p(), key.p(), Ptr::to(&mut 0xffff)));
                    if !gtest_ar.to_bool() {
                        {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                                    1504,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                        return;
                    }
                }
                if *canonical_to_key.index_mut(*canonical.index_mut(c as usize) as usize) == -1 {
                    *canonical_to_key.index_mut(*canonical.index_mut(c as usize) as usize).m() = key;
                }
                if *key_to_canonical.index_mut(key as usize) == -1 {
                    *key_to_canonical.index_mut(key as usize).m() = *canonical.index_mut(c as usize);
                }
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"canonical_to_key[canonical[c]]".p(), c"key".p(), canonical_to_key.index_mut(*canonical.index_mut(c as usize) as usize), key.p()));
                    if !gtest_ar.to_bool() {
                        {
                            rt::object!(t = Message::construct());
                            let a = t.shl(c);
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                                    1509,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(a);
                        }
                        return;
                    }
                }
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"key_to_canonical[key]".p(), c"canonical[c]".p(), key_to_canonical.index_mut(key as usize), canonical.index_mut(c as usize)));
                    if !gtest_ar.to_bool() {
                        {
                            rt::object!(t = Message::construct());
                            let a = t.shl(c);
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                                    1510,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(a);
                        }
                        return;
                    }
                }
                rt::local!(expected, UnicodeSet);
                construct_4(expected.raw());
                let _expected = rt::guard(expected);
                let range = classes.index_mut(*canonical.index_mut(c as usize) as usize);
                for member in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    add(expected.raw(), member);
                }
                rt::local!(actual, UnicodeSet);
                construct_with_start(actual.raw(), c, c);
                let _actual = rt::guard(actual);
                CaseFolding::close_over(actual, CaseFoldingMode::NonUnicode);
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(eq_unicode_set(expected.raw(), actual.raw())),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    {
                        rt::object!(t = Message::construct());
                        let a = t.shl(c);
                        let a_2 = string_view::of(c"../../test/unittests/regexp/regexp-unittest.cc");
                        rt::object!(
                            string,
                            t_2 = get_bool_assertion_failure_message(
                                gtest_are_.assertion_result.p(),
                                c"expected == actual".p(),
                                c"false".p(),
                                c"true".p()
                            )
                        );
                        rt::object!(
                            t_3 = AssertHelper::construct_string_view(
                                TestPartResultType::FatalFailure,
                                a_2,
                                1516,
                                t_2.to_basic_string_view()
                            )
                        );
                        t_3.assign(a);
                    }
                    return;
                }
            }
            c = c.wrapping_add(1);
        }
    }
}

pub static REGEXP_TEST_NON_UNICODE_CASE_EQUIVALENCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_non_unicode_case_equivalence_test_test_info() {
    *REGEXP_TEST_NON_UNICODE_CASE_EQUIVALENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"NonUnicodeCaseEquivalence".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1490)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1490), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1490), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestNonUnicodeCaseEquivalenceTest>(TestFactoryImpl::<RegExpTestNonUnicodeCaseEquivalenceTest>::new_regexp_test_non_unicode_case_equivalence_test())).0).release().cast())
    };
}

impl RegExpTestNonUnicodeCaseEquivalenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_NON_UNICODE_CASE_EQUIVALENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestNonUnicodeCaseEquivalenceTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestNonUnicodeCaseEquivalenceTest),
    pub delete: unsafe fn(*mut RegExpTestNonUnicodeCaseEquivalenceTest),
    pub set_up: unsafe fn(*mut RegExpTestNonUnicodeCaseEquivalenceTest),
    pub tear_down: unsafe fn(*mut RegExpTestNonUnicodeCaseEquivalenceTest),
    pub test_body: unsafe fn(*mut RegExpTestNonUnicodeCaseEquivalenceTest),
    pub setup: unsafe fn(*mut RegExpTestNonUnicodeCaseEquivalenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_NON_UNICODE_CASE_EQUIVALENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestNonUnicodeCaseEquivalenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestNonUnicodeCaseEquivalenceTestVtable {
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
pub struct RegExpTestSupplementaryCaseEquivalentsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestSupplementaryCaseEquivalentsTest, base: InternalTestWithIsolate);

impl RegExpTestSupplementaryCaseEquivalentsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(expected, UnicodeSet);
        construct_4(expected.raw());
        let _expected = rt::guard(expected);
        let mut c: i32 = 0;
        while c <= 0xffff {
            {
                rt::local!(closure, UnicodeSet);
                construct_with_start(closure.raw(), c, c);
                let _closure = rt::guard(closure);
                close_over(closure.raw(), USET_SIMPLE_CASE_INSENSITIVE as i32);
                let has_supplementary = closure.contains_some(0x10000, 0x10ffff) != 0;
                if has_supplementary {
                    add(expected.raw(), c);
                }
                let actual = CaseFolding::has_supplementary_equivalents(c as u16);
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"has_supplementary".p(), c"actual".p(), has_supplementary.p(), actual.p()));
                    if !gtest_ar.to_bool() {
                        {
                            rt::object!(t = Message::construct());
                            let a = t.shl(c);
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                                    1530,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(a);
                        }
                        return;
                    }
                }
                // Non-unicode closure must never yield supplementary code points.
                rt::local!(non_unicode, UnicodeSet);
                construct_with_start(non_unicode.raw(), c, c);
                let _non_unicode = rt::guard(non_unicode);
                CaseFolding::close_over(non_unicode, CaseFoldingMode::NonUnicode);
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_i8(non_unicode.contains_some(0x10000, 0x10ffff)),
                        expected_result: false
                    }
                );
                if !gtest_are_.to_bool() {
                    {
                        rt::object!(t = Message::construct());
                        let a = t.shl(c);
                        let a_2 = string_view::of(c"../../test/unittests/regexp/regexp-unittest.cc");
                        rt::object!(
                            string,
                            t_2 = get_bool_assertion_failure_message(
                                gtest_are_.assertion_result.p(),
                                c"non_unicode.containsSome(0x10000, 0x10ffff)".p(),
                                c"true".p(),
                                c"false".p()
                            )
                        );
                        rt::object!(
                            t_3 = AssertHelper::construct_string_view(
                                TestPartResultType::FatalFailure,
                                a_2,
                                1535,
                                t_2.to_basic_string_view()
                            )
                        );
                        t_3.assign(a);
                    }
                    return;
                }
            }
            c = c.wrapping_add(1);
        }
        // U+1DF95 LATIN SMALL LIGATURE LONG S WITH DESCENDER S (Unicode 18)
        // case-folds to U+00DF LATIN SMALL LETTER SHARP S.
        if u_fold_case_78(0x1df95, 0) == 0xdf {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_i8(contains(expected.raw(), 0xdf)),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/regexp/regexp-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"expected.contains(0xdf)".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            1540,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_i8(contains(expected.raw(), 0x1e9e)),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/regexp/regexp-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"expected.contains(0x1e9e)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        1541,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
    }
}

pub static REGEXP_TEST_SUPPLEMENTARY_CASE_EQUIVALENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_supplementary_case_equivalents_test_test_info() {
    *REGEXP_TEST_SUPPLEMENTARY_CASE_EQUIVALENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"SupplementaryCaseEquivalents".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1520)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1520), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1520), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestSupplementaryCaseEquivalentsTest>(TestFactoryImpl::<RegExpTestSupplementaryCaseEquivalentsTest>::new_regexp_test_supplementary_case_equivalents_test())).0).release().cast())
    };
}

impl RegExpTestSupplementaryCaseEquivalentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_SUPPLEMENTARY_CASE_EQUIVALENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestSupplementaryCaseEquivalentsTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestSupplementaryCaseEquivalentsTest),
    pub delete: unsafe fn(*mut RegExpTestSupplementaryCaseEquivalentsTest),
    pub set_up: unsafe fn(*mut RegExpTestSupplementaryCaseEquivalentsTest),
    pub tear_down: unsafe fn(*mut RegExpTestSupplementaryCaseEquivalentsTest),
    pub test_body: unsafe fn(*mut RegExpTestSupplementaryCaseEquivalentsTest),
    pub setup: unsafe fn(*mut RegExpTestSupplementaryCaseEquivalentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_SUPPLEMENTARY_CASE_EQUIVALENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestSupplementaryCaseEquivalentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestSupplementaryCaseEquivalentsTestVtable {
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
pub struct RegExpTestCaseClosureMixedSetsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestCaseClosureMixedSetsTest, base: InternalTestWithIsolate);

impl RegExpTestCaseClosureMixedSetsTest {
    pub unsafe fn test_body(&self) {
        let mut t = rt::room!([CaseFoldingMode; 2]);
        *t.p().cast::<CaseFoldingMode>().m() = CaseFoldingMode::NonUnicode;
        *t.p().cast::<CaseFoldingMode>().add(1).m() = CaseFoldingMode::Unicode;
        let range = initializer_list::<CaseFoldingMode>::of(t.p().raw());
        for mode in rt::values(range.begin(), range.end()) {
            rt::local!(actual, UnicodeSet);
            construct_4(actual.raw());
            let _actual = rt::guard(actual);
            add(add(add(add_with_end(actual.raw(), b'a' as i32, b'c' as i32), b'k' as i32), 0x017f), 0x00df);
            rt::local!(expected, UnicodeSet);
            construct_copy_unicode_set(expected.raw(), actual.raw());
            let _expected = rt::guard(expected);
            add(add_with_end(expected.raw(), b'A' as i32, b'C' as i32), b'K' as i32);
            if matches!(mode, CaseFoldingMode::Unicode) {
                add(add(add(add(expected.raw(), b's' as i32), b'S' as i32), 0x212a), 0x1e9e);
                // Since Unicode 18, U+1DF95 case-folds to U+00DF.
                if u_fold_case_78(0x1df95, 0) == 0xdf {
                    add(expected.raw(), 0x1df95);
                }
                add(actual.raw(), 0x10400);
                add(add(expected.raw(), 0x10400), 0x10428);
            }
            CaseFolding::close_over(actual, mode);
            expect_true!(
                eq_unicode_set(expected.raw(), actual.raw()),
                c"../../test/unittests/regexp/regexp-unittest.cc",
                c"expected == actual",
                1564
            );
            CaseFolding::close_over(actual, mode);
            expect_true_2!(
                eq_unicode_set(expected.raw(), actual.raw()),
                c"../../test/unittests/regexp/regexp-unittest.cc",
                c"expected == actual",
                1566
            );
        }
    }
}

pub static REGEXP_TEST_CASE_CLOSURE_MIXED_SETS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_case_closure_mixed_sets_test_test_info() {
    *REGEXP_TEST_CASE_CLOSURE_MIXED_SETS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CaseClosureMixedSets".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1546,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                1546,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                1546,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRegExpTestCaseClosureMixedSetsTest>(
                    TestFactoryImpl::<RegExpTestCaseClosureMixedSetsTest>::new_regexp_test_case_closure_mixed_sets_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RegExpTestCaseClosureMixedSetsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REGEXP_TEST_CASE_CLOSURE_MIXED_SETS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestCaseClosureMixedSetsTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestCaseClosureMixedSetsTest),
    pub delete: unsafe fn(*mut RegExpTestCaseClosureMixedSetsTest),
    pub set_up: unsafe fn(*mut RegExpTestCaseClosureMixedSetsTest),
    pub tear_down: unsafe fn(*mut RegExpTestCaseClosureMixedSetsTest),
    pub test_body: unsafe fn(*mut RegExpTestCaseClosureMixedSetsTest),
    pub setup: unsafe fn(*mut RegExpTestCaseClosureMixedSetsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_CASE_CLOSURE_MIXED_SETS_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestCaseClosureMixedSetsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestCaseClosureMixedSetsTestVtable {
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

pub unsafe fn test_range_case_independence(
    isolate: Ptr<Isolate>,
    input: CharacterRange,
    expected: Vector<CharacterRange>,
) {
    rt::object!(
        zone = Zone::construct(
            v8_isolate::Isolate::get_current().cast::<Isolate>().allocator(),
            c"TestRangeCaseIndependence".p()
        )
    );
    let count = expected.length();
    let list = zone.make(ZoneList::<CharacterRange>::new(count, zone));
    (*list).add(input.p(), zone);
    CharacterRange::add_case_equivalents(isolate, zone, list, false);
    list.remove(0); // Remove the input before checking results.
    check_eq!(count, list.length(), c"count == list->length()");
    for i in 0..list.length() {
        check_eq!(expected.index(i as usize).from(), list.at(i).from(), c"expected[i].from() == list->at(i).from()");
        check_eq!(expected.index(i as usize).to(), list.at(i).to(), c"expected[i].to() == list->at(i).to()");
    }
}

pub unsafe fn test_simple_range_case_independence(
    isolate: Ptr<Isolate>,
    input: CharacterRange,
    expected: CharacterRange,
) {
    let mut vector = array::<CharacterRange, 1>::new();
    *vector.index_mut(0).m() = expected;
    test_range_case_independence(isolate, input, Vector::from_array(vector.p()));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestCharacterRangeCaseIndependenceTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestCharacterRangeCaseIndependenceTest, base: InternalTestWithIsolate);

impl RegExpTestCharacterRangeCaseIndependenceTest {
    pub unsafe fn test_body(&self) {
        test_simple_range_case_independence(
            TestWithIsolate::i_isolate(self),
            CharacterRange::singleton(b'a' as u32),
            CharacterRange::singleton(b'A' as u32),
        );
        test_simple_range_case_independence(
            TestWithIsolate::i_isolate(self),
            CharacterRange::singleton(b'z' as u32),
            CharacterRange::singleton(b'Z' as u32),
        );
        test_simple_range_case_independence(
            TestWithIsolate::i_isolate(self),
            CharacterRange::range(b'c' as u32, b'f' as u32),
            CharacterRange::range(b'C' as u32, b'F' as u32),
        );
        test_simple_range_case_independence(
            TestWithIsolate::i_isolate(self),
            CharacterRange::range(b'a' as u32, b'b' as u32),
            CharacterRange::range(b'A' as u32, b'B' as u32),
        );
        test_simple_range_case_independence(
            TestWithIsolate::i_isolate(self),
            CharacterRange::range(b'y' as u32, b'z' as u32),
            CharacterRange::range(b'Y' as u32, b'Z' as u32),
        );
        test_simple_range_case_independence(
            TestWithIsolate::i_isolate(self),
            CharacterRange::range(b'C' as u32, b'F' as u32),
            CharacterRange::range(b'c' as u32, b'f' as u32),
        );
    }
}

pub static REGEXP_TEST_CHARACTER_RANGE_CASE_INDEPENDENCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_character_range_case_independence_test_test_info() {
    *REGEXP_TEST_CHARACTER_RANGE_CASE_INDEPENDENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"CharacterRangeCaseIndependence".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1692)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1692), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1692), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestCharacterRangeCaseIndependenceTest>(TestFactoryImpl::<RegExpTestCharacterRangeCaseIndependenceTest>::new_regexp_test_character_range_case_independence_test())).0).release().cast())
    };
}

impl RegExpTestCharacterRangeCaseIndependenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_CHARACTER_RANGE_CASE_INDEPENDENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestCharacterRangeCaseIndependenceTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestCharacterRangeCaseIndependenceTest),
    pub delete: unsafe fn(*mut RegExpTestCharacterRangeCaseIndependenceTest),
    pub set_up: unsafe fn(*mut RegExpTestCharacterRangeCaseIndependenceTest),
    pub tear_down: unsafe fn(*mut RegExpTestCharacterRangeCaseIndependenceTest),
    pub test_body: unsafe fn(*mut RegExpTestCharacterRangeCaseIndependenceTest),
    pub setup: unsafe fn(*mut RegExpTestCharacterRangeCaseIndependenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_CHARACTER_RANGE_CASE_INDEPENDENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestCharacterRangeCaseIndependenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestCharacterRangeCaseIndependenceTestVtable {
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

pub unsafe fn in_class(c: u32, ranges: Ptr<SmallVector<CharacterRange, 8>>) -> bool {
    if ranges.is_null() {
        return false;
    }
    for i in 0..ranges.size() {
        let range = *ranges.at(i);
        if range.from() <= c && c <= range.to() {
            return true;
        }
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestUnicodeRangeSplitterTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestUnicodeRangeSplitterTest, base: InternalTestWithIsolate);

impl RegExpTestUnicodeRangeSplitterTest {
    pub unsafe fn test_body(&self) {
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        let base = zone.make(ZoneList::<CharacterRange>::new(1, zone));
        (*base).add(Ptr::to(&mut CharacterRange::everything()), zone);
        rt::object!(splitter = UnicodeRangeSplitter::construct(base));
        // BMP
        for c in 0..0xD800u32 {
            check!(in_class(c, splitter.bmp()), c"InClass(c, splitter.bmp())");
            check!(!in_class(c, splitter.lead_surrogates()), c"!InClass(c, splitter.lead_surrogates())");
            check!(!in_class(c, splitter.trail_surrogates()), c"!InClass(c, splitter.trail_surrogates())");
            check!(!in_class(c, splitter.non_bmp()), c"!InClass(c, splitter.non_bmp())");
        }
        // Lead surrogates
        for c in 0xD800..0xDBFFu32 {
            check!(!in_class(c, splitter.bmp()), c"!InClass(c, splitter.bmp())");
            check!(in_class(c, splitter.lead_surrogates()), c"InClass(c, splitter.lead_surrogates())");
            check!(!in_class(c, splitter.trail_surrogates()), c"!InClass(c, splitter.trail_surrogates())");
            check!(!in_class(c, splitter.non_bmp()), c"!InClass(c, splitter.non_bmp())");
        }
        // Trail surrogates
        for c in 0xDC00..0xDFFFu32 {
            check!(!in_class(c, splitter.bmp()), c"!InClass(c, splitter.bmp())");
            check!(!in_class(c, splitter.lead_surrogates()), c"!InClass(c, splitter.lead_surrogates())");
            check!(in_class(c, splitter.trail_surrogates()), c"InClass(c, splitter.trail_surrogates())");
            check!(!in_class(c, splitter.non_bmp()), c"!InClass(c, splitter.non_bmp())");
        }
        // BMP
        for c in 0xE000..0xFFFFu32 {
            check!(in_class(c, splitter.bmp()), c"InClass(c, splitter.bmp())");
            check!(!in_class(c, splitter.lead_surrogates()), c"!InClass(c, splitter.lead_surrogates())");
            check!(!in_class(c, splitter.trail_surrogates()), c"!InClass(c, splitter.trail_surrogates())");
            check!(!in_class(c, splitter.non_bmp()), c"!InClass(c, splitter.non_bmp())");
        }
        // Non-BMP
        for c in 0x10000..0x10FFFFu32 {
            check!(!in_class(c, splitter.bmp()), c"!InClass(c, splitter.bmp())");
            check!(!in_class(c, splitter.lead_surrogates()), c"!InClass(c, splitter.lead_surrogates())");
            check!(!in_class(c, splitter.trail_surrogates()), c"!InClass(c, splitter.trail_surrogates())");
            check!(in_class(c, splitter.non_bmp()), c"InClass(c, splitter.non_bmp())");
        }
    }
}

pub static REGEXP_TEST_UNICODE_RANGE_SPLITTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_unicode_range_splitter_test_test_info() {
    *REGEXP_TEST_UNICODE_RANGE_SPLITTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"UnicodeRangeSplitter".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1748,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                1748,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                1748,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRegExpTestUnicodeRangeSplitterTest>(
                    TestFactoryImpl::<RegExpTestUnicodeRangeSplitterTest>::new_regexp_test_unicode_range_splitter_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RegExpTestUnicodeRangeSplitterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REGEXP_TEST_UNICODE_RANGE_SPLITTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestUnicodeRangeSplitterTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestUnicodeRangeSplitterTest),
    pub delete: unsafe fn(*mut RegExpTestUnicodeRangeSplitterTest),
    pub set_up: unsafe fn(*mut RegExpTestUnicodeRangeSplitterTest),
    pub tear_down: unsafe fn(*mut RegExpTestUnicodeRangeSplitterTest),
    pub test_body: unsafe fn(*mut RegExpTestUnicodeRangeSplitterTest),
    pub setup: unsafe fn(*mut RegExpTestUnicodeRangeSplitterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_UNICODE_RANGE_SPLITTER_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestUnicodeRangeSplitterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestUnicodeRangeSplitterTestVtable {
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
pub struct RegExpTestCanonicalizeCharacterSetsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestCanonicalizeCharacterSetsTest, base: InternalTestWithIsolate);

impl RegExpTestCanonicalizeCharacterSetsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        let list = zone.make(ZoneList::<CharacterRange>::new(4, zone));
        let set = CharacterSet::from_character_range(list);
        (*list).add(Ptr::to(&mut CharacterRange::range(10, 20)), zone);
        (*list).add(Ptr::to(&mut CharacterRange::range(30, 40)), zone);
        (*list).add(Ptr::to(&mut CharacterRange::range(50, 60)), zone);
        set.canonicalize();
        check_eq!(3, list.length(), c"3 == list->length()");
        check_eq_4!(10, list.at(0).from(), c"10 == list->at(0).from()");
        check_eq_4!(20, list.at(0).to(), c"20 == list->at(0).to()");
        check_eq_4!(30, list.at(1).from(), c"30 == list->at(1).from()");
        check_eq_4!(40, list.at(1).to(), c"40 == list->at(1).to()");
        check_eq_4!(50, list.at(2).from(), c"50 == list->at(2).from()");
        check_eq_4!(60, list.at(2).to(), c"60 == list->at(2).to()");
        list.rewind(0);
        (*list).add(Ptr::to(&mut CharacterRange::range(10, 20)), zone);
        (*list).add(Ptr::to(&mut CharacterRange::range(50, 60)), zone);
        (*list).add(Ptr::to(&mut CharacterRange::range(30, 40)), zone);
        set.canonicalize();
        check_eq!(3, list.length(), c"3 == list->length()");
        check_eq_4!(10, list.at(0).from(), c"10 == list->at(0).from()");
        check_eq_4!(20, list.at(0).to(), c"20 == list->at(0).to()");
        check_eq_4!(30, list.at(1).from(), c"30 == list->at(1).from()");
        check_eq_4!(40, list.at(1).to(), c"40 == list->at(1).to()");
        check_eq_4!(50, list.at(2).from(), c"50 == list->at(2).from()");
        check_eq_4!(60, list.at(2).to(), c"60 == list->at(2).to()");
        list.rewind(0);
        (*list).add(Ptr::to(&mut CharacterRange::range(30, 40)), zone);
        (*list).add(Ptr::to(&mut CharacterRange::range(10, 20)), zone);
        (*list).add(Ptr::to(&mut CharacterRange::range(25, 25)), zone);
        (*list).add(Ptr::to(&mut CharacterRange::range(100, 100)), zone);
        (*list).add(Ptr::to(&mut CharacterRange::range(1, 1)), zone);
        set.canonicalize();
        check_eq!(5, list.length(), c"5 == list->length()");
        check_eq_4!(1, list.at(0).from(), c"1 == list->at(0).from()");
        check_eq_4!(1, list.at(0).to(), c"1 == list->at(0).to()");
        check_eq_4!(10, list.at(1).from(), c"10 == list->at(1).from()");
        check_eq_4!(20, list.at(1).to(), c"20 == list->at(1).to()");
        check_eq_4!(25, list.at(2).from(), c"25 == list->at(2).from()");
        check_eq_4!(25, list.at(2).to(), c"25 == list->at(2).to()");
        check_eq_4!(30, list.at(3).from(), c"30 == list->at(3).from()");
        check_eq_4!(40, list.at(3).to(), c"40 == list->at(3).to()");
        check_eq_4!(100, list.at(4).from(), c"100 == list->at(4).from()");
        check_eq_4!(100, list.at(4).to(), c"100 == list->at(4).to()");
        list.rewind(0);
        (*list).add(Ptr::to(&mut CharacterRange::range(10, 19)), zone);
        (*list).add(Ptr::to(&mut CharacterRange::range(21, 30)), zone);
        (*list).add(Ptr::to(&mut CharacterRange::range(20, 20)), zone);
        set.canonicalize();
        check_eq!(1, list.length(), c"1 == list->length()");
        check_eq_4!(10, list.at(0).from(), c"10 == list->at(0).from()");
        check_eq_4!(30, list.at(0).to(), c"30 == list->at(0).to()");
    }
}

pub static REGEXP_TEST_CANONICALIZE_CHARACTER_SETS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_canonicalize_character_sets_test_test_info() {
    *REGEXP_TEST_CANONICALIZE_CHARACTER_SETS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"CanonicalizeCharacterSets".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1791)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1791), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1791), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestCanonicalizeCharacterSetsTest>(TestFactoryImpl::<RegExpTestCanonicalizeCharacterSetsTest>::new_regexp_test_canonicalize_character_sets_test())).0).release().cast())
    };
}

impl RegExpTestCanonicalizeCharacterSetsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_CANONICALIZE_CHARACTER_SETS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestCanonicalizeCharacterSetsTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestCanonicalizeCharacterSetsTest),
    pub delete: unsafe fn(*mut RegExpTestCanonicalizeCharacterSetsTest),
    pub set_up: unsafe fn(*mut RegExpTestCanonicalizeCharacterSetsTest),
    pub tear_down: unsafe fn(*mut RegExpTestCanonicalizeCharacterSetsTest),
    pub test_body: unsafe fn(*mut RegExpTestCanonicalizeCharacterSetsTest),
    pub setup: unsafe fn(*mut RegExpTestCanonicalizeCharacterSetsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_CANONICALIZE_CHARACTER_SETS_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestCanonicalizeCharacterSetsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestCanonicalizeCharacterSetsTestVtable {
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
pub struct RegExpTestCharacterRangeMergeTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestCharacterRangeMergeTest, base: InternalTestWithIsolate);

impl RegExpTestCharacterRangeMergeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        let mut l1 = ZoneList::<CharacterRange>::new(4, zone);
        let mut l2 = ZoneList::<CharacterRange>::new(4, zone);
        // Create all combinations of intersections of ranges, both singletons and
        // longer.

        let mut offset: i32 = 0;
        // The five kinds of singleton intersections:
        //     X
        //   Y      - outside before
        //    Y     - outside touching start
        //     Y    - overlap
        //      Y   - outside touching end
        //       Y  - outside after

        for i in 0..5i32 {
            l1.add(Ptr::to(&mut CharacterRange::singleton(offset.wrapping_add(2) as u32)), zone);
            l2.add(Ptr::to(&mut CharacterRange::singleton(offset.wrapping_add(i) as u32)), zone);
            offset = offset.wrapping_add(6);
        }
        // The seven kinds of singleton/non-singleton intersections:
        //    XXX
        //  Y        - outside before
        //   Y       - outside touching start
        //    Y      - inside touching start
        //     Y     - entirely inside
        //      Y    - inside touching end
        //       Y   - outside touching end
        //        Y  - disjoint after

        for i in 0..7i32 {
            l1.add(
                Ptr::to(&mut CharacterRange::range(offset.wrapping_add(2) as u32, offset.wrapping_add(4) as u32)),
                zone,
            );
            l2.add(Ptr::to(&mut CharacterRange::singleton(offset.wrapping_add(i) as u32)), zone);
            offset = offset.wrapping_add(8);
        }
        // The eleven kinds of non-singleton intersections:
        //
        //       XXXXXXXX
        // YYYY                  - outside before.
        //   YYYY                - outside touching start.
        //     YYYY              - overlapping start
        //       YYYY            - inside touching start
        //         YYYY          - entirely inside
        //           YYYY        - inside touching end
        //             YYYY      - overlapping end
        //               YYYY    - outside touching end
        //                 YYYY  - outside after
        //       YYYYYYYY        - identical
        //     YYYYYYYYYYYY      - containing entirely.

        for i in 0..9i32 {
            l1.add(
                Ptr::to(&mut CharacterRange::range(offset.wrapping_add(6) as u32, offset.wrapping_add(15) as u32)),
                zone,
            ); // Length 8.
            l2.add(
                Ptr::to(&mut CharacterRange::range(
                    offset.wrapping_add(2 * i) as u32,
                    offset.wrapping_add(2 * i).wrapping_add(3) as u32,
                )),
                zone,
            );
            offset = offset.wrapping_add(22);
        }
        l1.add(
            Ptr::to(&mut CharacterRange::range(offset.wrapping_add(6) as u32, offset.wrapping_add(15) as u32)),
            zone,
        );
        l2.add(
            Ptr::to(&mut CharacterRange::range(offset.wrapping_add(6) as u32, offset.wrapping_add(15) as u32)),
            zone,
        );
        offset = offset.wrapping_add(22);
        l1.add(
            Ptr::to(&mut CharacterRange::range(offset.wrapping_add(6) as u32, offset.wrapping_add(15) as u32)),
            zone,
        );
        l2.add(
            Ptr::to(&mut CharacterRange::range(offset.wrapping_add(4) as u32, offset.wrapping_add(17) as u32)),
            zone,
        );
        offset = offset.wrapping_add(22);
        // Different kinds of multi-range overlap:
        // XXXXXXXXXXXXXXXXXXXXXX         XXXXXXXXXXXXXXXXXXXXXX
        //   YYYY  Y  YYYY  Y  YYYY  Y  YYYY  Y  YYYY  Y  YYYY  Y

        l1.add(Ptr::to(&mut CharacterRange::range(offset as u32, offset.wrapping_add(21) as u32)), zone);
        l1.add(
            Ptr::to(&mut CharacterRange::range(offset.wrapping_add(31) as u32, offset.wrapping_add(52) as u32)),
            zone,
        );
        for _ in 0..6i32 {
            l2.add(
                Ptr::to(&mut CharacterRange::range(offset.wrapping_add(2) as u32, offset.wrapping_add(5) as u32)),
                zone,
            );
            l2.add(Ptr::to(&mut CharacterRange::singleton(offset.wrapping_add(8) as u32)), zone);
            offset = offset.wrapping_add(9);
        }
        check!(CharacterRange::is_canonical(l1.p()), c"regexp::CharacterRange::IsCanonical(&l1)");
        check!(CharacterRange::is_canonical(l2.p()), c"regexp::CharacterRange::IsCanonical(&l2)");
        ZoneList::<CharacterRange>::new(4, zone);
        ZoneList::<CharacterRange>::new(4, zone);
        ZoneList::<CharacterRange>::new(4, zone);
    }
}

pub static REGEXP_TEST_CHARACTER_RANGE_MERGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_character_range_merge_test_test_info() {
    *REGEXP_TEST_CHARACTER_RANGE_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CharacterRangeMerge".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1851,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                1851,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                1851,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRegExpTestCharacterRangeMergeTest>(
                    TestFactoryImpl::<RegExpTestCharacterRangeMergeTest>::new_regexp_test_character_range_merge_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RegExpTestCharacterRangeMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REGEXP_TEST_CHARACTER_RANGE_MERGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestCharacterRangeMergeTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestCharacterRangeMergeTest),
    pub delete: unsafe fn(*mut RegExpTestCharacterRangeMergeTest),
    pub set_up: unsafe fn(*mut RegExpTestCharacterRangeMergeTest),
    pub tear_down: unsafe fn(*mut RegExpTestCharacterRangeMergeTest),
    pub test_body: unsafe fn(*mut RegExpTestCharacterRangeMergeTest),
    pub setup: unsafe fn(*mut RegExpTestCharacterRangeMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_CHARACTER_RANGE_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestCharacterRangeMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestCharacterRangeMergeTestVtable {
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
pub struct RegExpTestGraphTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestGraphTest, base: InternalTestWithIsolate);

impl RegExpTestGraphTest {
    pub unsafe fn test_body(&self) { execute(c"\\b\\w+\\b".p(), false, true, true); }
}

pub static REGEXP_TEST_GRAPH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_graph_test_test_info() {
    *REGEXP_TEST_GRAPH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Graph".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1939,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                1939,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                1939,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRegExpTestGraphTest>(
                    TestFactoryImpl::<RegExpTestGraphTest>::new_regexp_test_graph_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RegExpTestGraphTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REGEXP_TEST_GRAPH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestGraphTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestGraphTest),
    pub delete: unsafe fn(*mut RegExpTestGraphTest),
    pub set_up: unsafe fn(*mut RegExpTestGraphTest),
    pub tear_down: unsafe fn(*mut RegExpTestGraphTest),
    pub test_body: unsafe fn(*mut RegExpTestGraphTest),
    pub setup: unsafe fn(*mut RegExpTestGraphTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_GRAPH_TEST_VTABLE: rt::Const<(rt::VTable<RegExpTestGraphTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpTestGraphTestVtable {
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
pub struct RegExpTestAssertionMergingToNodeTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestAssertionMergingToNodeTest, base: InternalTestWithIsolate);

impl RegExpTestAssertionMergingToNodeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        let count_all_nodes = |root: Ptr<Node>| -> i32 {
            rt::object!(visited = SetNodeAllocator_2::construct());
            rt::scoped!(
                vector<Ptr<Node>, allocator<Ptr<Node>>>,
                worklist = vector::from_initializer_list(initializer_list::of(&[root]))
            );
            while !worklist.empty() {
                let curr = *worklist.back_mut();
                worklist.pop_back();
                if curr.is_null() || visited.count_ptr(curr.p()) != 0 {
                    continue;
                }
                visited.insert_copy_2(curr.p());
                let choice = curr.dyn_as_choice_node();
                if !choice.is_null() {
                    let range = choice.alternatives();
                    for alt in rt::each(range.begin_mut(), range.end_mut()) {
                        worklist.push_back_move(alt.node());
                    }
                } else if !curr.dyn_as_seq_node().is_null() {
                    worklist.push_back_move(curr.dyn_as_seq_node().on_success());
                }
            }
            visited.size() as i32
        };
        let g1 = compile(c"\\b".p(), false, false, true, zone);
        let g2 = compile(c"\\b\\b".p(), false, false, true, zone);
        let g3 = compile(c"\\b(?:\\b)".p(), false, false, true, zone);
        let g4 = compile(c"\\b(?i:\\b)".p(), false, false, true, zone);
        let g5 = compile(c"\\b(\\b)".p(), false, false, true, zone);
        let g6 = compile(c"\\b(?=\\b)".p(), false, false, true, zone);
        assert_ne_2!(
            g1.p(),
            Ptr::to(&mut Ptr::null()),
            Node,
            c"g1",
            c"../../test/unittests/regexp/regexp-unittest.cc",
            1972
        );
        assert_ne_2!(
            g2.p(),
            Ptr::to(&mut Ptr::null()),
            Node,
            c"g2",
            c"../../test/unittests/regexp/regexp-unittest.cc",
            1973
        );
        assert_ne_2!(
            g3.p(),
            Ptr::to(&mut Ptr::null()),
            Node,
            c"g3",
            c"../../test/unittests/regexp/regexp-unittest.cc",
            1974
        );
        assert_ne_2!(
            g4.p(),
            Ptr::to(&mut Ptr::null()),
            Node,
            c"g4",
            c"../../test/unittests/regexp/regexp-unittest.cc",
            1975
        );
        assert_ne_2!(
            g5.p(),
            Ptr::to(&mut Ptr::null()),
            Node,
            c"g5",
            c"../../test/unittests/regexp/regexp-unittest.cc",
            1976
        );
        assert_ne_2!(
            g6.p(),
            Ptr::to(&mut Ptr::null()),
            Node,
            c"g6",
            c"../../test/unittests/regexp/regexp-unittest.cc",
            1977
        );
        let c1: i32 = count_all_nodes(g1);
        let c2: i32 = count_all_nodes(g2);
        let c3: i32 = count_all_nodes(g3);
        // Same-flag non-capturing groups are flattened and assertions folded during
        // to_node:
        expect_eq!(c1.p(), c2.p(), i32, i32, c"c1", c"c2", c"../../test/unittests/regexp/regexp-unittest.cc", 1985);
        expect_eq!(c1.p(), c3.p(), i32, i32, c"c1", c"c3", c"../../test/unittests/regexp/regexp-unittest.cc", 1986);
        // Different-flag groups, capturing groups, and lookarounds preserve
        // boundaries:
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_i32(c"c1".p(), c"CountAllNodes(g4)".p(), c1.p(), Ptr::to(&mut count_all_nodes(g4))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                        1990,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_i32(c"c1".p(), c"CountAllNodes(g5)".p(), c1.p(), Ptr::to(&mut count_all_nodes(g5))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                        1991,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_i32(c"c1".p(), c"CountAllNodes(g6)".p(), c1.p(), Ptr::to(&mut count_all_nodes(g6))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                    1992,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static REGEXP_TEST_ASSERTION_MERGING_TO_NODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_assertion_merging_to_node_test_test_info() {
    *REGEXP_TEST_ASSERTION_MERGING_TO_NODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"AssertionMergingToNode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1941)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1941), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 1941), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestAssertionMergingToNodeTest>(TestFactoryImpl::<RegExpTestAssertionMergingToNodeTest>::new_regexp_test_assertion_merging_to_node_test())).0).release().cast())
    };
}

impl RegExpTestAssertionMergingToNodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_ASSERTION_MERGING_TO_NODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestAssertionMergingToNodeTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestAssertionMergingToNodeTest),
    pub delete: unsafe fn(*mut RegExpTestAssertionMergingToNodeTest),
    pub set_up: unsafe fn(*mut RegExpTestAssertionMergingToNodeTest),
    pub tear_down: unsafe fn(*mut RegExpTestAssertionMergingToNodeTest),
    pub test_body: unsafe fn(*mut RegExpTestAssertionMergingToNodeTest),
    pub setup: unsafe fn(*mut RegExpTestAssertionMergingToNodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_ASSERTION_MERGING_TO_NODE_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestAssertionMergingToNodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestAssertionMergingToNodeTestVtable {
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

pub static GLOBAL_USE_COUNTS: rt::Global<Ptr<i32>> = rt::Global::new(Ptr::null());

pub unsafe fn mock_use_counter_callback(isolate: Ptr<v8_isolate::Isolate>, feature: UseCounterFeature) {
    let p = (*GLOBAL_USE_COUNTS.p()).offset(feature as isize);
    *p.m() = (*p).wrapping_add(1);
}

pub unsafe fn mock_use_counter_callback_plain(p0: *mut v8_isolate::Isolate, p1: u32) {
    mock_use_counter_callback(Ptr::new(p0), UseCounterFeature::from_raw(p1))
}

/// Test that ES2015+ RegExp compatibility fixes are in place, that they
/// are not overly broad, and the appropriate UseCounters are incremented
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextUseCountRegExpTest {
    pub base: TestWithContext,
}

rt::derives!(RegExpTestWithContextUseCountRegExpTest, base: TestWithContext);

impl RegExpTestWithContextUseCountRegExpTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
            [0; UseCounterFeature::UseCounterFeatureCount as usize];
        *GLOBAL_USE_COUNTS.p().m() = use_counts.p().cast();
        TestWithIsolate::isolate(self).set_use_counter_callback(Some(mock_use_counter_callback_plain));
        // Compat fix: RegExp.prototype.sticky == undefined; UseCounter tracks it
        let result_sticky = TestWithIsolate::run_js(self, c"RegExp.prototype.sticky".p());
        check_eq!(
            1,
            use_counts[UseCounterFeature::RegExpPrototypeStickyGetter as usize],
            c"1 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]"
        );
        check_eq!(
            0,
            use_counts[UseCounterFeature::RegExpPrototypeToString as usize],
            c"0 == use_counts[v8::Isolate::kRegExpPrototypeToString]"
        );
        check!(result_sticky.is_undefined(), c"resultSticky->IsUndefined()");
        // re.sticky has appropriate value and doesn't touch UseCounter
        let result_re_sticky = TestWithIsolate::run_js(self, c"/a/.sticky".p());
        check_eq!(
            1,
            use_counts[UseCounterFeature::RegExpPrototypeStickyGetter as usize],
            c"1 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]"
        );
        check_eq!(
            0,
            use_counts[UseCounterFeature::RegExpPrototypeToString as usize],
            c"0 == use_counts[v8::Isolate::kRegExpPrototypeToString]"
        );
        check!(result_re_sticky.is_false(), c"resultReSticky->IsFalse()");
        // When the getter is called on another object, throw an exception
        // and don't increment the UseCounter
        let result_sticky_error = TestWithIsolate::run_js(self, c"var exception;try {   Object.getOwnPropertyDescriptor(RegExp.prototype, 'sticky')      .get.call(null);} catch (e) {  exception = e;}exception".p());
        check_eq!(
            1,
            use_counts[UseCounterFeature::RegExpPrototypeStickyGetter as usize],
            c"1 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]"
        );
        check_eq!(
            0,
            use_counts[UseCounterFeature::RegExpPrototypeToString as usize],
            c"0 == use_counts[v8::Isolate::kRegExpPrototypeToString]"
        );
        check!(result_sticky_error.is_object(), c"resultStickyError->IsObject()");
        // RegExp.prototype.toString() returns '/(?:)/' as a compatibility fix;
        // a UseCounter is incremented to track it.
        let result_to_string = TestWithIsolate::run_js(self, c"RegExp.prototype.toString().length".p());
        check_eq!(
            2,
            use_counts[UseCounterFeature::RegExpPrototypeStickyGetter as usize],
            c"2 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]"
        );
        check_eq!(
            1,
            use_counts[UseCounterFeature::RegExpPrototypeToString as usize],
            c"1 == use_counts[v8::Isolate::kRegExpPrototypeToString]"
        );
        check!(result_to_string.is_int32(), c"resultToString->IsInt32()");
        check_eq!(
            6,
            Ptr::to(&mut result_to_string.int32_value(TestWithIsolate::isolate(self).get_current_context()))
                .from_just_move(),
            c"6 == resultToString->Int32Value(isolate()->GetCurrentContext()).FromJust()"
        );
        // .toString() works on normal RegExps
        let result_re_to_string = TestWithIsolate::run_js(self, c"/a/.toString().length".p());
        check_eq!(
            2,
            use_counts[UseCounterFeature::RegExpPrototypeStickyGetter as usize],
            c"2 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]"
        );
        check_eq!(
            1,
            use_counts[UseCounterFeature::RegExpPrototypeToString as usize],
            c"1 == use_counts[v8::Isolate::kRegExpPrototypeToString]"
        );
        check!(result_re_to_string.is_int32(), c"resultReToString->IsInt32()");
        check_eq!(
            3,
            Ptr::to(&mut result_re_to_string.int32_value(TestWithIsolate::isolate(self).get_current_context()))
                .from_just_move(),
            c"3 == resultReToString->Int32Value(isolate()->GetCurrentContext()).FromJust()"
        );
        // .toString() throws on non-RegExps that aren't RegExp.prototype
        let result_to_string_error = TestWithIsolate::run_js(
            self,
            c"var exception;try { RegExp.prototype.toString.call(null) }catch (e) { exception = e; }exception".p(),
        );
        check_eq!(
            2,
            use_counts[UseCounterFeature::RegExpPrototypeStickyGetter as usize],
            c"2 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]"
        );
        check_eq!(
            1,
            use_counts[UseCounterFeature::RegExpPrototypeToString as usize],
            c"1 == use_counts[v8::Isolate::kRegExpPrototypeToString]"
        );
        check!(result_to_string_error.is_object(), c"resultToStringError->IsObject()");
        *GLOBAL_USE_COUNTS.p().m() = Ptr::null();
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_USE_COUNT_REGEXP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_use_count_regexp_test_test_info() {
    *REGEXP_TEST_WITH_CONTEXT_USE_COUNT_REGEXP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTestWithContext".p(), rt::zeroed!(allocator<i8>))).0), c"UseCountRegExp".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2009)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2009), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2009), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestWithContextUseCountRegExpTest>(TestFactoryImpl::<RegExpTestWithContextUseCountRegExpTest>::new_regexp_test_with_context_use_count_regexp_test())).0).release().cast())
    };
}

impl RegExpTestWithContextUseCountRegExpTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_WITH_CONTEXT_USE_COUNT_REGEXP_TEST_VTABLE));
        // Test that ES2015+ RegExp compatibility fixes are in place, that they
        // are not overly broad, and the appropriate UseCounters are incremented
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextUseCountRegExpTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContextUseCountRegExpTest),
    pub delete: unsafe fn(*mut RegExpTestWithContextUseCountRegExpTest),
    pub set_up: unsafe fn(*mut RegExpTestWithContextUseCountRegExpTest),
    pub tear_down: unsafe fn(*mut RegExpTestWithContextUseCountRegExpTest),
    pub test_body: unsafe fn(*mut RegExpTestWithContextUseCountRegExpTest),
    pub setup: unsafe fn(*mut RegExpTestWithContextUseCountRegExpTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_WITH_CONTEXT_USE_COUNT_REGEXP_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContextUseCountRegExpTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestWithContextUseCountRegExpTestVtable {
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
pub struct UncachedExternalStringResource {
    pub base: ExternalOneByteStringResource,
}

rt::derives!(UncachedExternalStringResource, base: ExternalOneByteStringResource);

impl UncachedExternalStringResource {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new() };
        this.vptr = Ptr::new(rt::table!(UNCACHED_EXTERNAL_STRING_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExternalOneByteStringResource::destroy(self); }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { c"abcdefghijklmnopqrstuvwxyz".p() }

    #[inline]
    pub unsafe fn length(&self) -> usize { 26 }

    #[inline]
    pub unsafe fn is_cacheable(&self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalStringResourceVtable {
    pub destroy: unsafe fn(*mut UncachedExternalStringResource),
    pub delete: unsafe fn(*mut UncachedExternalStringResource),
    pub is_cacheable: unsafe fn(*const UncachedExternalStringResource) -> bool,
    pub unaccount: unsafe fn(*mut UncachedExternalStringResource, *mut v8_isolate::Isolate),
    pub estimate_memory_usage: unsafe fn(*const UncachedExternalStringResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const UncachedExternalStringResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut UncachedExternalStringResource),
    pub lock: unsafe fn(*const UncachedExternalStringResource),
    pub unlock: unsafe fn(*const UncachedExternalStringResource),
    pub data: unsafe fn(*const UncachedExternalStringResource) -> *const i8,
    pub length: unsafe fn(*const UncachedExternalStringResource) -> usize,
}

pub static UNCACHED_EXTERNAL_STRING_RESOURCE_VTABLE: rt::Const<(rt::VTable<UncachedExternalStringResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UncachedExternalStringResourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { (*p0).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const i8 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextUncachedExternalStringTest {
    pub base: TestWithContext,
}

rt::derives!(RegExpTestWithContextUncachedExternalStringTest, base: TestWithContext);

impl RegExpTestWithContextUncachedExternalStringTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let external = Ptr::to(&mut v8_primitive::String::new_external_one_byte(
            TestWithIsolate::isolate(self),
            rt::new_at(
                rt::operator_new(size_of::<UncachedExternalStringResource>()).cast::<UncachedExternalStringResource>(),
                UncachedExternalStringResource::new(),
            )
            .cast(),
        ))
        .to_local_checked();
        let _cmp = cmp_eq_impl_lhs_map(
            Utils::open_direct_handle_string(external.deref()).map(),
            ReadOnlyRoots::from_isolate(TestWithIsolate::i_isolate(self)).uncached_external_one_byte_string_map(),
        );
        rt::check!(_cmp, v8_fatal, c"v8::Utils::OpenDirectHandle(*external)->map() == ReadOnlyRoots(i_isolate()).uncached_external_one_byte_string_map()");
        let global = self.context().global();
        Ptr::to(&mut global.set(
            self.context(),
            Local::from_local(TestWithIsolate::new_string(self, c"external".p())),
            Local::from_local(external),
        ))
        .from_just_move();
        TestWithIsolate::run_js(self, c"var re = /y(.)/; re.test('ab');".p());
        // TODO(v8:12781): once IsString matcher is added in
        // gmock-support.h, we could replace this.
        let result = TestWithIsolate::run_js(self, c"external.substring(1).match(re)[1]".p());
        check!(result.is_string(), c"result->IsString()");
        rt::object!(utf8 = Utf8Value::construct(TestWithIsolate::isolate(self), result));
        check_eq!(0, strcmp(c"z".as_ptr(), (*utf8).deref_mut().raw()), c"0 == strcmp(\"z\", *utf8)");
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_UNCACHED_EXTERNAL_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_uncached_external_string_test_test_info() {
    *REGEXP_TEST_WITH_CONTEXT_UNCACHED_EXTERNAL_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTestWithContext".p(), rt::zeroed!(allocator<i8>))).0), c"UncachedExternalString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2082)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2082), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2082), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestWithContextUncachedExternalStringTest>(TestFactoryImpl::<RegExpTestWithContextUncachedExternalStringTest>::new_regexp_test_with_context_uncached_external_string_test())).0).release().cast())
    };
}

impl RegExpTestWithContextUncachedExternalStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_WITH_CONTEXT_UNCACHED_EXTERNAL_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextUncachedExternalStringTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContextUncachedExternalStringTest),
    pub delete: unsafe fn(*mut RegExpTestWithContextUncachedExternalStringTest),
    pub set_up: unsafe fn(*mut RegExpTestWithContextUncachedExternalStringTest),
    pub tear_down: unsafe fn(*mut RegExpTestWithContextUncachedExternalStringTest),
    pub test_body: unsafe fn(*mut RegExpTestWithContextUncachedExternalStringTest),
    pub setup: unsafe fn(*mut RegExpTestWithContextUncachedExternalStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_WITH_CONTEXT_UNCACHED_EXTERNAL_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContextUncachedExternalStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestWithContextUncachedExternalStringTestVtable {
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

// Test bytecode peephole optimization

pub unsafe fn create_peephole_no_change_bytecode(m: Ptr<RegExpMacroAssembler>) {
    let mut fail = Label::new();
    let mut backtrack = Label::new();
    m.push_backtrack(fail.p());
    m.check_not_at_start(0, Ptr::null());
    m.load_current_character(2, Ptr::null(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
    m.check_not_character(b'o' as u32, Ptr::null());
    m.load_current_character(1, Ptr::null(), false, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
    m.check_not_character(b'o' as u32, Ptr::null());
    m.load_current_character(0, Ptr::null(), false, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
    m.check_not_character(b'f' as u32, Ptr::null());
    m.write_current_position_to_register(0, 0);
    m.write_current_position_to_register(1, 3);
    m.advance_current_position(3);
    m.push_backtrack(backtrack.p());
    m.succeed();
    m.bind(backtrack.p());
    m.backtrack();
    m.bind(fail.p());
    m.fail();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeNoChangeTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestPeepholeNoChangeTest, base: InternalTestWithIsolate);

impl RegExpTestPeepholeNoChangeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(handles::HandleScope::new(TestWithIsolate::i_isolate(self)));
        rt::object!(
            orig = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        rt::object!(
            opt = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        create_peephole_no_change_bytecode(orig.cast());
        create_peephole_no_change_bytecode(opt.cast());
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<5>(Ptr::new(rt::literal(b"^foo\0")), AllocationType::Young),
        );
        V8_FLAGS.regexp_peephole_optimization.set(false);
        let array = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            orig.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let length = *Ptr::to(&mut array.length()).value_move();
        let byte_array = array.begin();
        V8_FLAGS.regexp_peephole_optimization.set(true);
        let array_optimized = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            opt.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let byte_array_optimized = array_optimized.begin();
        check_eq!(
            0,
            rt::memcmp(byte_array.cast::<rt::c_void>(), byte_array_optimized.cast::<rt::c_void>(), length as usize),
            c"0 == memcmp(byte_array, byte_array_optimized, length)"
        );
    }
}

pub static REGEXP_TEST_PEEPHOLE_NO_CHANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_no_change_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_NO_CHANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PeepholeNoChange".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    2124,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                2124,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".p(),
                2124,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRegExpTestPeepholeNoChangeTest>(
                    TestFactoryImpl::<RegExpTestPeepholeNoChangeTest>::new_regexp_test_peephole_no_change_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RegExpTestPeepholeNoChangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REGEXP_TEST_PEEPHOLE_NO_CHANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeNoChangeTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestPeepholeNoChangeTest),
    pub delete: unsafe fn(*mut RegExpTestPeepholeNoChangeTest),
    pub set_up: unsafe fn(*mut RegExpTestPeepholeNoChangeTest),
    pub tear_down: unsafe fn(*mut RegExpTestPeepholeNoChangeTest),
    pub test_body: unsafe fn(*mut RegExpTestPeepholeNoChangeTest),
    pub setup: unsafe fn(*mut RegExpTestPeepholeNoChangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_PEEPHOLE_NO_CHANGE_TEST_VTABLE: rt::Const<(rt::VTable<RegExpTestPeepholeNoChangeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpTestPeepholeNoChangeTestVtable {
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

pub unsafe fn create_peephole_skip_until_bit_in_table_bytecode(m: Ptr<RegExpMacroAssembler>, factory: Ptr<Factory>) {
    let bit_table = factory.new_byte_array(
        RegExpMacroAssembler::TABLE_SIZE as u32,
        AllocationType::Old,
        AllocationAlignment::TaggedAligned,
    );
    for i in 0..RegExpMacroAssembler::TABLE_SIZE as u32 {
        bit_table.set(i as i32, 0);
    }
    let mut start = Label::new();
    m.bind(start.p());
    m.load_current_character(0, Ptr::null(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
    m.check_bit_in_table(bit_table, Ptr::null());
    m.advance_current_position(1);
    m.go_to(start.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeSkipUntilBitInTableTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestPeepholeSkipUntilBitInTableTest, base: InternalTestWithIsolate);

impl RegExpTestPeepholeSkipUntilBitInTableTest {
    pub unsafe fn test_body(&self) {
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(handles::HandleScope::new(TestWithIsolate::i_isolate(self)));
        rt::object!(
            orig = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        rt::object!(
            opt = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        create_peephole_skip_until_bit_in_table_bytecode(orig.cast(), factory);
        create_peephole_skip_until_bit_in_table_bytecode(opt.cast(), factory);
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"dummy\0")), AllocationType::Young),
        );
        V8_FLAGS.regexp_peephole_optimization.set(false);
        let array = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            orig.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let length = *Ptr::to(&mut array.length()).value_move();
        V8_FLAGS.regexp_peephole_optimization.set(true);
        let array_optimized = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            opt.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let length_optimized = *Ptr::to(&mut array_optimized.length()).value_move();
        let length_expected: u32 = 48;
        let length_optimized_expected: u32 = 40;
        check_eq!(length, length_expected, c"length == length_expected");
        check_eq!(length_optimized, length_optimized_expected, c"length_optimized == length_optimized_expected");
        let _cmp = matches!(get_bytecode(array_optimized, 0), Bytecode::SkipUntilBitInTable);
        rt::check!(_cmp, v8_fatal, c"REB::kSkipUntilBitInTable == GetBytecode(array_optimized, 0)");
        let _cmp = matches!(
            get_bytecode(array_optimized, Bytecodes::size(Bytecode::SkipUntilBitInTable) as i32),
            Bytecode::Backtrack
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"REB::kBacktrack == GetBytecode(array_optimized, regexp::Bytecodes::Size(REB::kSkipUntilBitInTable))"
        );
    }
}

pub static REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_BIT_IN_TABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_skip_until_bit_in_table_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_BIT_IN_TABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"PeepholeSkipUntilBitInTable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2170)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2170), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2170), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestPeepholeSkipUntilBitInTableTest>(TestFactoryImpl::<RegExpTestPeepholeSkipUntilBitInTableTest>::new_regexp_test_peephole_skip_until_bit_in_table_test())).0).release().cast())
    };
}

impl RegExpTestPeepholeSkipUntilBitInTableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_BIT_IN_TABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeSkipUntilBitInTableTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestPeepholeSkipUntilBitInTableTest),
    pub delete: unsafe fn(*mut RegExpTestPeepholeSkipUntilBitInTableTest),
    pub set_up: unsafe fn(*mut RegExpTestPeepholeSkipUntilBitInTableTest),
    pub tear_down: unsafe fn(*mut RegExpTestPeepholeSkipUntilBitInTableTest),
    pub test_body: unsafe fn(*mut RegExpTestPeepholeSkipUntilBitInTableTest),
    pub setup: unsafe fn(*mut RegExpTestPeepholeSkipUntilBitInTableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_BIT_IN_TABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestPeepholeSkipUntilBitInTableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestPeepholeSkipUntilBitInTableTestVtable {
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

pub unsafe fn create_peephole_skip_until_char_bytecode(m: Ptr<RegExpMacroAssembler>) {
    let mut start = Label::new();
    m.bind(start.p());
    m.load_current_character(0, Ptr::null(), true, 1, 2);
    m.check_character(b'x' as u32, Ptr::null());
    m.advance_current_position(1);
    m.go_to(start.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeSkipUntilCharTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestPeepholeSkipUntilCharTest, base: InternalTestWithIsolate);

impl RegExpTestPeepholeSkipUntilCharTest {
    pub unsafe fn test_body(&self) {
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(handles::HandleScope::new(TestWithIsolate::i_isolate(self)));
        rt::object!(
            orig = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        rt::object!(
            opt = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        create_peephole_skip_until_char_bytecode(orig.cast());
        create_peephole_skip_until_char_bytecode(opt.cast());
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"dummy\0")), AllocationType::Young),
        );
        V8_FLAGS.regexp_peephole_optimization.set(false);
        let array = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            orig.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let length = *Ptr::to(&mut array.length()).value_move();
        V8_FLAGS.regexp_peephole_optimization.set(true);
        let array_optimized = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            opt.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let length_optimized = *Ptr::to(&mut array_optimized.length()).value_move();
        let length_expected: u32 = 32;
        let length_optimized_expected: u32 = 24;
        check_eq!(length, length_expected, c"length == length_expected");
        check_eq!(length_optimized, length_optimized_expected, c"length_optimized == length_optimized_expected");
        let _cmp = matches!(get_bytecode(array_optimized, 0), Bytecode::SkipUntilChar);
        rt::check!(_cmp, v8_fatal, c"REB::kSkipUntilChar == GetBytecode(array_optimized, 0)");
        let _cmp = matches!(
            get_bytecode(array_optimized, Bytecodes::size(Bytecode::SkipUntilChar) as i32),
            Bytecode::Backtrack
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"REB::kBacktrack == GetBytecode(array_optimized, regexp::Bytecodes::Size(REB::kSkipUntilChar))"
        );
    }
}

pub static REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_skip_until_char_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"PeepholeSkipUntilChar".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2223)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2223), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2223), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestPeepholeSkipUntilCharTest>(TestFactoryImpl::<RegExpTestPeepholeSkipUntilCharTest>::new_regexp_test_peephole_skip_until_char_test())).0).release().cast())
    };
}

impl RegExpTestPeepholeSkipUntilCharTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeSkipUntilCharTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharTest),
    pub delete: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharTest),
    pub set_up: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharTest),
    pub tear_down: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharTest),
    pub test_body: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharTest),
    pub setup: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestPeepholeSkipUntilCharTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestPeepholeSkipUntilCharTestVtable {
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

pub unsafe fn create_peephole_skip_until_char_and_bytecode(m: Ptr<RegExpMacroAssembler>) {
    let mut start = Label::new();
    m.bind(start.p());
    m.load_current_character(0, Ptr::null(), true, 1, 2);
    m.check_character_after_and(b'x' as u32, 0xFF, Ptr::null());
    m.advance_current_position(1);
    m.go_to(start.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeSkipUntilCharAndTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestPeepholeSkipUntilCharAndTest, base: InternalTestWithIsolate);

impl RegExpTestPeepholeSkipUntilCharAndTest {
    pub unsafe fn test_body(&self) {
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(handles::HandleScope::new(TestWithIsolate::i_isolate(self)));
        rt::object!(
            orig = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        rt::object!(
            opt = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        create_peephole_skip_until_char_and_bytecode(orig.cast());
        create_peephole_skip_until_char_and_bytecode(opt.cast());
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"dummy\0")), AllocationType::Young),
        );
        V8_FLAGS.regexp_peephole_optimization.set(false);
        let array = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            orig.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let length = *Ptr::to(&mut array.length()).value_move();
        V8_FLAGS.regexp_peephole_optimization.set(true);
        let array_optimized = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            opt.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let length_optimized = *Ptr::to(&mut array_optimized.length()).value_move();
        let length_expected: u32 = 36;
        let length_optimized_expected: u32 = 28;
        check_eq!(length, length_expected, c"length == length_expected");
        check_eq!(length_optimized, length_optimized_expected, c"length_optimized == length_optimized_expected");
        let _cmp = matches!(get_bytecode(array_optimized, 0), Bytecode::SkipUntilCharAnd);
        rt::check!(_cmp, v8_fatal, c"REB::kSkipUntilCharAnd == GetBytecode(array_optimized, 0)");
        let _cmp = matches!(
            get_bytecode(array_optimized, Bytecodes::size(Bytecode::SkipUntilCharAnd) as i32),
            Bytecode::Backtrack
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"REB::kBacktrack == GetBytecode(array_optimized, regexp::Bytecodes::Size(REB::kSkipUntilCharAnd))"
        );
    }
}

pub static REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_skip_until_char_and_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"PeepholeSkipUntilCharAnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2276)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2276), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2276), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestPeepholeSkipUntilCharAndTest>(TestFactoryImpl::<RegExpTestPeepholeSkipUntilCharAndTest>::new_regexp_test_peephole_skip_until_char_and_test())).0).release().cast())
    };
}

impl RegExpTestPeepholeSkipUntilCharAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeSkipUntilCharAndTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharAndTest),
    pub delete: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharAndTest),
    pub set_up: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharAndTest),
    pub tear_down: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharAndTest),
    pub test_body: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharAndTest),
    pub setup: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestPeepholeSkipUntilCharAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestPeepholeSkipUntilCharAndTestVtable {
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

pub unsafe fn create_peephole_skip_until_char_or_char_bytecode(m: Ptr<RegExpMacroAssembler>) {
    let mut start = Label::new();
    m.bind(start.p());
    m.load_current_character(0, Ptr::null(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
    m.check_character(b'x' as u32, Ptr::null());
    m.check_character(b'y' as u32, Ptr::null());
    m.advance_current_position(1);
    m.go_to(start.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeSkipUntilCharOrCharTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestPeepholeSkipUntilCharOrCharTest, base: InternalTestWithIsolate);

impl RegExpTestPeepholeSkipUntilCharOrCharTest {
    pub unsafe fn test_body(&self) {
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(handles::HandleScope::new(TestWithIsolate::i_isolate(self)));
        rt::object!(
            orig = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        rt::object!(
            opt = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        create_peephole_skip_until_char_or_char_bytecode(orig.cast());
        create_peephole_skip_until_char_or_char_bytecode(opt.cast());
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"dummy\0")), AllocationType::Young),
        );
        V8_FLAGS.regexp_peephole_optimization.set(false);
        let array = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            orig.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let length = *Ptr::to(&mut array.length()).value_move();
        V8_FLAGS.regexp_peephole_optimization.set(true);
        let array_optimized = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            opt.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let length_optimized = *Ptr::to(&mut array_optimized.length()).value_move();
        let length_expected: u32 = 40;
        let length_optimized_expected: u32 = 28;
        check_eq!(length, length_expected, c"length == length_expected");
        check_eq!(length_optimized, length_optimized_expected, c"length_optimized == length_optimized_expected");
        let _cmp = matches!(get_bytecode(array_optimized, 0), Bytecode::SkipUntilCharOrChar);
        rt::check!(_cmp, v8_fatal, c"REB::kSkipUntilCharOrChar == GetBytecode(array_optimized, 0)");
        let _cmp = matches!(
            get_bytecode(array_optimized, Bytecodes::size(Bytecode::SkipUntilCharOrChar) as i32),
            Bytecode::Backtrack
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"REB::kBacktrack == GetBytecode(array_optimized, (regexp::Bytecodes::Size(REB::kSkipUntilCharOrChar)))"
        );
    }
}

pub static REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_OR_CHAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_skip_until_char_or_char_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_OR_CHAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"PeepholeSkipUntilCharOrChar".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2331)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2331), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2331), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestPeepholeSkipUntilCharOrCharTest>(TestFactoryImpl::<RegExpTestPeepholeSkipUntilCharOrCharTest>::new_regexp_test_peephole_skip_until_char_or_char_test())).0).release().cast())
    };
}

impl RegExpTestPeepholeSkipUntilCharOrCharTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_OR_CHAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeSkipUntilCharOrCharTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharOrCharTest),
    pub delete: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharOrCharTest),
    pub set_up: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharOrCharTest),
    pub tear_down: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharOrCharTest),
    pub test_body: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharOrCharTest),
    pub setup: unsafe fn(*mut RegExpTestPeepholeSkipUntilCharOrCharTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_OR_CHAR_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestPeepholeSkipUntilCharOrCharTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestPeepholeSkipUntilCharOrCharTestVtable {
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

pub unsafe fn create_peephole_skip_until_gt_or_not_bit_in_table_bytecode(
    m: Ptr<RegExpMacroAssembler>,
    factory: Ptr<Factory>,
) {
    let bit_table = factory.new_byte_array(
        RegExpMacroAssembler::TABLE_SIZE as u32,
        AllocationType::Old,
        AllocationAlignment::TaggedAligned,
    );
    for i in 0..RegExpMacroAssembler::TABLE_SIZE as u32 {
        bit_table.set(i as i32, 0);
    }
    let mut start = Label::new();
    let mut end = Label::new();
    let mut advance = Label::new();
    m.bind(start.p());
    m.load_current_character(0, Ptr::null(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
    m.check_character_gt(b'x' as u16, Ptr::null());
    m.check_bit_in_table(bit_table, advance.p());
    m.go_to(end.p());
    m.bind(advance.p());
    m.advance_current_position(1);
    m.go_to(start.p());
    m.bind(end.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest, base: InternalTestWithIsolate);

impl RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest {
    pub unsafe fn test_body(&self) {
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(handles::HandleScope::new(TestWithIsolate::i_isolate(self)));
        rt::object!(
            orig = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        rt::object!(
            opt = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        create_peephole_skip_until_gt_or_not_bit_in_table_bytecode(orig.cast(), factory);
        create_peephole_skip_until_gt_or_not_bit_in_table_bytecode(opt.cast(), factory);
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"dummy\0")), AllocationType::Young),
        );
        V8_FLAGS.regexp_peephole_optimization.set(false);
        let array = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            orig.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let length = *Ptr::to(&mut array.length()).value_move();
        V8_FLAGS.regexp_peephole_optimization.set(true);
        let array_optimized = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            opt.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let length_optimized = *Ptr::to(&mut array_optimized.length()).value_move();
        let length_expected: u32 = 64;
        let length_optimized_expected: u32 = 40;
        check_eq!(length, length_expected, c"length == length_expected");
        check_eq!(length_optimized, length_optimized_expected, c"length_optimized == length_optimized_expected");
        let _cmp = matches!(get_bytecode(array_optimized, 0), Bytecode::SkipUntilGtOrNotBitInTable);
        rt::check!(_cmp, v8_fatal, c"REB::kSkipUntilGtOrNotBitInTable == GetBytecode(array_optimized, 0)");
        let _cmp = matches!(
            get_bytecode(array_optimized, Bytecodes::size(Bytecode::SkipUntilGtOrNotBitInTable) as i32),
            Bytecode::Backtrack
        );
        rt::check!(_cmp, v8_fatal, c"REB::kBacktrack == GetBytecode(array_optimized, regexp::Bytecodes::Size( REB::kSkipUntilGtOrNotBitInTable))");
    }
}

pub static REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_GT_OR_NOT_BIT_IN_TABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_skip_until_gt_or_not_bit_in_table_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_GT_OR_NOT_BIT_IN_TABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"PeepholeSkipUntilGtOrNotBitInTable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2396)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2396), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2396), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestPeepholeSkipUntilGtOrNotBitInTableTest>(TestFactoryImpl::<RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest>::new_regexp_test_peephole_skip_until_gt_or_not_bit_in_table_test())).0).release().cast())
    };
}

impl RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_GT_OR_NOT_BIT_IN_TABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeSkipUntilGtOrNotBitInTableTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest),
    pub delete: unsafe fn(*mut RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest),
    pub set_up: unsafe fn(*mut RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest),
    pub tear_down: unsafe fn(*mut RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest),
    pub test_body: unsafe fn(*mut RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest),
    pub setup: unsafe fn(*mut RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_GT_OR_NOT_BIT_IN_TABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestPeepholeSkipUntilGtOrNotBitInTableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestPeepholeSkipUntilGtOrNotBitInTableTestVtable {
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

pub unsafe fn create_peephole_label_fixups_inside_bytecode(
    m: Ptr<RegExpMacroAssembler>,
    dummy_before: Ptr<Label>,
    dummy_after: Ptr<Label>,
    dummy_inside: Ptr<Label>,
) {
    let mut loop_ = Label::new();
    m.bind(dummy_before);
    m.load_current_character(0, dummy_before, true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
    m.check_character(b'a' as u32, dummy_after);
    m.check_character(b'b' as u32, dummy_inside);
    m.bind(loop_.p());
    m.load_current_character(0, Ptr::null(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
    m.check_character(b'x' as u32, Ptr::null());
    m.bind(dummy_inside);
    m.check_character(b'y' as u32, Ptr::null());
    m.advance_current_position(1);
    m.go_to(loop_.p());
    m.bind(dummy_after);
    m.load_current_character(0, dummy_before, true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
    m.check_character(b'a' as u32, dummy_after);
    m.check_character(b'b' as u32, dummy_inside);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeLabelFixupsInsideTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestPeepholeLabelFixupsInsideTest, base: InternalTestWithIsolate);

impl RegExpTestPeepholeLabelFixupsInsideTest {
    pub unsafe fn test_body(&self) {
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(handles::HandleScope::new(TestWithIsolate::i_isolate(self)));
        rt::object!(
            orig = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        rt::object!(
            opt = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        let mut dummy_before = Label::new();
        let mut dummy_after = Label::new();
        let mut dummy_inside = Label::new();
        create_peephole_label_fixups_inside_bytecode(opt.cast(), dummy_before.p(), dummy_after.p(), dummy_inside.p());
        let mut dummy_before = Label::new();
        let mut dummy_after = Label::new();
        let mut dummy_inside = Label::new();
        create_peephole_label_fixups_inside_bytecode(orig.cast(), dummy_before.p(), dummy_after.p(), dummy_inside.p());
        check_eq!(0, dummy_before.pos(), c"0x00 == dummy_before.pos()");
        check_eq!(0x30, dummy_inside.pos(), c"0x30 == dummy_inside.pos()");
        check_eq!(0x40, dummy_after.pos(), c"0x40 == dummy_after.pos()");
        let mut labels: [Ptr<Label>; 3] = [dummy_before.p(), dummy_after.p(), dummy_inside.p()];
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"dummy\0")), AllocationType::Young),
        );
        V8_FLAGS.regexp_peephole_optimization.set(false);
        let array = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            orig.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        for label_idx in 0..3i32 {
            for pos_idx in 0..2i32 {
                let _cmp = cmp_eq_impl_i32(
                    (*labels.p().cast::<Ptr<Label>>().offset(label_idx as isize)).pos(),
                    array.get(
                        *LABEL_POSITIONS.p()[0].p().offset(label_idx as isize).cast::<i32>().offset(pos_idx as isize),
                    ),
                );
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"labels[label_idx]->pos() == array->get(label_positions[label_idx][pos_idx])"
                );
            }
        }
        V8_FLAGS.regexp_peephole_optimization.set(true);
        let array_optimized = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            opt.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        for label_idx in 0..3i32 {
            for pos_idx in 0..2i32 {
                let label_pos =
                    (*LABEL_POSITIONS.p()[0].p().offset(label_idx as isize).cast::<i32>().offset(pos_idx as isize))
                        .wrapping_add(*POS_FIXUPS.p().cast::<i32>().offset(pos_idx as isize));
                let jump_address = *array_optimized.begin().offset(label_pos as isize).cast::<u32>() as i32;
                let expected_jump_address = (*labels.p().cast::<Ptr<Label>>().offset(label_idx as isize))
                    .pos()
                    .wrapping_add(*TARGET_FIXUPS.p().cast::<i32>().offset(label_idx as isize));
                check_eq!(expected_jump_address, jump_address, c"expected_jump_address == jump_address");
            }
        }
    }
}

pub static REGEXP_TEST_PEEPHOLE_LABEL_FIXUPS_INSIDE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_label_fixups_inside_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_LABEL_FIXUPS_INSIDE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"PeepholeLabelFixupsInside".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2464)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2464), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2464), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestPeepholeLabelFixupsInsideTest>(TestFactoryImpl::<RegExpTestPeepholeLabelFixupsInsideTest>::new_regexp_test_peephole_label_fixups_inside_test())).0).release().cast())
    };
}

pub static LABEL_POSITIONS: rt::Const<[[i32; 3]; 4]> =
    rt::Const::new([[8, 0x48, 0], [0x10, 0x50, 0], [0x18, 0x58, 0], [0; 3]]);

pub static POS_FIXUPS: rt::Const<[i32; 2]> = rt::Const::new([0, 4]);

pub static TARGET_FIXUPS: rt::Const<[i32; 3]> = rt::Const::new([0, 4, 4]);

impl RegExpTestPeepholeLabelFixupsInsideTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_PEEPHOLE_LABEL_FIXUPS_INSIDE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeLabelFixupsInsideTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestPeepholeLabelFixupsInsideTest),
    pub delete: unsafe fn(*mut RegExpTestPeepholeLabelFixupsInsideTest),
    pub set_up: unsafe fn(*mut RegExpTestPeepholeLabelFixupsInsideTest),
    pub tear_down: unsafe fn(*mut RegExpTestPeepholeLabelFixupsInsideTest),
    pub test_body: unsafe fn(*mut RegExpTestPeepholeLabelFixupsInsideTest),
    pub setup: unsafe fn(*mut RegExpTestPeepholeLabelFixupsInsideTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_PEEPHOLE_LABEL_FIXUPS_INSIDE_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestPeepholeLabelFixupsInsideTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestPeepholeLabelFixupsInsideTestVtable {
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

pub unsafe fn create_peephole_label_fixups_complex_bytecode(
    m: Ptr<RegExpMacroAssembler>,
    dummy_before: Ptr<Label>,
    dummy_between: Ptr<Label>,
    dummy_after: Ptr<Label>,
    dummy_inside: Ptr<Label>,
) {
    let mut loop1 = Label::new();
    let mut loop2 = Label::new();
    m.bind(dummy_before);
    m.load_current_character(0, dummy_before, true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
    m.check_character(b'a' as u32, dummy_between);
    m.check_character(b'b' as u32, dummy_after);
    m.check_character(b'c' as u32, dummy_inside);
    m.bind(loop1.p());
    m.load_current_character(0, Ptr::null(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
    m.check_character(b'x' as u32, Ptr::null());
    m.check_character(b'y' as u32, Ptr::null());
    m.advance_current_position(1);
    m.go_to(loop1.p());
    m.bind(dummy_between);
    m.load_current_character(0, dummy_before, true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
    m.check_character(b'a' as u32, dummy_between);
    m.check_character(b'b' as u32, dummy_after);
    m.check_character(b'c' as u32, dummy_inside);
    m.bind(loop2.p());
    m.load_current_character(0, Ptr::null(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
    m.check_character(b'x' as u32, Ptr::null());
    m.bind(dummy_inside);
    m.check_character(b'y' as u32, Ptr::null());
    m.advance_current_position(1);
    m.go_to(loop2.p());
    m.bind(dummy_after);
    m.load_current_character(0, dummy_before, true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
    m.check_character(b'a' as u32, dummy_between);
    m.check_character(b'b' as u32, dummy_after);
    m.check_character(b'c' as u32, dummy_inside);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeLabelFixupsComplexTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestPeepholeLabelFixupsComplexTest, base: InternalTestWithIsolate);

impl RegExpTestPeepholeLabelFixupsComplexTest {
    pub unsafe fn test_body(&self) {
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(handles::HandleScope::new(TestWithIsolate::i_isolate(self)));
        rt::object!(
            orig = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        rt::object!(
            opt = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        let mut dummy_before = Label::new();
        let mut dummy_between = Label::new();
        let mut dummy_after = Label::new();
        let mut dummy_inside = Label::new();
        create_peephole_label_fixups_complex_bytecode(
            opt.cast(),
            dummy_before.p(),
            dummy_between.p(),
            dummy_after.p(),
            dummy_inside.p(),
        );
        let mut dummy_before = Label::new();
        let mut dummy_between = Label::new();
        let mut dummy_after = Label::new();
        let mut dummy_inside = Label::new();
        create_peephole_label_fixups_complex_bytecode(
            orig.cast(),
            dummy_before.p(),
            dummy_between.p(),
            dummy_after.p(),
            dummy_inside.p(),
        );
        check_eq!(0, dummy_before.pos(), c"0x00 == dummy_before.pos()");
        check_eq!(0x48, dummy_between.pos(), c"0x48 == dummy_between.pos()");
        check_eq!(0x80, dummy_inside.pos(), c"0x80 == dummy_inside.pos()");
        check_eq!(0x90, dummy_after.pos(), c"0x90 == dummy_after.pos()");
        let mut labels: [Ptr<Label>; 4] = [dummy_before.p(), dummy_between.p(), dummy_after.p(), dummy_inside.p()];
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"dummy\0")), AllocationType::Young),
        );
        V8_FLAGS.regexp_peephole_optimization.set(false);
        let array = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            orig.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        for label_idx in 0..4i32 {
            for pos_idx in 0..3i32 {
                let _cmp = cmp_eq_impl_i32(
                    (*labels.p().cast::<Ptr<Label>>().offset(label_idx as isize)).pos(),
                    array.get(
                        *TEST_BODY_LABEL_POSITIONS.p()[0]
                            .p()
                            .offset(label_idx as isize)
                            .cast::<i32>()
                            .offset(pos_idx as isize),
                    ),
                );
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"labels[label_idx]->pos() == array->get(label_positions[label_idx][pos_idx])"
                );
            }
        }
        V8_FLAGS.regexp_peephole_optimization.set(true);
        let array_optimized = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            opt.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        for label_idx in 0..4i32 {
            for pos_idx in 0..3i32 {
                let label_pos = (*TEST_BODY_LABEL_POSITIONS.p()[0]
                    .p()
                    .offset(label_idx as isize)
                    .cast::<i32>()
                    .offset(pos_idx as isize))
                .wrapping_add(*TEST_BODY_POS_FIXUPS.p().cast::<i32>().offset(pos_idx as isize));
                let jump_address = *array_optimized.begin().offset(label_pos as isize).cast::<u32>() as i32;
                let expected_jump_address = (*labels.p().cast::<Ptr<Label>>().offset(label_idx as isize))
                    .pos()
                    .wrapping_add(*TEST_BODY_TARGET_FIXUPS.p().cast::<i32>().offset(label_idx as isize));
                check_eq!(expected_jump_address, jump_address, c"expected_jump_address == jump_address");
            }
        }
    }
}

pub static REGEXP_TEST_PEEPHOLE_LABEL_FIXUPS_COMPLEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_label_fixups_complex_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_LABEL_FIXUPS_COMPLEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"PeepholeLabelFixupsComplex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2571)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2571), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2571), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestPeepholeLabelFixupsComplexTest>(TestFactoryImpl::<RegExpTestPeepholeLabelFixupsComplexTest>::new_regexp_test_peephole_label_fixups_complex_test())).0).release().cast())
    };
}

pub static TEST_BODY_LABEL_POSITIONS: rt::Const<[[i32; 3]; 4]> =
    rt::Const::new([[8, 0x50, 0x98], [0x10, 0x58, 0xa0], [0x18, 0x60, 0xa8], [0x20, 0x68, 0xb0]]);

pub static TEST_BODY_POS_FIXUPS: rt::Const<[i32; 3]> = rt::Const::new([0, -12, -8]);

pub static TEST_BODY_TARGET_FIXUPS: rt::Const<[i32; 4]> = rt::Const::new([0, -12, -8, -8]);

impl RegExpTestPeepholeLabelFixupsComplexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_PEEPHOLE_LABEL_FIXUPS_COMPLEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeLabelFixupsComplexTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestPeepholeLabelFixupsComplexTest),
    pub delete: unsafe fn(*mut RegExpTestPeepholeLabelFixupsComplexTest),
    pub set_up: unsafe fn(*mut RegExpTestPeepholeLabelFixupsComplexTest),
    pub tear_down: unsafe fn(*mut RegExpTestPeepholeLabelFixupsComplexTest),
    pub test_body: unsafe fn(*mut RegExpTestPeepholeLabelFixupsComplexTest),
    pub setup: unsafe fn(*mut RegExpTestPeepholeLabelFixupsComplexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_PEEPHOLE_LABEL_FIXUPS_COMPLEX_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestPeepholeLabelFixupsComplexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestPeepholeLabelFixupsComplexTestVtable {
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

// Regression test for crbug.com/511290389. The peephole optimizer writes
// SkipUntilOneOfMasked.on_match2 (and the corresponding SkipUntilOneOfMasked3
// operand) via overwrite_value, which used to bypass jump_edges tracking. When
// a later peephole pass shrunk bytecode ahead of such an instruction and the
// instruction itself was forwarded verbatim via emit_raw_bytecode_stream, fix_jumps
// had no record of the operand and left it pointing past the end of the final
// bytecode array. CodeGenerator::pre_visit_bytecodes then indexed labels[] and
// jump_targets with that stale offset.
//
// The bytecode below takes three optimizing passes to reach a fixed point:
//   pass 1: advance_current_position+go_to  -> AdvanceCpAndGoto
//   pass 2: header (LCC+CBIT+ACAG)       -> skip_until_bit_in_table   (region A)
//           CP+L4CU+AC4C+ACAG+AC4C+ACN4C -> skip_until_one_of_masked  (region B)
//   pass 3: skip_until_bit_in_table+...      -> skip_until_one_of_masked3 (region A)
// Two region-A copies before region B make pass 3 shrink 80 bytes total, which
// is enough to push a stale on_match2 past the end of the buffer.

pub unsafe fn emit_masked3_precursor_region(m: Ptr<RegExpMacroAssembler>, bit_table: Handle_2<ByteArray>) {
    // Region A precursor for skip_until_one_of_masked3. The skip_until_bit_in_table
    // header is itself peephole-derived (LCC+CBIT+ACAG) so that the Masked3 fold
    // is delayed to pass 3.
    let mut start = Label::new();
    let mut after_loop = Label::new();
    let mut bc4 = Label::new();
    let mut bc5 = Label::new();
    m.bind(start.p());
    m.load_current_character(0, after_loop.p(), true, 1, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
    m.check_bit_in_table(bit_table, Ptr::null());
    m.advance_current_position(1);
    m.go_to(start.p());
    m.bind(after_loop.p());
    m.load_current_character(0, Ptr::null(), true, 4, 4);
    m.check_character_after_and(0x61626364, 0xffffffff, bc5.p());
    m.bind(bc4.p());
    m.advance_current_position(1);
    m.go_to(start.p());
    m.bind(bc5.p());
    m.load_current_character(0, bc4.p(), true, 4, RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET);
    m.check_character_after_and(0x65666768, 0xffffffff, Ptr::null());
    m.check_character_after_and(0x696a6b6c, 0xffffffff, Ptr::null());
    m.check_not_character_after_and(0x6d6e6f70, 0xffffffff, bc4.p());
}

pub unsafe fn emit_masked_precursor_region(m: Ptr<RegExpMacroAssembler>) {
    // Region B precursor for skip_until_one_of_masked. Folds in pass 2 and emits
    // on_match2 via OffsetAfterSequence.
    let mut start = Label::new();
    let mut second = Label::new();
    let mut adv = Label::new();
    m.bind(start.p());
    m.load_current_character(0, Ptr::null(), true, 4, 4);
    m.check_character_after_and(0x61616161, 0xffffffff, second.p());
    m.bind(adv.p());
    m.advance_current_position(1);
    m.go_to(start.p());
    m.bind(second.p());
    m.check_character_after_and(0x62626262, 0xffffffff, Ptr::null());
    m.check_not_character_after_and(0x63636363, 0xffffffff, adv.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest, base: InternalTestWithIsolate);

impl RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(handles::HandleScope::new(TestWithIsolate::i_isolate(self)));
        rt::object!(
            opt = BytecodeGenerator::construct(TestWithIsolate::i_isolate(self), zone, RegExpMacroAssembler::LATIN1)
        );
        let bit_table = factory.new_byte_array(
            RegExpMacroAssembler::TABLE_SIZE as u32,
            AllocationType::Old,
            AllocationAlignment::TaggedAligned,
        );
        for i in 0..RegExpMacroAssembler::TABLE_SIZE as u32 {
            bit_table.set(i as i32, 0);
        }
        emit_masked3_precursor_region(opt.cast(), bit_table);
        emit_masked3_precursor_region(opt.cast(), bit_table);
        emit_masked_precursor_region(opt.cast());
        let source = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"dummy\0")), AllocationType::Young),
        );
        V8_FLAGS.regexp_peephole_optimization.set(true);
        let array_optimized = trusted_cast::<TrustedByteArray, HeapObject, _, DirectHandle<TrustedByteArray>>(
            opt.get_code(create_regexp_data(TestWithIsolate::i_isolate(self), source), Flags::<i32, i32, i32>::new()),
        );
        let length_optimized = *Ptr::to(&mut array_optimized.length()).value_move();
        // Find the skip_until_one_of_masked emitted by pass 2 and verify its on_match2
        // operand was properly remapped through the pass-3 shrink. A stale offset
        // would point past the end of the buffer and trigger an OOB write in
        // CodeGenerator::pre_visit_bytecodes during tier-up.
        let mut pc: u32 = 0;
        let mut found = false;
        while pc < length_optimized {
            let bc = get_bytecode(array_optimized, pc as i32);
            if matches!(bc, Bytecode::SkipUntilOneOfMasked) {
                let on_match2_off: i32 = 40;
                let on_match2 =
                    *array_optimized.begin().offset(pc as isize).offset(on_match2_off as isize).cast::<u32>();
                check_lt!(on_match2, length_optimized, c"on_match2 < length_optimized");
                check!(
                    Bytecodes::is_valid_jump_target(*array_optimized.begin().offset(on_match2 as isize)),
                    c"regexp::Bytecodes::IsValidJumpTarget( array_optimized->begin()[on_match2])"
                );
                found = true;
            }
            pc = pc.wrapping_add(Bytecodes::size(bc) as u32);
        }
        check!(found, c"found");
    }
}

pub static REGEXP_TEST_PEEPHOLE_OFFSET_AFTER_SEQUENCE_TRACKED_ACROSS_PASSES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_offset_after_sequence_tracked_across_passes_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_OFFSET_AFTER_SEQUENCE_TRACKED_ACROSS_PASSES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"PeepholeOffsetAfterSequenceTrackedAcrossPasses".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2708)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2708), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2708), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest>(TestFactoryImpl::<RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest>::new_regexp_test_peephole_offset_after_sequence_tracked_across_passes_test())).0).release().cast())
    };
}

impl RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_PEEPHOLE_OFFSET_AFTER_SEQUENCE_TRACKED_ACROSS_PASSES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest),
    pub delete: unsafe fn(*mut RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest),
    pub set_up: unsafe fn(*mut RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest),
    pub tear_down: unsafe fn(*mut RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest),
    pub test_body: unsafe fn(*mut RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest),
    pub setup: unsafe fn(
        *mut RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_PEEPHOLE_OFFSET_AFTER_SEQUENCE_TRACKED_ACROSS_PASSES_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTestVtable {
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
pub struct RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest {
    pub base: TestWithContext,
}

rt::derives!(RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest, base: TestWithContext);

impl RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(f = FlagScope::<bool>::construct(V8_FLAGS.p().regexp_tier_up.p(), false));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let re = Utils::open_direct_handle_regexp(
            TestWithIsolate::run_js(self, c"const r = /\\p{L}\\p{L}\\p{L}/u; r.exec('\\u200b'); r;".p())
                .as_regexp()
                .deref(),
        );
        let data = re.data(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self)));
        let re_data = trusted_cast::<IrRegExpData, RegExpData, _, Tagged<IrRegExpData>>(data);
        if re_data.has_bytecode(IS_NOT_LATIN1) {
            // On x64, excessive inlining produced >250KB.
            let _cmp = re_data.bytecode(IS_NOT_LATIN1).allocated_size() < MAX_SIZE;
            rt::check!(_cmp, v8_fatal, c"re_data->bytecode(kIsNotLatin1)->AllocatedSize() < kMaxSize");
        } else if re_data.has_code(IS_NOT_LATIN1) {
            let code = re_data.code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self)), IS_NOT_LATIN1);
            // On x64, excessive inlining produced >360KB.
            let _cmp = code.size() < MAX_SIZE;
            rt::check!(_cmp, v8_fatal, c"code->Size() < kMaxSize");
            let _cmp = matches!(code.kind(), CodeKind::REGEXP);
            rt::check!(_cmp, v8_fatal, c"code->kind() == CodeKind::REGEXP");
        } else {
            unreachable!();
        }
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_UNICODE_PROPERTY_ESCAPE_CODE_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_unicode_property_escape_code_size_test_test_info() {
    *REGEXP_TEST_WITH_CONTEXT_UNICODE_PROPERTY_ESCAPE_CODE_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTestWithContext".p(), rt::zeroed!(allocator<i8>))).0), c"UnicodePropertyEscapeCodeSize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2755)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2755), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2755), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestWithContextUnicodePropertyEscapeCodeSizeTest>(TestFactoryImpl::<RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest>::new_regexp_test_with_context_unicode_property_escape_code_size_test())).0).release().cast())
    };
}

pub const MAX_SIZE: i32 = 200 * KB;

pub const IS_NOT_LATIN1: bool = false;

impl RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_WITH_CONTEXT_UNICODE_PROPERTY_ESCAPE_CODE_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextUnicodePropertyEscapeCodeSizeTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest),
    pub delete: unsafe fn(*mut RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest),
    pub set_up: unsafe fn(*mut RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest),
    pub tear_down: unsafe fn(*mut RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest),
    pub test_body: unsafe fn(*mut RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest),
    pub setup:
        unsafe fn(*mut RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_WITH_CONTEXT_UNICODE_PROPERTY_ESCAPE_CODE_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContextUnicodePropertyEscapeCodeSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestWithContextUnicodePropertyEscapeCodeSizeTestVtable {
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
pub struct RegExpExecData {
    pub isolate: Ptr<Isolate>,
    pub regexp: Handle_2<JSRegExp>,
    pub subject: Handle_2<String>,
}

impl RegExpExecData {
    #[inline]
    pub unsafe fn new() -> Self { Self { isolate: Ptr::null(), regexp: Handle_2::new(), subject: Handle_2::new() } }
}

pub unsafe fn regexp_exec(d: Ptr<RegExpExecData>) -> DirectHandle<Object, Handle<Object>> {
    RegExp::exec_single(
        d.isolate,
        DirectHandle::from_handle(d.regexp),
        DirectHandle::from_handle(d.subject),
        0,
        DirectHandle::from_handle(d.isolate.regexp_last_match_info()),
    )
    .to_handle_checked_2()
}

pub unsafe fn reenter_regexp(isolate: Ptr<v8_isolate::Isolate>, data: Ptr<rt::c_void>) {
    let d = data.cast::<RegExpExecData>();
    let result = regexp_exec(d);
    check!(is_null_object(result.deref_object()), c"IsNull(*result)");
}

pub unsafe fn reenter_regexp_plain(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) {
    reenter_regexp(Ptr::new(p0), Ptr::new(p1))
}

/// Tests reentrant irregexp calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextRegExpInterruptReentrantExecutionTest {
    pub base: TestWithContext,
}

rt::derives!(RegExpTestWithContextRegExpInterruptReentrantExecutionTest, base: TestWithContext);

impl RegExpTestWithContextRegExpInterruptReentrantExecutionTest {
    pub unsafe fn test_body(&self) {
        check!(!V8_FLAGS.jitless.to_value(), c"!v8_flags.jitless");
        V8_FLAGS.regexp_tier_up.set(false); // Enter irregexp, not the interpreter.
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let mut d = RegExpExecData::new();
        d.isolate = TestWithIsolate::isolate(self).cast();
        d.regexp = Utils::open_handle_regexp(
            Ptr::to(&mut v8_regexp::RegExp::make(
                self.context(),
                TestWithIsolate::new_string(self, c"(a*)*x".p()),
                v8_regexp::RegExp::NONE,
            ))
            .to_local_checked()
            .deref(),
        );
        d.subject = Utils::open_handle_ptr(TestWithIsolate::new_string(self, c"aaaa".p()).deref());
        TestWithIsolate::isolate(self).request_interrupt(Some(reenter_regexp_plain), d.p().cast());
        let result = regexp_exec(d.p());
        check!(is_null_object(result.deref_object()), c"IsNull(*result)");
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_REGEXP_INTERRUPT_REENTRANT_EXECUTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_regexp_interrupt_reentrant_execution_test_test_info() {
    *REGEXP_TEST_WITH_CONTEXT_REGEXP_INTERRUPT_REENTRANT_EXECUTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTestWithContext".p(), rt::zeroed!(allocator<i8>))).0), c"RegExpInterruptReentrantExecution".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2805)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2805), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2805), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestWithContextRegExpInterruptReentrantExecutionTest>(TestFactoryImpl::<RegExpTestWithContextRegExpInterruptReentrantExecutionTest>::new_regexp_test_with_context_regexp_interrupt_reentrant_execution_test())).0).release().cast())
    };
}

impl RegExpTestWithContextRegExpInterruptReentrantExecutionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_WITH_CONTEXT_REGEXP_INTERRUPT_REENTRANT_EXECUTION_TEST_VTABLE));
        // Tests reentrant irregexp calls.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextRegExpInterruptReentrantExecutionTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContextRegExpInterruptReentrantExecutionTest),
    pub delete: unsafe fn(*mut RegExpTestWithContextRegExpInterruptReentrantExecutionTest),
    pub set_up: unsafe fn(*mut RegExpTestWithContextRegExpInterruptReentrantExecutionTest),
    pub tear_down: unsafe fn(*mut RegExpTestWithContextRegExpInterruptReentrantExecutionTest),
    pub test_body: unsafe fn(*mut RegExpTestWithContextRegExpInterruptReentrantExecutionTest),
    pub setup: unsafe fn(
        *mut RegExpTestWithContextRegExpInterruptReentrantExecutionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_WITH_CONTEXT_REGEXP_INTERRUPT_REENTRANT_EXECUTION_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContextRegExpInterruptReentrantExecutionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestWithContextRegExpInterruptReentrantExecutionTestVtable {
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
pub struct RegExpTestQuickCheckDeterminesPerfectlyTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RegExpTestQuickCheckDeterminesPerfectlyTest, base: InternalTestWithIsolate);

impl RegExpTestQuickCheckDeterminesPerfectlyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        // Create an EndNode to serve as the successor.
        let accept = zone.make_end_node(EndNodeAction::ACCEPT, Flags::<i32, i32, i32>::new(), zone);
        let check_determines_perfectly = move |ranges: Ptr<ZoneList<CharacterRange>>, is_one_byte: bool| -> bool {
            let node = TextNode::create_for_character_ranges(
                zone,
                ranges,
                false,
                accept.cast(),
                Flags::<i32, i32, i32>::new(),
            );
            rt::local!(
                compiler = Compiler::construct(
                    TestWithIsolate::i_isolate(self),
                    zone,
                    0,
                    Flags::<i32, i32, i32>::new(),
                    is_one_byte
                )
            );
            rt::local!(details = QuickCheckDetails::construct(1));
            node.get_quick_check_details(details, compiler, 0, false, Node::RECURSION_BUDGET);
            details.positions_mut(0).determines_perfectly
        };
        // 1. Singleton range 'a' (always perfect)
        {
            let ranges = zone.make(ZoneList::<CharacterRange>::new(1, zone));
            (*ranges).add(Ptr::to(&mut CharacterRange::singleton(b'a' as u32)), zone);
            expect_true_2!(
                check_determines_perfectly(ranges, true),
                c"../../test/unittests/regexp/regexp-unittest.cc",
                c"check_determines_perfectly(ranges, true)",
                2848
            );
        }
        // 2. Disjoint ranges containing 'a' and 'A' (perfect, differing in 1 bit:
        // 0x20)
        {
            let ranges = zone.make(ZoneList::<CharacterRange>::new(2, zone));
            (*ranges).add(Ptr::to(&mut CharacterRange::singleton(b'a' as u32)), zone);
            (*ranges).add(Ptr::to(&mut CharacterRange::singleton(b'A' as u32)), zone);
            expect_true_2!(
                check_determines_perfectly(ranges, true),
                c"../../test/unittests/regexp/regexp-unittest.cc",
                c"check_determines_perfectly(ranges, true)",
                2858
            );
        }
        // 3. Disjoint ranges 'a', 'A', 'b', 'B' (not perfect, zero bits = 3 (0x20,
        // 0x02, 0x01), combinations = 8, total = 4)
        {
            let ranges = zone.make(ZoneList::<CharacterRange>::new(4, zone));
            (*ranges).add(Ptr::to(&mut CharacterRange::singleton(b'a' as u32)), zone);
            (*ranges).add(Ptr::to(&mut CharacterRange::singleton(b'A' as u32)), zone);
            (*ranges).add(Ptr::to(&mut CharacterRange::singleton(b'b' as u32)), zone);
            (*ranges).add(Ptr::to(&mut CharacterRange::singleton(b'B' as u32)), zone);
            expect_false_2!(
                check_determines_perfectly(ranges, true),
                c"../../test/unittests/regexp/regexp-unittest.cc",
                c"check_determines_perfectly(ranges, true)",
                2870
            );
        }
        // 4. Non-canonical ranges that overlap but can be canonicalized into a
        // perfect check. E.g., 'a' and 'a' (redundant), or overlapping ranges like
        // [0, 2] and [1, 3] which canonicalize to [0, 3] (perfect, zero bits = 2)
        {
            let ranges = zone.make(ZoneList::<CharacterRange>::new(2, zone));
            (*ranges).add(Ptr::to(&mut CharacterRange::range(0, 2)), zone);
            (*ranges).add(Ptr::to(&mut CharacterRange::range(1, 3)), zone);
            // Canonicalized to [0, 3] (4 characters: 0, 1, 2, 3), zero bits = 2,
            // perfect! Without canonicalization, total_characters would be counted as 3
            // + 3 = 6, which != 4, and would fail determines_perfectly.
            expect_true_2!(
                check_determines_perfectly(ranges, true),
                c"../../test/unittests/regexp/regexp-unittest.cc",
                c"check_determines_perfectly(ranges, true)",
                2884
            );
        }
        // 5. Perfect single range [\x60-\x63] (diff = 3, contiguous block of trailing
        // 1s, starts at boundary)
        {
            let ranges = zone.make(ZoneList::<CharacterRange>::new(1, zone));
            (*ranges).add(Ptr::to(&mut CharacterRange::range(0x60, 0x63)), zone);
            expect_true_2!(
                check_determines_perfectly(ranges, true),
                c"../../test/unittests/regexp/regexp-unittest.cc",
                c"check_determines_perfectly(ranges, true)",
                2893
            );
        }
        // 6. Imperfect single range [\x61-\x62] (diff = 3, starts at incorrect
        // boundary, e.g. not aligned with block of 4)
        {
            let ranges = zone.make(ZoneList::<CharacterRange>::new(1, zone));
            (*ranges).add(Ptr::to(&mut CharacterRange::range(0x61, 0x62)), zone);
            expect_false_2!(
                check_determines_perfectly(ranges, true),
                c"../../test/unittests/regexp/regexp-unittest.cc",
                c"check_determines_perfectly(ranges, true)",
                2902
            );
        }
        // 7. Imperfect single range [\x60-\x62] (diff = 2, non-contiguous block of
        // trailing 1s, i.e. bit 0 is fixed)
        let ranges = zone.make(ZoneList::<CharacterRange>::new(1, zone));
        (*ranges).add(Ptr::to(&mut CharacterRange::range(0x60, 0x62)), zone);
        expect_false_2!(
            check_determines_perfectly(ranges, true),
            c"../../test/unittests/regexp/regexp-unittest.cc",
            c"check_determines_perfectly(ranges, true)",
            2911
        );
    }
}

pub static REGEXP_TEST_QUICK_CHECK_DETERMINES_PERFECTLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_quick_check_determines_perfectly_test_test_info() {
    *REGEXP_TEST_QUICK_CHECK_DETERMINES_PERFECTLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTest".p(), rt::zeroed!(allocator<i8>))).0), c"QuickCheckDeterminesPerfectly".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2824)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2824), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 2824), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestQuickCheckDeterminesPerfectlyTest>(TestFactoryImpl::<RegExpTestQuickCheckDeterminesPerfectlyTest>::new_regexp_test_quick_check_determines_perfectly_test())).0).release().cast())
    };
}

impl RegExpTestQuickCheckDeterminesPerfectlyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_QUICK_CHECK_DETERMINES_PERFECTLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestQuickCheckDeterminesPerfectlyTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestQuickCheckDeterminesPerfectlyTest),
    pub delete: unsafe fn(*mut RegExpTestQuickCheckDeterminesPerfectlyTest),
    pub set_up: unsafe fn(*mut RegExpTestQuickCheckDeterminesPerfectlyTest),
    pub tear_down: unsafe fn(*mut RegExpTestQuickCheckDeterminesPerfectlyTest),
    pub test_body: unsafe fn(*mut RegExpTestQuickCheckDeterminesPerfectlyTest),
    pub setup: unsafe fn(*mut RegExpTestQuickCheckDeterminesPerfectlyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_QUICK_CHECK_DETERMINES_PERFECTLY_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestQuickCheckDeterminesPerfectlyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestQuickCheckDeterminesPerfectlyTestVtable {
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

pub static ONE_BYTE_SUBJECT_STRING: rt::Const<[i8; 36]> =
    rt::Const::new(rt::chars(b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"));

pub static TWO_BYTE_SUBJECT_STRING: rt::Const<[u16; 36]> = rt::Const::new([
    0xCF80,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    b'a' as u16,
    0,
]);

pub const SUBJECT_STRING_LENGTH: i32 = (rt::len(ONE_BYTE_SUBJECT_STRING.p()) - 1) as i32;

const _: () = assert!(rt::len(ONE_BYTE_SUBJECT_STRING.p()) == rt::len(TWO_BYTE_SUBJECT_STRING.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteVectorResource {
    pub base: ExternalOneByteStringResource,
    pub data: Vector<i8>,
}

rt::derives!(OneByteVectorResource, base: ExternalOneByteStringResource);

impl OneByteVectorResource {
    #[inline]
    pub unsafe fn new(vector: Vector<i8>) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data: vector };
        this.vptr = Ptr::new(rt::table!(ONE_BYTE_VECTOR_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExternalOneByteStringResource::destroy(self); }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.data.length() as usize }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { self.data.begin() }

    #[inline]
    pub unsafe fn dispose(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteVectorResourceVtable {
    pub destroy: unsafe fn(*mut OneByteVectorResource),
    pub delete: unsafe fn(*mut OneByteVectorResource),
    pub is_cacheable: unsafe fn(*const OneByteVectorResource) -> bool,
    pub unaccount: unsafe fn(*mut OneByteVectorResource, *mut v8_isolate::Isolate),
    pub estimate_memory_usage: unsafe fn(*const OneByteVectorResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const OneByteVectorResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut OneByteVectorResource),
    pub lock: unsafe fn(*const OneByteVectorResource),
    pub unlock: unsafe fn(*const OneByteVectorResource),
    pub data: unsafe fn(*const OneByteVectorResource) -> *const i8,
    pub length: unsafe fn(*const OneByteVectorResource) -> usize,
}

pub static ONE_BYTE_VECTOR_RESOURCE_VTABLE: rt::Const<(rt::VTable<OneByteVectorResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OneByteVectorResourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { (*p0).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const i8 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UC16VectorResource {
    pub base: ExternalStringResource,
    pub data: Vector<u16>,
}

rt::derives!(UC16VectorResource, base: ExternalStringResource);

impl UC16VectorResource {
    #[inline]
    pub unsafe fn new(vector: Vector<u16>) -> Self {
        let mut this = Self { base: ExternalStringResource::new(), data: vector };
        this.vptr = Ptr::new(rt::table!(UC16_VECTOR_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExternalStringResource::destroy(self); }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.data.length() as usize }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u16> { self.data.begin() }

    #[inline]
    pub unsafe fn dispose(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UC16VectorResourceVtable {
    pub destroy: unsafe fn(*mut UC16VectorResource),
    pub delete: unsafe fn(*mut UC16VectorResource),
    pub is_cacheable: unsafe fn(*const UC16VectorResource) -> bool,
    pub unaccount: unsafe fn(*mut UC16VectorResource, *mut v8_isolate::Isolate),
    pub estimate_memory_usage: unsafe fn(*const UC16VectorResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const UC16VectorResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut UC16VectorResource),
    pub lock: unsafe fn(*const UC16VectorResource),
    pub unlock: unsafe fn(*const UC16VectorResource),
    pub data: unsafe fn(*const UC16VectorResource) -> *const u16,
    pub length: unsafe fn(*const UC16VectorResource) -> usize,
}

pub static UC16_VECTOR_RESOURCE_VTABLE: rt::Const<(rt::VTable<UC16VectorResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UC16VectorResourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { (*p0).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const u16 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

pub static ONE_BYTE_STRING_RESOURCE: rt::Global<OneByteVectorResource> = rt::Global::zeroed();

pub unsafe fn start_one_byte_string_resource() {
    *ONE_BYTE_STRING_RESOURCE.p().m() = OneByteVectorResource::new(Vector::with_data(
        ONE_BYTE_SUBJECT_STRING.p()[0].p(),
        SUBJECT_STRING_LENGTH as usize,
    ));
}

pub static TWO_BYTE_STRING_RESOURCE: rt::Global<UC16VectorResource> = rt::Global::zeroed();

pub unsafe fn start_two_byte_string_resource() {
    *TWO_BYTE_STRING_RESOURCE.p().m() =
        UC16VectorResource::new(Vector::with_data(TWO_BYTE_SUBJECT_STRING.p()[0].p(), SUBJECT_STRING_LENGTH as usize));
}

/// A regexp variant is compiled either to native code (the single-tier or
/// tiered-up pipeline) or to bytecode (--regexp-interpret-all, or before
/// tier-up in the two-tier pipeline). The transition test only cares whether a
/// variant of the given encoding exists, so accept either form.
pub unsafe fn has_compiled_latin1_variant(data: Tagged<IrRegExpData>) -> bool {
    data.has_latin1_code() || data.has_latin1_bytecode()
}

pub unsafe fn has_compiled_uc16_variant(data: Tagged<IrRegExpData>) -> bool {
    data.has_uc16_code() || data.has_uc16_bytecode()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptTest {
    /// Interrupt tests rely on quirks of the backtracking engine to trigger
    /// pattern execution long enough s.t. we can reliably trigger an interrupt
    /// while the regexp code is still executing.
    pub fallback_flag: FlagScope<bool>,
    pub i_thread: InterruptTestInterruptThread,
    pub isolate: Ptr<v8_isolate::Isolate>,
    pub context: Global<Context>,
    /// Coordinates between main and interrupt threads.
    pub sem: Semaphore,
    pub subject_string_handle: Persistent<v8_primitive::String>,
    pub regexp_handle: Persistent<v8_regexp::RegExp>,
    pub ran_test_body: AtomicBool,
    pub ran_to_completion: AtomicBool,
}

impl InterruptTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.regexp_handle.destroy();
        self.subject_string_handle.destroy();
        self.sem.destroy();
        self.context.destroy();
        self.i_thread.destroy();
        self.fallback_flag.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptTestInterruptThread {
    pub base: Thread,
    pub test_body_fn: Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
    pub test: Ptr<InterruptTest>,
}

rt::derives!(InterruptTestInterruptThread, base: Thread);

impl InterruptTestInterruptThread {
    #[inline]
    pub unsafe fn construct(&self, test: Ptr<InterruptTest>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"InterruptTest".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(INTERRUPT_TEST_INTERRUPT_THREAD_VTABLE));
        self.m().test = test;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::check!(self.test_body_fn.is_some(), v8_fatal, c"(test_body_fn_) != nullptr");
        // Wait for JS execution to start.
        self.test.sem.wait();
        // Sleep for a bit to allow irregexp execution to start up, then run the
        // test body.
        OS::sleep(TimeDelta::from_milliseconds(50));
        self.test.isolate.request_interrupt(Some(Self::run_test_body_plain), self.test.cast());
        self.test.isolate.request_interrupt(Some(InterruptTest::signal_semaphore_plain), self.test.cast());
        // Wait for the scheduled interrupt to signal.
        self.test.sem.wait();
        // Sleep again to resume irregexp execution, then terminate.
        OS::sleep(TimeDelta::from_milliseconds(50));
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.test.ran_to_completion,
            true,
            MEMORY_ORDER_SEQ_CST,
        );
        self.test.isolate.terminate_execution();
    }

    #[inline]
    pub unsafe fn run_test_body(isolate: Ptr<v8_isolate::Isolate>, data: Ptr<rt::c_void>) {
        let instance = data.cast::<InterruptTest>();
        rt::known(instance.i_thread.test_body_fn)(isolate.raw(), data.raw());
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &instance.ran_test_body,
            true,
            MEMORY_ORDER_SEQ_CST,
        );
    }

    pub unsafe fn run_test_body_plain(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) {
        Self::run_test_body(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn set_test_body(&self, callback: Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>) {
        self.m().test_body_fn = callback;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptTestInterruptThreadVtable {
    pub destroy: unsafe fn(*mut InterruptTestInterruptThread),
    pub delete: unsafe fn(*mut InterruptTestInterruptThread),
    pub run: unsafe fn(*mut InterruptTestInterruptThread),
    pub notify_started_and_dispatch: unsafe fn(*mut InterruptTestInterruptThread),
    pub dispatch: unsafe fn(*mut InterruptTestInterruptThread),
}

impl InterruptTest {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<v8_isolate::Isolate>, context: Local<Context>) {
        self.fallback_flag.construct(V8_FLAGS.p().enable_experimental_regexp_engine_on_excessive_backtracks.p(), false);
        self.i_thread.construct(self.p());
        self.m().isolate = isolate;
        self.m().context = Global::with_isolate(isolate, context);
        self.sem.construct(0);
        self.m().subject_string_handle = Persistent::<v8_primitive::String>::new();
        self.m().regexp_handle = Persistent::<v8_regexp::RegExp>::new();
        self.m().ran_test_body = AtomicBool::from_value(false);
        self.m().ran_to_completion = AtomicBool::from_value(false);
    }

    #[inline]
    pub unsafe fn run_test(&self, test_body_fn: Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        let re = Ptr::to(&mut v8_regexp::RegExp::make(
            self.context.get(self.isolate),
            v8_primitive::String::new_from_utf8_literal_with_type::<10, 10>(
                self.isolate,
                Ptr::new(rt::literal(b"((a*)*)*b\0")),
                NewStringType::Normal,
            ),
            v8_regexp::RegExp::NONE,
        ))
        .to_local_checked();
        self.regexp_handle.reset_with_isolate(self.isolate, re.p());
        self.i_thread.set_test_body(test_body_fn);
        check!(self.i_thread.start(), c"i_thread.Start()");
        self.test_body();
        self.i_thread.join();
    }

    #[inline]
    pub unsafe fn invoke_major_gc(isolate: Ptr<v8_isolate::Isolate>, data: Ptr<rt::c_void>) {
        let i_isolate = isolate.cast::<Isolate>();
        invoke_atomic_major_gc(i_isolate);
    }

    pub unsafe fn invoke_major_gc_plain(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) {
        Self::invoke_major_gc(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn make_subject_one_byte_external(isolate: Ptr<v8_isolate::Isolate>, data: Ptr<rt::c_void>) {
        let instance = data.cast::<Self>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let string = Local::make_persistent_base(isolate, instance.subject_string_handle.base.p());
        // Externalizing strings is disallowed during API interrupts, but simulate
        // an externalization below to keep testing irregexp's subject reload path.
        check!(
            !string.can_make_external(StringEncoding::ONE_BYTE_ENCODING),
            c"!string->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
        check!(
            !string
                .make_external_isolate_external_one_byte_string_resource(isolate, ONE_BYTE_STRING_RESOURCE.p().cast()),
            c"!string->MakeExternal(isolate, &one_byte_string_resource)"
        );
        let _pause_interrupt = rt::scoped(PauseApiInterruptScopeForTesting::new(instance.i_isolate()));
        check!(
            string.can_make_external(StringEncoding::ONE_BYTE_ENCODING),
            c"string->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
        check!(
            string
                .make_external_isolate_external_one_byte_string_resource(isolate, ONE_BYTE_STRING_RESOURCE.p().cast()),
            c"string->MakeExternal(isolate, &one_byte_string_resource)"
        );
    }

    pub unsafe fn make_subject_one_byte_external_plain(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) {
        Self::make_subject_one_byte_external(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn make_subject_two_byte_external(isolate: Ptr<v8_isolate::Isolate>, data: Ptr<rt::c_void>) {
        let instance = data.cast::<Self>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let string = Local::make_persistent_base(isolate, instance.subject_string_handle.base.p());
        // Externalizing strings is disallowed during API interrupts, but simulate
        // an externalization below to keep testing irregexp's subject reload path.
        check!(
            !string.can_make_external(StringEncoding::TWO_BYTE_ENCODING),
            c"!string->CanMakeExternal(v8::String::Encoding::TWO_BYTE_ENCODING)"
        );
        check!(
            !string.make_external_isolate(isolate, TWO_BYTE_STRING_RESOURCE.p().cast()),
            c"!string->MakeExternal(isolate, &two_byte_string_resource)"
        );
        let _pause_interrupt = rt::scoped(PauseApiInterruptScopeForTesting::new(instance.i_isolate()));
        check!(
            string.can_make_external(StringEncoding::TWO_BYTE_ENCODING),
            c"string->CanMakeExternal(v8::String::Encoding::TWO_BYTE_ENCODING)"
        );
        check!(
            string.make_external_isolate(isolate, TWO_BYTE_STRING_RESOURCE.p().cast()),
            c"string->MakeExternal(isolate, &two_byte_string_resource)"
        );
    }

    pub unsafe fn make_subject_two_byte_external_plain(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) {
        Self::make_subject_two_byte_external(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn two_byte_subject_to_one_byte(isolate: Ptr<v8_isolate::Isolate>, data: Ptr<rt::c_void>) {
        let instance = data.cast::<Self>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let i_isolate = isolate.cast::<Isolate>();
        let re = instance.regexp_handle.get(isolate);
        let regexp = Utils::open_direct_handle_regexp(re.deref());
        // We executed on a two-byte subject so far, so we expect only a two-byte
        // variant to be present.
        let re_data = checked_cast_tagged::<IrRegExpData, _, Tagged<IrRegExpData>, CastTraitsIrRegExpData, _>(
            regexp.data(IsolateForSandbox::from_isolate(i_isolate)),
        );
        check!(!has_compiled_latin1_variant(re_data), c"!HasCompiledLatin1Variant(re_data)");
        check!(has_compiled_uc16_variant(re_data), c"HasCompiledUc16Variant(re_data)");
        // Transition the subject string to one-byte by internalizing it.
        // It already contains only one-byte characters.
        let string = instance.get_subject_string();
        check!(!string.is_one_byte(), c"!string->IsOneByte()");
        check!(string.contains_only_one_byte(), c"string->ContainsOnlyOneByte()");
        // make_thin is skipped during API interrupts, leaving the subject two-byte.
        string.internalize_string(isolate);
        check!(!string.is_one_byte(), c"!string->IsOneByte()");
        // Simulate a ThinString transition to keep testing irregexp's encoding
        // change recovery path.
        {
            let _pause_interrupt = rt::scoped(PauseApiInterruptScopeForTesting::new(i_isolate));
            string.internalize_string(isolate);
        }
        check!(string.is_one_byte(), c"string->IsOneByte()");
    }

    pub unsafe fn two_byte_subject_to_one_byte_plain(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) {
        Self::two_byte_subject_to_one_byte(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn iterate_stack(isolate: Ptr<v8_isolate::Isolate>, data: Ptr<rt::c_void>) {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let i_isolate = isolate.cast::<Isolate>();
        rt::object!(state = RegisterState::construct());
        state.m().pc = Ptr::null();
        state.m().fp = state.cast();
        state.m().sp = state.cast();
        rt::local!(
            it = StackFrameIteratorForProfilerForTesting::construct(
                i_isolate,
                state.pc.raw() as usize,
                state.fp.raw() as usize,
                state.sp.raw() as usize,
                state.lr.raw() as usize,
                i_isolate.js_entry_sp()
            )
        );
        while !it.done() {
            // Ideally we'd access the frame a bit (doesn't matter how); but this
            // iterator is very limited in what it may access, and prints run into
            // DCHECKs. So we can't do this:
            // it.frame()->Print(&accumulator, i::StackFrame::OVERVIEW,
            //                   frame_index++);
            it.advance();
        }
    }

    pub unsafe fn iterate_stack_plain(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) {
        Self::iterate_stack(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn set_one_byte_subject_string(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        let i_isolate = self.i_isolate();
        // The string must be in old space to support externalization.
        let i_one_byte_string = <DirectHandle<String>>::from_handle(
            i_isolate.factory().new_string_from_ascii_checked(ONE_BYTE_SUBJECT_STRING.p()[0].p(), AllocationType::Old),
        );
        self.set_subject_string(Utils::to_local_string(i_one_byte_string));
    }

    #[inline]
    pub unsafe fn set_two_byte_subject_string(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        let i_isolate = self.i_isolate();
        // The string must be in old space to support externalization.
        let i_two_byte_string = <DirectHandle<String>>::from_handle(
            i_isolate
                .factory()
                .new_string_from_two_byte(
                    Vector::with_data(TWO_BYTE_SUBJECT_STRING.p()[0].p(), SUBJECT_STRING_LENGTH as usize),
                    AllocationType::Old,
                )
                .to_handle_checked(),
        );
        self.set_subject_string(Utils::to_local_string(i_two_byte_string));
    }

    #[inline]
    pub unsafe fn set_subject_string(&self, subject: Local<v8_primitive::String>) {
        let context = self.context.get(self.isolate);
        Ptr::to(&mut context.global().set(
            context,
            Local::from_local(v8_primitive::String::new_from_utf8_literal_with_type::<15, 15>(
                self.isolate,
                Ptr::new(rt::literal(b"subject_string\0")),
                NewStringType::Normal,
            )),
            Local::from_local(subject),
        ))
        .from_just_move();
        self.subject_string_handle.reset_with_isolate(self.isolate, subject.p());
    }

    #[inline]
    pub unsafe fn get_subject_string(&self) -> Local<v8_primitive::String> {
        self.subject_string_handle.get(self.isolate)
    }

    #[inline]
    pub unsafe fn get_regexp(&self) -> Local<v8_regexp::RegExp> { self.regexp_handle.get(self.isolate) }

    #[inline]
    pub unsafe fn i_isolate(&self) -> Ptr<Isolate> { self.isolate.cast() }

    #[inline]
    pub unsafe fn signal_semaphore(isolate: Ptr<v8_isolate::Isolate>, data: Ptr<rt::c_void>) {
        data.cast::<Self>().sem.signal();
    }

    pub unsafe fn signal_semaphore_plain(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) {
        Self::signal_semaphore(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn test_body(&self) {
        check!(
            !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.ran_test_body, MEMORY_ORDER_SEQ_CST),
            c"!ran_test_body_.load()"
        );
        check!(
            !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.ran_to_completion, MEMORY_ORDER_SEQ_CST),
            c"!ran_to_completion_.load()"
        );
        rt::dcheck!(!self.subject_string_handle.base.base.is_empty());
        rt::object!(try_catch = TryCatch::construct(self.isolate));
        self.isolate.request_interrupt(Some(Self::signal_semaphore_plain), self.p().cast());
        let result = self
            .regexp_handle
            .get(self.isolate)
            .exec_v2(self.context.get(self.isolate), self.subject_string_handle.get(self.isolate));
        check!(result.is_empty(), c"result.IsEmpty()");
        check!(try_catch.has_terminated(), c"try_catch.HasTerminated()");
        check!(
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.ran_test_body, MEMORY_ORDER_SEQ_CST),
            c"ran_test_body_.load()"
        );
        check!(
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.ran_to_completion, MEMORY_ORDER_SEQ_CST),
            c"ran_to_completion_.load()"
        );
    }
}

impl InterruptTestInterruptThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }
}

pub static INTERRUPT_TEST_INTERRUPT_THREAD_VTABLE: rt::Const<(rt::VTable<InterruptTestInterruptThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InterruptTestInterruptThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

impl rt::Destroy for InterruptTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterruptTest) { InterruptTest::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextInterruptAndInvokeMajorGCTest {
    pub base: TestWithContext,
}

rt::derives!(RegExpTestWithContextInterruptAndInvokeMajorGCTest, base: TestWithContext);

impl RegExpTestWithContextInterruptAndInvokeMajorGCTest {
    pub unsafe fn test_body(&self) {
        // Move all movable objects on GC.
        rt::object!(compact_flag = FlagScope::<bool>::construct(V8_FLAGS.p().compact_on_every_full_gc.p(), true));
        rt::object!(test = InterruptTest::construct(TestWithIsolate::isolate(self), self.context()));
        test.set_one_byte_subject_string();
        test.run_test(Some(InterruptTest::invoke_major_gc_plain));
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_INVOKE_MAJOR_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_interrupt_and_invoke_major_gc_test_test_info() {
    *REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_INVOKE_MAJOR_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTestWithContext".p(), rt::zeroed!(allocator<i8>))).0), c"InterruptAndInvokeMajorGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3283)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 3283), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 3283), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestWithContextInterruptAndInvokeMajorGCTest>(TestFactoryImpl::<RegExpTestWithContextInterruptAndInvokeMajorGCTest>::new_regexp_test_with_context_interrupt_and_invoke_major_gc_test())).0).release().cast())
    };
}

impl RegExpTestWithContextInterruptAndInvokeMajorGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_INVOKE_MAJOR_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextInterruptAndInvokeMajorGCTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContextInterruptAndInvokeMajorGCTest),
    pub delete: unsafe fn(*mut RegExpTestWithContextInterruptAndInvokeMajorGCTest),
    pub set_up: unsafe fn(*mut RegExpTestWithContextInterruptAndInvokeMajorGCTest),
    pub tear_down: unsafe fn(*mut RegExpTestWithContextInterruptAndInvokeMajorGCTest),
    pub test_body: unsafe fn(*mut RegExpTestWithContextInterruptAndInvokeMajorGCTest),
    pub setup: unsafe fn(*mut RegExpTestWithContextInterruptAndInvokeMajorGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_INVOKE_MAJOR_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContextInterruptAndInvokeMajorGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestWithContextInterruptAndInvokeMajorGCTestVtable {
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
pub struct RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest {
    pub base: TestWithContext,
}

rt::derives!(RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest, base: TestWithContext);

impl RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest {
    pub unsafe fn test_body(&self) {
        rt::object!(test = InterruptTest::construct(TestWithIsolate::isolate(self), self.context()));
        test.set_one_byte_subject_string();
        test.run_test(Some(InterruptTest::make_subject_one_byte_external_plain));
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_MAKE_SUBJECT_ONE_BYTE_EXTERNAL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_interrupt_and_make_subject_one_byte_external_test_test_info() {
    *REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_MAKE_SUBJECT_ONE_BYTE_EXTERNAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTestWithContext".p(), rt::zeroed!(allocator<i8>))).0), c"InterruptAndMakeSubjectOneByteExternal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3291)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 3291), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 3291), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest>(TestFactoryImpl::<RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest>::new_regexp_test_with_context_interrupt_and_make_subject_one_byte_external_test())).0).release().cast())
    };
}

impl RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_MAKE_SUBJECT_ONE_BYTE_EXTERNAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest),
    pub delete: unsafe fn(*mut RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest),
    pub set_up: unsafe fn(*mut RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest),
    pub tear_down: unsafe fn(*mut RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest),
    pub test_body: unsafe fn(*mut RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest),
    pub setup: unsafe fn(
        *mut RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_MAKE_SUBJECT_ONE_BYTE_EXTERNAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTestVtable {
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
pub struct RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest {
    pub base: TestWithContext,
}

rt::derives!(RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest, base: TestWithContext);

impl RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest {
    pub unsafe fn test_body(&self) {
        rt::object!(test = InterruptTest::construct(TestWithIsolate::isolate(self), self.context()));
        test.set_two_byte_subject_string();
        test.run_test(Some(InterruptTest::make_subject_two_byte_external_plain));
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_MAKE_SUBJECT_TWO_BYTE_EXTERNAL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_interrupt_and_make_subject_two_byte_external_test_test_info() {
    *REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_MAKE_SUBJECT_TWO_BYTE_EXTERNAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTestWithContext".p(), rt::zeroed!(allocator<i8>))).0), c"InterruptAndMakeSubjectTwoByteExternal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3297)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 3297), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 3297), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest>(TestFactoryImpl::<RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest>::new_regexp_test_with_context_interrupt_and_make_subject_two_byte_external_test())).0).release().cast())
    };
}

impl RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_MAKE_SUBJECT_TWO_BYTE_EXTERNAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest),
    pub delete: unsafe fn(*mut RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest),
    pub set_up: unsafe fn(*mut RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest),
    pub tear_down: unsafe fn(*mut RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest),
    pub test_body: unsafe fn(*mut RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest),
    pub setup: unsafe fn(
        *mut RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_MAKE_SUBJECT_TWO_BYTE_EXTERNAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTestVtable {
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
pub struct RegExpTestWithContextInterruptAndIterateStackTest {
    pub base: TestWithContext,
}

rt::derives!(RegExpTestWithContextInterruptAndIterateStackTest, base: TestWithContext);

impl RegExpTestWithContextInterruptAndIterateStackTest {
    pub unsafe fn test_body(&self) {
        rt::object!(tier_up_flag = FlagScope::<bool>::construct(V8_FLAGS.p().regexp_tier_up.p(), false));
        rt::object!(test = InterruptTest::construct(TestWithIsolate::isolate(self), self.context()));
        test.set_one_byte_subject_string();
        test.run_test(Some(InterruptTest::iterate_stack_plain));
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_ITERATE_STACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_interrupt_and_iterate_stack_test_test_info() {
    *REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_ITERATE_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTestWithContext".p(), rt::zeroed!(allocator<i8>))).0), c"InterruptAndIterateStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3303)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 3303), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 3303), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestWithContextInterruptAndIterateStackTest>(TestFactoryImpl::<RegExpTestWithContextInterruptAndIterateStackTest>::new_regexp_test_with_context_interrupt_and_iterate_stack_test())).0).release().cast())
    };
}

impl RegExpTestWithContextInterruptAndIterateStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_ITERATE_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextInterruptAndIterateStackTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContextInterruptAndIterateStackTest),
    pub delete: unsafe fn(*mut RegExpTestWithContextInterruptAndIterateStackTest),
    pub set_up: unsafe fn(*mut RegExpTestWithContextInterruptAndIterateStackTest),
    pub tear_down: unsafe fn(*mut RegExpTestWithContextInterruptAndIterateStackTest),
    pub test_body: unsafe fn(*mut RegExpTestWithContextInterruptAndIterateStackTest),
    pub setup: unsafe fn(*mut RegExpTestWithContextInterruptAndIterateStackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_ITERATE_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContextInterruptAndIterateStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestWithContextInterruptAndIterateStackTestVtable {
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
pub struct RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest {
    pub base: TestWithContext,
}

rt::derives!(RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest, base: TestWithContext);

impl RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest {
    pub unsafe fn test_body(&self) {
        rt::object!(test = InterruptTest::construct(TestWithIsolate::isolate(self), self.context()));
        let i_iso = test.i_isolate();
        let _handle_scope = rt::scoped(handles::HandleScope::new(i_iso));
        // Internalize a one-byte copy of the two-byte string we are going to
        // internalize during the interrupt. This ensures that the two-byte string
        // transitions to a ThinString pointing to a one-byte string.
        let internalized_string = Ptr::to(&mut v8_primitive::String::new_from_utf8(
            TestWithIsolate::isolate(self),
            ONE_BYTE_SUBJECT_STRING.p()[1].p(),
            NewStringType::Internalized,
            SUBJECT_STRING_LENGTH - 1,
        ))
        .to_local_checked();
        check!(internalized_string.is_one_byte(), c"internalized_string->IsOneByte()");
        test.set_two_byte_subject_string();
        let string = test.get_subject_string();
        check!(!string.is_one_byte(), c"!string->IsOneByte()");
        // Set the subject string as a substring of the original subject (containing
        // only one-byte characters).
        let value = TestWithIsolate::run_js(self, c"subject_string = subject_string.substring(1)".p());
        test.set_subject_string(value.as_string());
        check!(test.get_subject_string().contains_only_one_byte(), c"test.GetSubjectString()->ContainsOnlyOneByte()");
        test.run_test(Some(InterruptTest::two_byte_subject_to_one_byte_plain));
        // After the test, we expect that a one-byte variant has been installed
        // during the interrupt.
        let regexp = Utils::open_direct_handle_regexp(test.get_regexp().deref());
        let data = checked_cast_tagged::<IrRegExpData, _, Tagged<IrRegExpData>, CastTraitsIrRegExpData, _>(
            regexp.data(IsolateForSandbox::from_isolate(i_iso)),
        );
        check!(has_compiled_latin1_variant(data), c"HasCompiledLatin1Variant(data)");
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_TRANSITION_SUBJECT_FROM_TWO_BYTE_TO_ONE_BYTE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_interrupt_and_transition_subject_from_two_byte_to_one_byte_test_test_info()
{
    *REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_TRANSITION_SUBJECT_FROM_TWO_BYTE_TO_ONE_BYTE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegExpTestWithContext".p(), rt::zeroed!(allocator<i8>))).0), c"InterruptAndTransitionSubjectFromTwoByteToOneByte".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regexp/regexp-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3311)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 3311), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/regexp/regexp-unittest.cc".p(), 3311), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest>(TestFactoryImpl::<RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest>::new_regexp_test_with_context_interrupt_and_transition_subject_from_two_byte_to_one_byte_test())).0).release().cast())
    };
}

impl RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_TRANSITION_SUBJECT_FROM_TWO_BYTE_TO_ONE_BYTE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTestVtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest),
    pub delete: unsafe fn(*mut RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest),
    pub set_up: unsafe fn(*mut RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest),
    pub tear_down: unsafe fn(*mut RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest),
    pub test_body: unsafe fn(*mut RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest),
    pub setup: unsafe fn(
        *mut RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_TRANSITION_SUBJECT_FROM_TWO_BYTE_TO_ONE_BYTE_TEST_VTABLE: rt::Const<
    (rt::VTable<RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTestVtable {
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
