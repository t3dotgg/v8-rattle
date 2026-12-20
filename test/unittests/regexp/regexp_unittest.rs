// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regexp/regexp-unittest.cc

use crate::imports::{
    add, add_with_end, close_over, construct_4, construct_copy_unicode_set, construct_from_i32, construct_with_start,
    contains, eq_unicode_set, get_root, strcmp, to_upper, u_fold_case_78,
};
use crate::include::{v8_isolate, v8_object, v8_primitive, v8_regexp};
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::{Global, Persistent, PersistentBase};
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, NewStringType,
    SharedMemoryUsageRecorder, StringEncoding, Utf8Value,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_unwinder::RegisterState;
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBaseBool, MEMORY_ORDER_SEQ_CST, atomic};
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
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::set::SetNodePtrAllocator_2;
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uset::USET_SIMPLE_CASE_INSENSITIVE;
use crate::lib::utility::LazySynthThreeWayComparatorNodePtr_2;
use crate::lib::vector::{VectorI32Allocator, VectorI32VectorAllocator, VectorNodePtrAllocator_4};
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::flags::{Flags, FlagsPropertyHandlerFlags};
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_4, check_lt_2, check_not_null, check_null, cmp_eq_impl_bool,
    cmp_eq_impl_i32_2, cmp_lt_impl, unreachable, v8_fatal,
};
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, Vector, one_byte_vector};
use crate::src::codegen::label::Label;
use crate::src::common::globals::{AllocationAlignment, AllocationType, NewJSObjectType};
use crate::src::copies::base::logging::{cmp_eq_impl_code_kind, cmp_eq_impl_map};
use crate::src::execution::frames::{StackFrameIteratorBase, StackFrameIteratorForProfilerForTesting};
use crate::src::execution::isolate::{Isolate, PauseApiInterruptScopeForTesting};
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{cast, checked_cast_tagged, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array::TrustedFixedArray;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{
    ByteArray, PrimitiveArrayBase, PrimitiveArrayBaseTrustedByteArray, TrustedByteArray,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp, JSRegExpFlag, RegExpData};
use crate::src::objects::objects::{CastTraitsIrRegExpData, Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_null_object;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::regexp::regexp::{CompilationTarget, CompileData, RegExp, RegExpCallOrigin};
use crate::src::regexp::regexp_ast::{
    CharacterRange, CharacterSet, StandardCharacterSet, TreeVtable, standard_character_set,
};
use crate::src::regexp::regexp_bytecode_generator::BytecodeGenerator;
use crate::src::regexp::regexp_bytecodes::{Bytecode, Bytecodes};
use crate::src::regexp::regexp_compiler::{Compiler, QuickCheckDetails, UnicodeRangeSplitter};
use crate::src::regexp::regexp_error::{Error, error_string};
use crate::src::regexp::regexp_flags::flag;
use crate::src::regexp::regexp_interpreter::{IrregexpInterpreter, IrregexpInterpreterResult};
use crate::src::regexp::regexp_macro_assembler::{
    NativeRegExpMacroAssembler, NativeRegExpMacroAssemblerResult, RegExpMacroAssembler, RegExpMacroAssemblerVtable,
    StackCheckFlag,
};
use crate::src::regexp::regexp_nodes::{
    ChoiceNode, EndNode, EndNodeAction, GuardedAlternative, Node, NodeVtable, SeqNode, TextNode,
};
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
use crate::test_::shared::copies::src::base::logging;
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_bytecode, cmp_eq_impl_error, cmp_eq_impl_irregexp_interpreter_result,
    cmp_eq_impl_native_regexp_macro_assembler_result, cmp_ne_impl_error,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_i32, cmp_helper_le_i32_i32, cmp_helper_ne_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_context, get_type_id_test_with_isolate_with_internal_isolate_mixin,
    get_type_id_test_with_native_context,
};
use crate::test_::unittests::heap::heap_utils::invoke_atomic_major_gc;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithInternalIsolateMixin, WithInternalIsolateMixinTestWithContext,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_ptr_mutrtcvoid_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolverTestWithContext, SuiteApiResolverTestWithIsolate, TestFactoryBase,
    TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub unsafe fn get_bytecode(bytecode_array: DirectHandle<TrustedByteArray>, i: i32) -> Bytecode {
    Bytecodes::from_byte(PrimitiveArrayBaseTrustedByteArray::get(
        bytecode_array.arrow().arrow().arrow() as *const PrimitiveArrayBaseTrustedByteArray,
        i,
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextConvertFlagsToStringTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl TestWithNativeContextConvertFlagsToStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::run_js(
            this as *mut WithInternalIsolateMixinTestWithContext,
            c"let regexp = new RegExp(/ab+c/ig);".as_ptr(),
        );
        let regexp = DirectHandle::<JSRegExp>::from_handle(WithInternalIsolateMixinTestWithContext::run_js_js_regexp(
            this as *mut WithInternalIsolateMixinTestWithContext,
            c"regexp".as_ptr(),
        ));
        let flags = DirectHandle::<String>::from_handle(WithInternalIsolateMixinTestWithContext::run_js_string(
            this as *mut WithInternalIsolateMixinTestWithContext,
            c"regexp.flags".as_ptr(),
        ));
        let converted_flags = JSRegExp::string_from_flags(
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            JSRegExp::flags(regexp.arrow().arrow().arrow()),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::equals_isolate(
                        WithInternalIsolateMixinTestWithContext::isolate(
                            this as *const WithInternalIsolateMixinTestWithContext
                        ),
                        flags,
                        converted_flags
                    )),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"String::Equals(isolate(), flags, converted_flags)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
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
        rt::temp!(t_4, UniquePtrTestWithNativeContextConvertFlagsToStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TestWithNativeContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConvertFlagsToString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    67,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                67,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                67,
            ),
            UniquePtrTestWithNativeContextConvertFlagsToStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TestWithNativeContextConvertFlagsToStringTest>>(TestFactoryImplVtable::<TestWithNativeContextConvertFlagsToStringTest>::new_test_with_native_context_convert_flags_to_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithNativeContextConvertFlagsToStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: TestWithNativeContextConvertFlagsToStringTestVtable {
        destroy: TestWithNativeContextConvertFlagsToStringTest::destroy,
        delete: |p0| unsafe {
            TestWithNativeContextConvertFlagsToStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestWithNativeContextConvertFlagsToStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextConvertFlagsToStringNoFlagsTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl TestWithNativeContextConvertFlagsToStringNoFlagsTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::run_js(
            this as *mut WithInternalIsolateMixinTestWithContext,
            c"let regexp = new RegExp(/ab+c/);".as_ptr(),
        );
        let regexp = DirectHandle::<JSRegExp>::from_handle(WithInternalIsolateMixinTestWithContext::run_js_js_regexp(
            this as *mut WithInternalIsolateMixinTestWithContext,
            c"regexp".as_ptr(),
        ));
        let flags = DirectHandle::<String>::from_handle(WithInternalIsolateMixinTestWithContext::run_js_string(
            this as *mut WithInternalIsolateMixinTestWithContext,
            c"regexp.flags".as_ptr(),
        ));
        let converted_flags = JSRegExp::string_from_flags(
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            JSRegExp::flags(regexp.arrow().arrow().arrow()),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::equals_isolate(
                        WithInternalIsolateMixinTestWithContext::isolate(
                            this as *const WithInternalIsolateMixinTestWithContext
                        ),
                        flags,
                        converted_flags
                    )),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        82,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"String::Equals(isolate(), flags, converted_flags)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_NO_FLAGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_test_with_native_context_convert_flags_to_string_no_flags_test_test_info() {
    *TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_NO_FLAGS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTestWithNativeContextConvertFlagsToStringNoFlagsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TestWithNativeContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConvertFlagsToStringNoFlags".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    76,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                76,
            ),
            UniquePtrTestWithNativeContextConvertFlagsToStringNoFlagsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TestWithNativeContextConvertFlagsToStringNoFlagsTest>>(TestFactoryImplVtable::<TestWithNativeContextConvertFlagsToStringNoFlagsTest>::new_test_with_native_context_convert_flags_to_string_no_flags_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithNativeContextConvertFlagsToStringNoFlagsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_NO_FLAGS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: TestWithNativeContextConvertFlagsToStringNoFlagsTestVtable {
        destroy: TestWithNativeContextConvertFlagsToStringNoFlagsTest::destroy,
        delete: |p0| unsafe {
            TestWithNativeContextConvertFlagsToStringNoFlagsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestWithNativeContextConvertFlagsToStringNoFlagsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextConvertFlagsToStringAllFlagsTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl TestWithNativeContextConvertFlagsToStringAllFlagsTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::run_js(
            this as *mut WithInternalIsolateMixinTestWithContext,
            c"let regexp = new RegExp(/ab+c/dgimsuy);".as_ptr(),
        );
        let regexp = DirectHandle::<JSRegExp>::from_handle(WithInternalIsolateMixinTestWithContext::run_js_js_regexp(
            this as *mut WithInternalIsolateMixinTestWithContext,
            c"regexp".as_ptr(),
        ));
        let flags = DirectHandle::<String>::from_handle(WithInternalIsolateMixinTestWithContext::run_js_string(
            this as *mut WithInternalIsolateMixinTestWithContext,
            c"regexp.flags".as_ptr(),
        ));
        let converted_flags = JSRegExp::string_from_flags(
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            JSRegExp::flags(regexp.arrow().arrow().arrow()),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::equals_isolate(
                        WithInternalIsolateMixinTestWithContext::isolate(
                            this as *const WithInternalIsolateMixinTestWithContext
                        ),
                        flags,
                        converted_flags
                    )),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        91,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"String::Equals(isolate(), flags, converted_flags)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_ALL_FLAGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_test_with_native_context_convert_flags_to_string_all_flags_test_test_info() {
    *TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_ALL_FLAGS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTestWithNativeContextConvertFlagsToStringAllFlagsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TestWithNativeContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConvertFlagsToStringAllFlags".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                85,
            ),
            UniquePtrTestWithNativeContextConvertFlagsToStringAllFlagsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TestWithNativeContextConvertFlagsToStringAllFlagsTest>>(TestFactoryImplVtable::<TestWithNativeContextConvertFlagsToStringAllFlagsTest>::new_test_with_native_context_convert_flags_to_string_all_flags_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithNativeContextConvertFlagsToStringAllFlagsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const TEST_WITH_NATIVE_CONTEXT_CONVERT_FLAGS_TO_STRING_ALL_FLAGS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: TestWithNativeContextConvertFlagsToStringAllFlagsTestVtable {
        destroy: TestWithNativeContextConvertFlagsToStringAllFlagsTest::destroy,
        delete: |p0| unsafe {
            TestWithNativeContextConvertFlagsToStringAllFlagsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestWithNativeContextConvertFlagsToStringAllFlagsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn create_regexp_data(isolate: *mut Isolate, source: DirectHandle<String>) -> DirectHandle<RegExpData> {
    // All IrRegExpData field except original_source are unused for these tests.
    let flags = Flags::<JSRegExpFlag, u32, u32> { mask: 0, _of: std::marker::PhantomData };
    let capture_count: i32 = 0;
    let backtrack_limit = JSRegExp::NO_BACKTRACK_LIMIT;
    let bit_field: u32 = 0;
    Factory::new_ir_regexp_data(
        Isolate::factory(isolate),
        source,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        flags,
        capture_count,
        backtrack_limit,
        bit_field,
        DirectHandle::<TrustedFixedArray>::new(),
    )
}

pub unsafe fn check_parse(input: *const i8) -> bool {
    let isolate = v8_isolate::Isolate::get_current() as *mut Isolate;
    let _scope = rt::scoped(HandleScope::new(v8_isolate::Isolate::get_current()));
    rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"CheckParse".as_ptr()));
    let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        input,
        AllocationType::Young,
    ));
    let mut result = CompileData::new();
    let flags = FlagsPropertyHandlerFlags::new_2();
    Parser::parse_regexp_from_heap_string(isolate, zone, str_, flags, &raw mut result)
}

pub unsafe fn check_parse_eq(input: *const i8, expected: *const i8, unicode: bool) {
    let isolate = v8_isolate::Isolate::get_current() as *mut Isolate;
    let _scope = rt::scoped(HandleScope::new(v8_isolate::Isolate::get_current()));
    rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"CheckParseEq".as_ptr()));
    let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        input,
        AllocationType::Young,
    ));
    let mut result = CompileData::new();
    let mut flags = FlagsPropertyHandlerFlags::new_2();
    if unicode {
        FlagsPropertyHandlerFlags::bitor_assign(&raw mut flags, flag::UNICODE);
    }
    check!(
        Parser::parse_regexp_from_heap_string(isolate, zone, str_, flags, &raw mut result),
        c"regexp::Parser::ParseRegExpFromHeapString(isolate, &zone, str, flags, &result)"
    );
    check_not_null!(result.tree, c"(result.tree) != nullptr");
    let _cmp = cmp_eq_impl_error(Error::None, result.error);
    rt::check!(_cmp, v8_fatal, c"regexp::Error::kNone == result.error");
}

pub unsafe fn check_simple(input: *const i8) -> bool {
    let isolate = v8_isolate::Isolate::get_current() as *mut Isolate;
    let _scope = rt::scoped(HandleScope::new(v8_isolate::Isolate::get_current()));
    rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"CheckSimple".as_ptr()));
    let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        input,
        AllocationType::Young,
    ));
    let mut result = CompileData::new();
    check!(
        Parser::parse_regexp_from_heap_string(isolate, zone, str_, FlagsPropertyHandlerFlags::new_2(), &raw mut result),
        c"regexp::Parser::ParseRegExpFromHeapString(isolate, &zone, str, {}, &result)"
    );
    check_not_null!(result.tree, c"(result.tree) != nullptr");
    let _cmp = cmp_eq_impl_error(Error::None, result.error);
    rt::check!(_cmp, v8_fatal, c"regexp::Error::kNone == result.error");
    result.simple
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinMaxPair {
    pub min_match: i32,
    pub max_match: i32,
}

pub unsafe fn check_min_max_match(input: *const i8) -> MinMaxPair {
    let isolate = v8_isolate::Isolate::get_current() as *mut Isolate;
    let _scope = rt::scoped(HandleScope::new(v8_isolate::Isolate::get_current()));
    rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"CheckMinMaxMatch".as_ptr()));
    let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        input,
        AllocationType::Young,
    ));
    let mut result = CompileData::new();
    check!(
        Parser::parse_regexp_from_heap_string(isolate, zone, str_, FlagsPropertyHandlerFlags::new_2(), &raw mut result),
        c"regexp::Parser::ParseRegExpFromHeapString(isolate, &zone, str, {}, &result)"
    );
    check_not_null!(result.tree, c"(result.tree) != nullptr");
    let _cmp = cmp_eq_impl_error(Error::None, result.error);
    rt::check!(_cmp, v8_fatal, c"regexp::Error::kNone == result.error");
    let min_match: i32 = ((**(result.tree as *const *const TreeVtable)).min_match)(result.tree);
    let max_match: i32 = ((**(result.tree as *const *const TreeVtable)).max_match)(result.tree);
    let pair = MinMaxPair { min_match, max_match };
    pair
}

macro_rules! check_min_max {
    ($_cmp:ident, $input:expr, $min:expr, $max:expr, $text:literal, $text_2:literal) => {
        let min_max = crate::test_::unittests::regexp::regexp_unittest::check_min_max_match($input);
        let $_cmp = crate::src::base::logging::cmp_eq_impl_i32($min, min_max.min_match);
        rt::check!($_cmp, crate::src::base::logging::v8_fatal, $text);
        let $_cmp = crate::src::base::logging::cmp_eq_impl_i32($max, min_max.max_match);
        rt::check!($_cmp, crate::src::base::logging::v8_fatal, $text_2);
    };
    ($_cmp:ident, $input:expr, $min:expr, $text:literal) => {
        let min_max = crate::test_::unittests::regexp::regexp_unittest::check_min_max_match($input);
        let $_cmp = crate::src::base::logging::cmp_eq_impl_i32($min, min_max.min_match);
        rt::check!($_cmp, crate::src::base::logging::v8_fatal, $text);
        let $_cmp = crate::src::base::logging::cmp_eq_impl_i32(
            crate::src::regexp::regexp_ast::Tree::INFINITY,
            min_max.max_match,
        );
        rt::check!($_cmp, crate::src::base::logging::v8_fatal, c"regexp::Tree::kInfinity == min_max.max_match");
    };
}
pub(crate) use check_min_max;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestParserTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestParserTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::check!(!check_parse(c"?".as_ptr()), v8_fatal, c"!CheckParse(\"?\")");
        check_parse_eq(c"abc".as_ptr(), c"'abc'".as_ptr(), false);
        check_parse_eq(rt::EMPTY.as_ptr(), c"%".as_ptr(), false);
        check_parse_eq(c"abc|def".as_ptr(), c"(| 'abc' 'def')".as_ptr(), false);
        check_parse_eq(c"abc|def|ghi".as_ptr(), c"(| 'abc' 'def' 'ghi')".as_ptr(), false);
        check_parse_eq(c"^xxx$".as_ptr(), c"(: @^i 'xxx' @$i)".as_ptr(), false);
        check_parse_eq(c"ab\\b\\d\\bcd".as_ptr(), c"(: 'ab' @b [0-9] @b 'cd')".as_ptr(), false);
        check_parse_eq(c"\\w|\\d".as_ptr(), c"(| [0-9 A-Z _ a-z] [0-9])".as_ptr(), false);
        check_parse_eq(c"a*".as_ptr(), c"(# 0 - g 'a')".as_ptr(), false);
        check_parse_eq(c"a*?".as_ptr(), c"(# 0 - n 'a')".as_ptr(), false);
        check_parse_eq(c"abc+".as_ptr(), c"(: 'ab' (# 1 - g 'c'))".as_ptr(), false);
        check_parse_eq(c"abc+?".as_ptr(), c"(: 'ab' (# 1 - n 'c'))".as_ptr(), false);
        check_parse_eq(c"xyz?".as_ptr(), c"(: 'xy' (# 0 1 g 'z'))".as_ptr(), false);
        check_parse_eq(c"xyz??".as_ptr(), c"(: 'xy' (# 0 1 n 'z'))".as_ptr(), false);
        check_parse_eq(c"xyz{0,1}".as_ptr(), c"(: 'xy' (# 0 1 g 'z'))".as_ptr(), false);
        check_parse_eq(c"xyz{0,1}?".as_ptr(), c"(: 'xy' (# 0 1 n 'z'))".as_ptr(), false);
        check_parse_eq(c"xyz{93}".as_ptr(), c"(: 'xy' (# 93 93 g 'z'))".as_ptr(), false);
        check_parse_eq(c"xyz{93}?".as_ptr(), c"(: 'xy' (# 93 93 n 'z'))".as_ptr(), false);
        check_parse_eq(c"xyz{1,32}".as_ptr(), c"(: 'xy' (# 1 32 g 'z'))".as_ptr(), false);
        check_parse_eq(c"xyz{1,32}?".as_ptr(), c"(: 'xy' (# 1 32 n 'z'))".as_ptr(), false);
        check_parse_eq(c"xyz{1,}".as_ptr(), c"(: 'xy' (# 1 - g 'z'))".as_ptr(), false);
        check_parse_eq(c"xyz{1,}?".as_ptr(), c"(: 'xy' (# 1 - n 'z'))".as_ptr(), false);
        check_parse_eq(c"a\\fb\\nc\\rd\\te\\vf".as_ptr(), c"'a\\x0cb\\x0ac\\x0dd\\x09e\\x0bf'".as_ptr(), false);
        check_parse_eq(c"a\\nb\\bc".as_ptr(), c"(: 'a\\x0ab' @b 'c')".as_ptr(), false);
        check_parse_eq(c"(?:foo)".as_ptr(), c"(?: 'foo')".as_ptr(), false);
        check_parse_eq(c"(?: foo )".as_ptr(), c"(?: ' foo ')".as_ptr(), false);
        check_parse_eq(c"(foo|bar|baz)".as_ptr(), c"(^ (| 'foo' 'bar' 'baz'))".as_ptr(), false);
        check_parse_eq(c"foo|(bar|baz)|quux".as_ptr(), c"(| 'foo' (^ (| 'bar' 'baz')) 'quux')".as_ptr(), false);
        check_parse_eq(c"foo(?=bar)baz".as_ptr(), c"(: 'foo' (-> + 'bar') 'baz')".as_ptr(), false);
        check_parse_eq(c"foo(?!bar)baz".as_ptr(), c"(: 'foo' (-> - 'bar') 'baz')".as_ptr(), false);
        check_parse_eq(c"foo(?<=bar)baz".as_ptr(), c"(: 'foo' (<- + 'bar') 'baz')".as_ptr(), false);
        check_parse_eq(c"foo(?<!bar)baz".as_ptr(), c"(: 'foo' (<- - 'bar') 'baz')".as_ptr(), false);
        check_parse_eq(c"()".as_ptr(), c"(^ %)".as_ptr(), false);
        check_parse_eq(c"(?=)".as_ptr(), c"(-> + %)".as_ptr(), false);
        check_parse_eq(c"[]".as_ptr(), c"^[\\x00-\\u{10ffff}]".as_ptr(), false); // Doesn't compile on windows
        check_parse_eq(c"[^]".as_ptr(), c"[\\x00-\\u{10ffff}]".as_ptr(), false); // \uffff isn't in codepage 1252
        check_parse_eq(c"[x]".as_ptr(), c"[x]".as_ptr(), false);
        check_parse_eq(c"[xyz]".as_ptr(), c"[x y z]".as_ptr(), false);
        check_parse_eq(c"[a-zA-Z0-9]".as_ptr(), c"[a-z A-Z 0-9]".as_ptr(), false);
        check_parse_eq(c"[-123]".as_ptr(), c"[- 1 2 3]".as_ptr(), false);
        check_parse_eq(c"[^123]".as_ptr(), c"^[1 2 3]".as_ptr(), false);
        check_parse_eq(c"]".as_ptr(), c"']'".as_ptr(), false);
        check_parse_eq(c"}".as_ptr(), c"'}'".as_ptr(), false);
        check_parse_eq(c"[a-b-c]".as_ptr(), c"[a-b - c]".as_ptr(), false);
        check_parse_eq(c"[\\d]".as_ptr(), c"[0-9]".as_ptr(), false);
        check_parse_eq(c"[x\\dz]".as_ptr(), c"[x 0-9 z]".as_ptr(), false);
        check_parse_eq(c"[\\d-z]".as_ptr(), c"[0-9 - z]".as_ptr(), false);
        check_parse_eq(c"[\\d-\\d]".as_ptr(), c"[0-9 0-9 -]".as_ptr(), false);
        check_parse_eq(c"[z-\\d]".as_ptr(), c"[0-9 z -]".as_ptr(), false);
        // Control character outside character class.
        check_parse_eq(c"\\cj\\cJ\\ci\\cI\\ck\\cK".as_ptr(), c"'\\x0a\\x0a\\x09\\x09\\x0b\\x0b'".as_ptr(), false);
        check_parse_eq(c"\\c!".as_ptr(), c"'\\c!'".as_ptr(), false);
        check_parse_eq(c"\\c_".as_ptr(), c"'\\c_'".as_ptr(), false);
        check_parse_eq(c"\\c~".as_ptr(), c"'\\c~'".as_ptr(), false);
        check_parse_eq(c"\\c1".as_ptr(), c"'\\c1'".as_ptr(), false);
        // Control character inside character class.
        check_parse_eq(c"[\\c!]".as_ptr(), c"[\\ c !]".as_ptr(), false);
        check_parse_eq(c"[\\c_]".as_ptr(), c"[\\x1f]".as_ptr(), false);
        check_parse_eq(c"[\\c~]".as_ptr(), c"[\\ c ~]".as_ptr(), false);
        check_parse_eq(c"[\\ca]".as_ptr(), c"[\\x01]".as_ptr(), false);
        check_parse_eq(c"[\\cz]".as_ptr(), c"[\\x1a]".as_ptr(), false);
        check_parse_eq(c"[\\cA]".as_ptr(), c"[\\x01]".as_ptr(), false);
        check_parse_eq(c"[\\cZ]".as_ptr(), c"[\\x1a]".as_ptr(), false);
        check_parse_eq(c"[\\c1]".as_ptr(), c"[\\x11]".as_ptr(), false);
        check_parse_eq(c"[a\\]c]".as_ptr(), c"[a ] c]".as_ptr(), false);
        check_parse_eq(c"\\[\\]\\{\\}\\(\\)\\%\\^\\#\\ ".as_ptr(), c"'[]{}()%^# '".as_ptr(), false);
        check_parse_eq(c"[\\[\\]\\{\\}\\(\\)\\%\\^\\#\\ ]".as_ptr(), c"[[ ] { } ( ) % ^ #  ]".as_ptr(), false);
        check_parse_eq(c"\\0".as_ptr(), c"'\\x00'".as_ptr(), false);
        check_parse_eq(c"\\8".as_ptr(), c"'8'".as_ptr(), false);
        check_parse_eq(c"\\9".as_ptr(), c"'9'".as_ptr(), false);
        check_parse_eq(c"\\11".as_ptr(), c"'\\x09'".as_ptr(), false);
        check_parse_eq(c"\\11a".as_ptr(), c"'\\x09a'".as_ptr(), false);
        check_parse_eq(c"\\011".as_ptr(), c"'\\x09'".as_ptr(), false);
        check_parse_eq(c"\\00011".as_ptr(), c"'\\x0011'".as_ptr(), false);
        check_parse_eq(c"\\118".as_ptr(), c"'\\x098'".as_ptr(), false);
        check_parse_eq(c"\\111".as_ptr(), c"'I'".as_ptr(), false);
        check_parse_eq(c"\\1111".as_ptr(), c"'I1'".as_ptr(), false);
        check_parse_eq(c"(x)(x)(x)\\1".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 1))".as_ptr(), false);
        check_parse_eq(c"(x)(x)(x)\\2".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 2))".as_ptr(), false);
        check_parse_eq(c"(x)(x)(x)\\3".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 3))".as_ptr(), false);
        check_parse_eq(c"(x)(x)(x)\\4".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') '\\x04')".as_ptr(), false);
        check_parse_eq(c"(x)(x)(x)\\1*".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (# 0 - g (<- 1)))".as_ptr(), false);
        check_parse_eq(c"(x)(x)(x)\\2*".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (# 0 - g (<- 2)))".as_ptr(), false);
        check_parse_eq(c"(x)(x)(x)\\3*".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (# 0 - g (<- 3)))".as_ptr(), false);
        check_parse_eq(c"(x)(x)(x)\\4*".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (# 0 - g '\\x04'))".as_ptr(), false);
        check_parse_eq(
            c"(x)(x)(x)(x)(x)(x)(x)(x)(x)(x)\\10".as_ptr(),
            c"(: (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (<- 10))".as_ptr(),
            false,
        );
        check_parse_eq(
            c"(x)(x)(x)(x)(x)(x)(x)(x)(x)(x)\\11".as_ptr(),
            c"(: (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') '\\x09')".as_ptr(),
            false,
        );
        check_parse_eq(c"(a)\\1".as_ptr(), c"(: (^ 'a') (<- 1))".as_ptr(), false);
        check_parse_eq(c"(a\\1)".as_ptr(), c"(^ 'a')".as_ptr(), false);
        check_parse_eq(c"(\\1a)".as_ptr(), c"(^ 'a')".as_ptr(), false);
        check_parse_eq(c"(\\2)(\\1)".as_ptr(), c"(: (^ (<- 2)) (^ (<- 1)))".as_ptr(), false);
        check_parse_eq(c"(?=a)?a".as_ptr(), c"'a'".as_ptr(), false);
        check_parse_eq(c"(?=a){0,10}a".as_ptr(), c"'a'".as_ptr(), false);
        check_parse_eq(c"(?=a){1,10}a".as_ptr(), c"(: (-> + 'a') 'a')".as_ptr(), false);
        check_parse_eq(c"(?=a){9,10}a".as_ptr(), c"(: (-> + 'a') 'a')".as_ptr(), false);
        check_parse_eq(c"(?!a)?a".as_ptr(), c"'a'".as_ptr(), false);
        check_parse_eq(c"\\1(a)".as_ptr(), c"(: (<- 1) (^ 'a'))".as_ptr(), false);
        check_parse_eq(c"(?!(a))\\1".as_ptr(), c"(: (-> - (^ 'a')) (<- 1))".as_ptr(), false);
        check_parse_eq(c"(?!\\1(a\\1)\\1)\\1".as_ptr(), c"(: (-> - (: (<- 1) (^ 'a') (<- 1))) (<- 1))".as_ptr(), false);
        check_parse_eq(
            c"\\1\\2(a(?:\\1(b\\1\\2))\\2)\\1".as_ptr(),
            c"(: (<- 1) (<- 2) (^ (: 'a' (?: (^ 'b')) (<- 2))) (<- 1))".as_ptr(),
            false,
        );
        check_parse_eq(
            c"\\1\\2(a(?<=\\1(b\\1\\2))\\2)\\1".as_ptr(),
            c"(: (<- 1) (<- 2) (^ (: 'a' (<- + (^ 'b')) (<- 2))) (<- 1))".as_ptr(),
            false,
        );
        check_parse_eq(c"[\\0]".as_ptr(), c"[\\x00]".as_ptr(), false);
        check_parse_eq(c"[\\11]".as_ptr(), c"[\\x09]".as_ptr(), false);
        check_parse_eq(c"[\\11a]".as_ptr(), c"[\\x09 a]".as_ptr(), false);
        check_parse_eq(c"[\\011]".as_ptr(), c"[\\x09]".as_ptr(), false);
        check_parse_eq(c"[\\00011]".as_ptr(), c"[\\x00 1 1]".as_ptr(), false);
        check_parse_eq(c"[\\118]".as_ptr(), c"[\\x09 8]".as_ptr(), false);
        check_parse_eq(c"[\\111]".as_ptr(), c"[I]".as_ptr(), false);
        check_parse_eq(c"[\\1111]".as_ptr(), c"[I 1]".as_ptr(), false);
        check_parse_eq(c"\\x34".as_ptr(), c"'4'".as_ptr(), false);
        check_parse_eq(c"\\x60".as_ptr(), c"'`'".as_ptr(), false);
        check_parse_eq(c"\\x3z".as_ptr(), c"'x3z'".as_ptr(), false);
        check_parse_eq(c"\\c".as_ptr(), c"'\\c'".as_ptr(), false);
        check_parse_eq(c"\\u0034".as_ptr(), c"'4'".as_ptr(), false);
        check_parse_eq(c"\\u003z".as_ptr(), c"'u003z'".as_ptr(), false);
        check_parse_eq(c"foo[z]*".as_ptr(), c"(: 'foo' (# 0 - g [z]))".as_ptr(), false);
        check_parse_eq(c"^^^$$$\\b\\b\\b\\b".as_ptr(), c"(: @^i @^i @^i @$i @$i @$i @b @b @b @b)".as_ptr(), false);
        check_parse_eq(
            c"\\b\\b\\b\\b\\B\\B\\B\\B\\b\\b\\b\\b".as_ptr(),
            c"(: @b @b @b @b @B @B @B @B @b @b @b @b)".as_ptr(),
            false,
        );
        check_parse_eq(c"\\b\\B\\b".as_ptr(), c"(: @b @B @b)".as_ptr(), false);
        // Lookarounds are not simple Assertions and must not be merged.
        check_parse_eq(c"(?=a)(?=a)".as_ptr(), c"(: (-> + 'a') (-> + 'a'))".as_ptr(), false);
        // Unicode regexps
        check_parse_eq(c"\\u{12345}".as_ptr(), c"'\\ud808\\udf45'".as_ptr(), true);
        check_parse_eq(c"\\u{12345}\\u{23456}".as_ptr(), c"(! '\\ud808\\udf45' '\\ud84d\\udc56')".as_ptr(), true);
        check_parse_eq(c"\\u{12345}|\\u{23456}".as_ptr(), c"(| '\\ud808\\udf45' '\\ud84d\\udc56')".as_ptr(), true);
        check_parse_eq(c"\\u{12345}{3}".as_ptr(), c"(# 3 3 g '\\ud808\\udf45')".as_ptr(), true);
        check_parse_eq(c"\\u{12345}*".as_ptr(), c"(# 0 - g '\\ud808\\udf45')".as_ptr(), true);
        check_parse_eq(c"\\ud808\\udf45*".as_ptr(), c"(# 0 - g '\\ud808\\udf45')".as_ptr(), true);
        check_parse_eq(c"[\\ud808\\udf45-\\ud809\\udccc]".as_ptr(), c"[\\u{012345}-\\u{0124cc}]".as_ptr(), true);
        let _cmp = cmp_eq_impl_bool(false, check_simple(rt::EMPTY.as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"\")");
        let _cmp = cmp_eq_impl_bool(true, check_simple(c"a".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"true == CheckSimple(\"a\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a|b".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a|b\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a\\n".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\n\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"^a".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"^a\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a$".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a$\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a\\b!".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\b!\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a\\Bb".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\Bb\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a*".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a*\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a*?".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a*?\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a?".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a?\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a??".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a??\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a{0,1}?".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a{0,1}?\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a{1,1}?".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a{1,1}?\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a{1,2}?".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a{1,2}?\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a+?".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a+?\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"(a)".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"(a)\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"(a)\\1".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"(a)\\\\1\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"(\\1a)".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"(\\\\1a)\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"\\1(a)".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"\\\\1(a)\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a\\s".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\s\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a\\S".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\S\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a\\d".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\d\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a\\D".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\D\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a\\w".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\w\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a\\W".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\W\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a.".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a.\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a\\q".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a\\\\q\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a[a]".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a[a]\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a[^a]".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a[^a]\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a[a-z]".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a[a-z]\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a[\\q]".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a[\\\\q]\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a(?:b)".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a(?:b)\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a(?=b)".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a(?=b)\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"a(?!b)".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"a(?!b)\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"\\x60".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"\\\\x60\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"\\u0060".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"\\\\u0060\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"\\cA".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"\\\\cA\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"\\q".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"\\\\q\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"\\1112".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"\\\\1112\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"\\0".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"\\\\0\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"(a)\\1".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"(a)\\\\1\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"(?=a)?a".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"(?=a)?a\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"(?!a)?a\\1".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"(?!a)?a\\\\1\")");
        let _cmp = cmp_eq_impl_bool(false, check_simple(c"(?:(?=a))a\\1".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"false == CheckSimple(\"(?:(?=a))a\\\\1\")");
        check_parse_eq(c"a{}".as_ptr(), c"'a{}'".as_ptr(), false);
        check_parse_eq(c"a{,}".as_ptr(), c"'a{,}'".as_ptr(), false);
        check_parse_eq(c"a{".as_ptr(), c"'a{'".as_ptr(), false);
        check_parse_eq(c"a{z}".as_ptr(), c"'a{z}'".as_ptr(), false);
        check_parse_eq(c"a{1z}".as_ptr(), c"'a{1z}'".as_ptr(), false);
        check_parse_eq(c"a{12z}".as_ptr(), c"'a{12z}'".as_ptr(), false);
        check_parse_eq(c"a{12,".as_ptr(), c"'a{12,'".as_ptr(), false);
        check_parse_eq(c"a{12,3b".as_ptr(), c"'a{12,3b'".as_ptr(), false);
        check_parse_eq(c"{}".as_ptr(), c"'{}'".as_ptr(), false);
        check_parse_eq(c"{,}".as_ptr(), c"'{,}'".as_ptr(), false);
        check_parse_eq(c"{".as_ptr(), c"'{'".as_ptr(), false);
        check_parse_eq(c"{z}".as_ptr(), c"'{z}'".as_ptr(), false);
        check_parse_eq(c"{1z}".as_ptr(), c"'{1z}'".as_ptr(), false);
        check_parse_eq(c"{12z}".as_ptr(), c"'{12z}'".as_ptr(), false);
        check_parse_eq(c"{12,".as_ptr(), c"'{12,'".as_ptr(), false);
        check_parse_eq(c"{12,3b".as_ptr(), c"'{12,3b'".as_ptr(), false);
        check_min_max!(_cmp, c"a".as_ptr(), 1, 1, c"1 == min_max.min_match", c"1 == min_max.max_match");
        check_min_max!(_cmp, c"abc".as_ptr(), 3, 3, c"3 == min_max.min_match", c"3 == min_max.max_match");
        check_min_max!(_cmp, c"a[bc]d".as_ptr(), 3, 3, c"3 == min_max.min_match", c"3 == min_max.max_match");
        check_min_max!(_cmp, c"a|bc".as_ptr(), 1, 2, c"1 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"ab|c".as_ptr(), 1, 2, c"1 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"a||bc".as_ptr(), 0, 2, c"0 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"|".as_ptr(), 0, 0, c"0 == min_max.min_match", c"0 == min_max.max_match");
        check_min_max!(_cmp, c"(?:ab)".as_ptr(), 2, 2, c"2 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"(?:ab|cde)".as_ptr(), 2, 3, c"2 == min_max.min_match", c"3 == min_max.max_match");
        check_min_max!(_cmp, c"(?:ab)|cde".as_ptr(), 2, 3, c"2 == min_max.min_match", c"3 == min_max.max_match");
        check_min_max!(_cmp, c"(ab)".as_ptr(), 2, 2, c"2 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"(ab|cde)".as_ptr(), 2, 3, c"2 == min_max.min_match", c"3 == min_max.max_match");
        check_min_max!(_cmp, c"(ab)\\1".as_ptr(), 2, c"2 == min_max.min_match");
        check_min_max!(_cmp, c"(ab|cde)\\1".as_ptr(), 2, c"2 == min_max.min_match");
        check_min_max!(_cmp, c"(?:ab)?".as_ptr(), 0, 2, c"0 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"(?:ab)*".as_ptr(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"(?:ab)+".as_ptr(), 2, c"2 == min_max.min_match");
        check_min_max!(_cmp, c"a?".as_ptr(), 0, 1, c"0 == min_max.min_match", c"1 == min_max.max_match");
        check_min_max!(_cmp, c"a*".as_ptr(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"a+".as_ptr(), 1, c"1 == min_max.min_match");
        check_min_max!(_cmp, c"a??".as_ptr(), 0, 1, c"0 == min_max.min_match", c"1 == min_max.max_match");
        check_min_max!(_cmp, c"a*?".as_ptr(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"a+?".as_ptr(), 1, c"1 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a?)?".as_ptr(), 0, 1, c"0 == min_max.min_match", c"1 == min_max.max_match");
        check_min_max!(_cmp, c"(?:a*)?".as_ptr(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a+)?".as_ptr(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a?)+".as_ptr(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a*)+".as_ptr(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a+)+".as_ptr(), 1, c"1 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a?)*".as_ptr(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a*)*".as_ptr(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a+)*".as_ptr(), 0, c"0 == min_max.min_match");
        check_min_max!(_cmp, c"a{0}".as_ptr(), 0, 0, c"0 == min_max.min_match", c"0 == min_max.max_match");
        check_min_max!(_cmp, c"(?:a+){0}".as_ptr(), 0, 0, c"0 == min_max.min_match", c"0 == min_max.max_match");
        check_min_max!(_cmp, c"(?:a+){0,0}".as_ptr(), 0, 0, c"0 == min_max.min_match", c"0 == min_max.max_match");
        check_min_max!(_cmp, c"a*b".as_ptr(), 1, c"1 == min_max.min_match");
        check_min_max!(_cmp, c"a+b".as_ptr(), 2, c"2 == min_max.min_match");
        check_min_max!(_cmp, c"a*b|c".as_ptr(), 1, c"1 == min_max.min_match");
        check_min_max!(_cmp, c"a+b|c".as_ptr(), 1, c"1 == min_max.min_match");
        check_min_max!(_cmp, c"(?:a{5,1000000}){3,1000000}".as_ptr(), 15, c"15 == min_max.min_match");
        check_min_max!(_cmp, c"(?:ab){4,7}".as_ptr(), 8, 14, c"8 == min_max.min_match", c"14 == min_max.max_match");
        check_min_max!(_cmp, c"a\\bc".as_ptr(), 2, 2, c"2 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"a\\Bc".as_ptr(), 2, 2, c"2 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"a\\sc".as_ptr(), 3, 3, c"3 == min_max.min_match", c"3 == min_max.max_match");
        check_min_max!(_cmp, c"a\\Sc".as_ptr(), 3, 3, c"3 == min_max.min_match", c"3 == min_max.max_match");
        check_min_max!(_cmp, c"a(?=b)c".as_ptr(), 2, 2, c"2 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"a(?=bbb|bb)c".as_ptr(), 2, 2, c"2 == min_max.min_match", c"2 == min_max.max_match");
        check_min_max!(_cmp, c"a(?!bbb|bb)c".as_ptr(), 2, 2, c"2 == min_max.min_match", c"2 == min_max.max_match");
        check_parse_eq(c"(?<a>x)(?<b>x)(?<c>x)\\k<a>".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 1))".as_ptr(), true);
        check_parse_eq(c"(?<a>x)(?<b>x)(?<c>x)\\k<b>".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 2))".as_ptr(), true);
        check_parse_eq(c"(?<a>x)(?<b>x)(?<c>x)\\k<c>".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 3))".as_ptr(), true);
        check_parse_eq(c"(?<a>a)\\k<a>".as_ptr(), c"(: (^ 'a') (<- 1))".as_ptr(), true);
        check_parse_eq(c"(?<a>a\\k<a>)".as_ptr(), c"(^ 'a')".as_ptr(), true);
        check_parse_eq(c"(?<a>\\k<a>a)".as_ptr(), c"(^ 'a')".as_ptr(), true);
        check_parse_eq(c"(?<a>\\k<b>)(?<b>\\k<a>)".as_ptr(), c"(: (^ (<- 2)) (^ (<- 1)))".as_ptr(), true);
        check_parse_eq(c"\\k<a>(?<a>a)".as_ptr(), c"(: (<- 1) (^ 'a'))".as_ptr(), true);
        check_parse_eq(c"(?<\\u{03C0}>a)".as_ptr(), c"(^ 'a')".as_ptr(), true);
        check_parse_eq(c"(?<\\u03C0>a)".as_ptr(), c"(^ 'a')".as_ptr(), true);
    }
}

pub static REGEXP_TEST_PARSER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_parser_test_test_info() {
    *REGEXP_TEST_PARSER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestParserTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Parser".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    194,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                194,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                194,
            ),
            UniquePtrRegExpTestParserTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestParserTest>>(TestFactoryImplVtable::<
                    RegExpTestParserTest,
                >::new_regexp_test_parser_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestParserTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const REGEXP_TEST_PARSER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: RegExpTestParserTestVtable {
            destroy: RegExpTestParserTest::destroy,
            delete: |p0| unsafe {
                RegExpTestParserTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RegExpTestParserTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestParserRegressionTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestParserRegressionTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_parse_eq(c"[A-Z$-][x]".as_ptr(), c"(! [A-Z $ -] [x])".as_ptr(), false);
        check_parse_eq(c"a{3,4*}".as_ptr(), c"(: 'a{3,' (# 0 - g '4') '}')".as_ptr(), false);
        check_parse_eq(c"{".as_ptr(), c"'{'".as_ptr(), false);
        check_parse_eq(c"a|".as_ptr(), c"(| 'a' %)".as_ptr(), false);
    }
}

pub static REGEXP_TEST_PARSER_REGRESSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_parser_regression_test_test_info() {
    *REGEXP_TEST_PARSER_REGRESSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestParserRegressionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ParserRegression".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    477,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                477,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                477,
            ),
            UniquePtrRegExpTestParserRegressionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestParserRegressionTest>>(
                    TestFactoryImplVtable::<RegExpTestParserRegressionTest>::new_regexp_test_parser_regression_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestParserRegressionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_PARSER_REGRESSION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: RegExpTestParserRegressionTestVtable {
            destroy: RegExpTestParserRegressionTest::destroy,
            delete: |p0| unsafe {
                RegExpTestParserRegressionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RegExpTestParserRegressionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn expect_error(input: *const i8, expected: *const i8, unicode: bool) {
    let isolate = v8_isolate::Isolate::get_current() as *mut Isolate;
    let _scope = rt::scoped(HandleScope::new(v8_isolate::Isolate::get_current()));
    rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"ExpectError".as_ptr()));
    let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        input,
        AllocationType::Young,
    ));
    let mut result = CompileData::new();
    let mut flags = FlagsPropertyHandlerFlags::new_2();
    if unicode {
        FlagsPropertyHandlerFlags::bitor_assign(&raw mut flags, flag::UNICODE);
    }
    check!(
        !Parser::parse_regexp_from_heap_string(isolate, zone, str_, flags, &raw mut result),
        c"!regexp::Parser::ParseRegExpFromHeapString(isolate, &zone, str, flags, &result)"
    );
    check_null!(result.tree, c"(result.tree) == nullptr");
    let _cmp = cmp_ne_impl_error(Error::None, result.error);
    rt::check!(_cmp, v8_fatal, c"regexp::Error::kNone != result.error");
    check_eq!(0, strcmp(expected, error_string(result.error)), c"0 == strcmp(expected, ErrorString(result.error))");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestErrorsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestErrorsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let end_backslash: *const i8 = c"\\ at end of pattern".as_ptr();
        expect_error(c"\\".as_ptr(), end_backslash, false);
        let unterminated_group: *const i8 = c"Unterminated group".as_ptr();
        expect_error(c"(foo".as_ptr(), unterminated_group, false);
        let invalid_group: *const i8 = c"Invalid group".as_ptr();
        expect_error(c"(?".as_ptr(), invalid_group, false);
        let unterminated_character_class: *const i8 = c"Unterminated character class".as_ptr();
        expect_error(c"[".as_ptr(), unterminated_character_class, false);
        expect_error(c"[a-".as_ptr(), unterminated_character_class, false);
        let nothing_to_repeat: *const i8 = c"Nothing to repeat".as_ptr();
        expect_error(c"*".as_ptr(), nothing_to_repeat, false);
        expect_error(c"?".as_ptr(), nothing_to_repeat, false);
        expect_error(c"+".as_ptr(), nothing_to_repeat, false);
        expect_error(c"{1}".as_ptr(), nothing_to_repeat, false);
        expect_error(c"{1,2}".as_ptr(), nothing_to_repeat, false);
        expect_error(c"{1,}".as_ptr(), nothing_to_repeat, false);
        // Check that we don't allow more than kMaxCapture captures
        let max_captures: i32 = 1 << 16; // Must match regexp::Parser::MAX_CAPTURES.
        let too_many_captures: *const i8 = c"Too many captures".as_ptr();
        rt::object!(os = basic_ostringstream::construct());
        let mut i: i32 = 0;
        while i <= max_captures {
            print_str(os as *mut basic_ostream, c"()".as_ptr());
            i += 1;
        }
        {
            rt::temp!(t, basic_string<i8>);
            basic_ostringstream::str(t.p(), os);
            expect_error(<basic_string<i8>>::c_str(t.live()), too_many_captures, false);
        }
        let invalid_capture_name: *const i8 = c"Invalid capture group name".as_ptr();
        expect_error(c"(?<>.)".as_ptr(), invalid_capture_name, true);
        expect_error(c"(?<1>.)".as_ptr(), invalid_capture_name, true);
        expect_error(c"(?<_%>.)".as_ptr(), invalid_capture_name, true);
        expect_error(c"\\k<a".as_ptr(), invalid_capture_name, true);
        let duplicate_capture_name: *const i8 = c"Duplicate capture group name".as_ptr();
        expect_error(c"(?<a>.)(?<a>.)".as_ptr(), duplicate_capture_name, true);
        let invalid_unicode_escape: *const i8 = c"Invalid Unicode escape".as_ptr();
        expect_error(c"(?<\\u{FISK}".as_ptr(), invalid_unicode_escape, true);
        let invalid_capture_referenced: *const i8 = c"Invalid named capture referenced".as_ptr();
        expect_error(c"\\k<a>".as_ptr(), invalid_capture_referenced, true);
        expect_error(c"(?<b>)\\k<a>".as_ptr(), invalid_capture_referenced, true);
        let invalid_named_reference: *const i8 = c"Invalid named reference".as_ptr();
        expect_error(c"\\ka".as_ptr(), invalid_named_reference, true);
    }
}

pub static REGEXP_TEST_ERRORS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_errors_test_test_info() {
    *REGEXP_TEST_ERRORS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestErrorsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Errors".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                502,
            ),
            UniquePtrRegExpTestErrorsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestErrorsTest>>(TestFactoryImplVtable::<
                    RegExpTestErrorsTest,
                >::new_regexp_test_errors_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestErrorsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const REGEXP_TEST_ERRORS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: RegExpTestErrorsTestVtable {
            destroy: RegExpTestErrorsTest::destroy,
            delete: |p0| unsafe {
                RegExpTestErrorsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RegExpTestErrorsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
            Isolate::allocator(v8_isolate::Isolate::get_current() as *mut Isolate),
            c"TestCharacterClassEscapes".as_ptr()
        )
    );
    let ranges = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(2, zone));
    CharacterRange::add_class_escape(c, ranges, false, zone);
    for i in 0..1u32 << 16 {
        let mut in_class = false;
        let mut j: i32 = 0;
        while !in_class && j < ZoneList::<CharacterRange>::length(ranges) {
            let range = ZoneList::<CharacterRange>::at(ranges, j);
            in_class = (*range).from() <= i && i <= (*range).to();
            j += 1;
        }
        check_eq_4!(rt::known(pred)(i), in_class, c"pred(i) == in_class");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestCharacterClassEscapesTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestCharacterClassEscapesTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_character_class_escapes(standard_character_set::NOT_LINE_TERMINATOR, Some(not_line_terminator));
        test_character_class_escapes(standard_character_set::DIGIT, Some(is_digit));
        test_character_class_escapes(standard_character_set::NOT_DIGIT, Some(not_digit));
        test_character_class_escapes(standard_character_set::WHITESPACE, Some(is_white_space_or_line_terminator));
        test_character_class_escapes(standard_character_set::NOT_WHITESPACE, Some(not_white_space_nor_line_termiantor));
        test_character_class_escapes(standard_character_set::WORD, Some(is_regexp_word));
        test_character_class_escapes(standard_character_set::NOT_WORD, Some(not_word));
    }
}

pub static REGEXP_TEST_CHARACTER_CLASS_ESCAPES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_character_class_escapes_test_test_info() {
    *REGEXP_TEST_CHARACTER_CLASS_ESCAPES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestCharacterClassEscapesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CharacterClassEscapes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    577,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                577,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                577,
            ),
            UniquePtrRegExpTestCharacterClassEscapesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestCharacterClassEscapesTest>>(TestFactoryImplVtable::<RegExpTestCharacterClassEscapesTest>::new_regexp_test_character_class_escapes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestCharacterClassEscapesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_CHARACTER_CLASS_ESCAPES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestCharacterClassEscapesTestVtable {
        destroy: RegExpTestCharacterClassEscapesTest::destroy,
        delete: |p0| unsafe {
            RegExpTestCharacterClassEscapesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestCharacterClassEscapesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn compile(
    input: *const i8,
    multiline: bool,
    unicode: bool,
    is_one_byte: bool,
    zone: *mut Zone,
) -> *mut Node {
    let isolate = v8_isolate::Isolate::get_current() as *mut Isolate;
    let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        input,
        AllocationType::Young,
    ));
    let mut compile_data = CompileData::new();
    compile_data.compilation_target = CompilationTarget::Native;
    let mut flags = FlagsPropertyHandlerFlags::new_2();
    if multiline {
        FlagsPropertyHandlerFlags::bitor_assign(&raw mut flags, flag::MULTILINE);
    }
    if unicode {
        FlagsPropertyHandlerFlags::bitor_assign(&raw mut flags, flag::UNICODE);
    }
    if !Parser::parse_regexp_from_heap_string(isolate, zone, str_, flags, &raw mut compile_data) {
        return std::ptr::null_mut::<Node>();
    }
    let pattern = DirectHandle::<String>::from_handle(
        Factory::new_string_from_utf8(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8>::from_s(input),
            AllocationType::Young,
        )
        .to_handle_checked(),
    );
    let sample_subject = DirectHandle::<String>::from_handle(
        Factory::new_string_from_utf8(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
            AllocationType::Young,
        )
        .to_handle_checked(),
    );
    let re_data = trusted_cast::<DirectHandle<RegExpData>, DirectHandle<IrRegExpData>, IrRegExpData, RegExpData>(
        Factory::new_ir_regexp_data(
            Isolate::factory(isolate),
            pattern,
            pattern,
            JSRegExp::as_js_regexp_flags(flags),
            compile_data.capture_count,
            JSRegExp::NO_BACKTRACK_LIMIT,
            0,
            DirectHandle::<TrustedFixedArray>::new(),
        ),
    );
    RegExp::compile_for_testing(
        isolate,
        zone,
        &raw mut compile_data,
        flags,
        pattern,
        sample_subject,
        re_data,
        is_one_byte,
    );
    compile_data.node
}

pub unsafe fn execute(input: *const i8, multiline: bool, unicode: bool, is_one_byte: bool) {
    let _scope = rt::scoped(HandleScope::new(v8_isolate::Isolate::get_current()));
    rt::object!(
        zone = Zone::construct(
            Isolate::allocator(v8_isolate::Isolate::get_current() as *mut Isolate),
            c"Execute".as_ptr()
        )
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
    pub unsafe fn construct(this: *mut Self) {
        (*this).scope = HandleScope::new(v8_isolate::Isolate::get_current());
        (*this).env = Context::make(
            v8_isolate::Isolate::get_current(),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::enter(Local::<Context>::arrow(&raw const (*this).env));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Context::exit(Local::<Context>::arrow(&raw const (*this).env));
        HandleScope::destroy(&raw mut (*this).scope);
    }
}

impl rt::Destroy for ContextInitializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextInitializer) { ContextInitializer::destroy(this) }
}

/// Create new JSRegExp object with only necessary fields (for this tests)
/// initialized.
pub unsafe fn create_js_regexp(
    source: DirectHandle<String>,
    code: DirectHandle<Code>,
    is_unicode: bool,
) -> DirectHandle<JSRegExp> {
    let isolate = v8_isolate::Isolate::get_current() as *mut Isolate;
    let factory = Isolate::factory(isolate);
    let constructor = DirectHandle::<JSFunction>::from_handle(Isolate::regexp_function(isolate));
    let regexp = DirectHandle::<JSRegExp>::from_handle(cast::<Handle<JSObject>, Handle<JSRegExp>, JSRegExp, JSObject>(
        Factory::new_js_object(
            factory,
            constructor,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ),
    ));
    JSRegExp::set_flags(
        regexp.arrow().arrow().arrow(),
        TaggedObject::from_tagged_impl(Smi::from_int(0).base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    Factory::set_regexp_irregexp_data(
        factory,
        regexp,
        source,
        source,
        <Flags<JSRegExpFlag, u32>>::new(),
        0,
        JSRegExp::NO_BACKTRACK_LIMIT,
        true as u32,
        DirectHandle::<TrustedFixedArray>::new(),
    );
    let data = trusted_cast::<Tagged<RegExpData>, Tagged<IrRegExpData>, IrRegExpData, RegExpData>(JSRegExp::data(
        regexp.arrow().arrow().arrow(),
        IsolateForSandbox::new::<Isolate>(isolate),
    ));
    let is_latin1 = !is_unicode;
    IrRegExpData::set_code(data.arrow(), is_latin1, code.deref());
    regexp
}

pub unsafe fn execute_js_regexp(
    regexp: Tagged<JSRegExp>,
    input: Tagged<String>,
    start_offset: i32,
    input_start: usize,
    input_end: usize,
    captures: *mut i32,
) -> NativeRegExpMacroAssemblerResult {
    // For testing, we don't bother to pass in the `captures` size. This is okay
    // as long as the caller knows what they're doing, and avoids having the
    // engine write OOB or exiting a global execution loop early.
    NativeRegExpMacroAssemblerResult::result(NativeRegExpMacroAssembler::execute_for_testing(
        input,
        start_offset,
        input_start as *mut u8,
        input_end as *mut u8,
        captures,
        CAPTURES_SIZE,
        v8_isolate::Isolate::get_current() as *mut Isolate,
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
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestMacroAssemblerNativeSuccessTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(m = RegExpMacroAssemblerX64::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1, 4));
        RegExpMacroAssemblerX64::succeed(m);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<1>(
            factory,
            rt::EMPTY.as_ptr() as *const [i8; 1],
            AllocationType::Young,
        ));
        let code_object = DirectHandle::<Object>::from_direct_handle_heap_object(RegExpMacroAssemblerX64::get_code(m, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let code = trusted_cast::<DirectHandle<Object>, DirectHandle<Code>, Code, Object>(code_object);
        let regexp = create_js_regexp(source, code, false);
        let mut captures: [i32; 4] = [42, 37, 87, 117];
        let input = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<7>(
            factory,
            rt::literal(b"foofoo\0"),
            AllocationType::Young,
        ));
        let seq_input = cast::<DirectHandle<String>, DirectHandle<SeqOneByteString>, SeqOneByteString, String>(input);
        let start_adr = SeqOneByteString::get_chars_address(seq_input.arrow().arrow().arrow());
        let result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String::length(seq_input.arrow().arrow().arrow() as *const String) as usize),
            &raw mut captures as *mut i32,
        );
        let _cmp = cmp_eq_impl_native_regexp_macro_assembler_result(NativeRegExpMacroAssemblerResult::SUCCESS, result);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        check_eq!(-1, captures[0], c"-1 == captures[0]");
        check_eq!(-1, captures[1], c"-1 == captures[1]");
        check_eq!(-1, captures[2], c"-1 == captures[2]");
        check_eq!(-1, captures[3], c"-1 == captures[3]");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SUCCESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_success_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SUCCESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestMacroAssemblerNativeSuccessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MacroAssemblerNativeSuccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    733,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                733,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                733,
            ),
            UniquePtrRegExpTestMacroAssemblerNativeSuccessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestMacroAssemblerNativeSuccessTest>>(TestFactoryImplVtable::<RegExpTestMacroAssemblerNativeSuccessTest>::new_regexp_test_macro_assembler_native_success_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestMacroAssemblerNativeSuccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SUCCESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestMacroAssemblerNativeSuccessTestVtable {
        destroy: RegExpTestMacroAssemblerNativeSuccessTest::destroy,
        delete: |p0| unsafe {
            RegExpTestMacroAssemblerNativeSuccessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestMacroAssemblerNativeSuccessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeSimpleTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestMacroAssemblerNativeSimpleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(m = RegExpMacroAssemblerX64::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1, 4));
        let mut fail = Label::new();
        let mut backtrack = Label::new();
        RegExpMacroAssemblerX64::push_backtrack(m, &raw mut fail);
        RegExpMacroAssemblerX64::check_not_at_start(m, 0, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            2,
            std::ptr::null_mut::<Label>(),
            true,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        RegExpMacroAssemblerX64::check_not_character(m, b'o' as u32, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            1,
            std::ptr::null_mut::<Label>(),
            false,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        RegExpMacroAssemblerX64::check_not_character(m, b'o' as u32, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            0,
            std::ptr::null_mut::<Label>(),
            false,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        RegExpMacroAssemblerX64::check_not_character(m, b'f' as u32, std::ptr::null_mut::<Label>());
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 0, 0);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 1, 3);
        RegExpMacroAssemblerX64::advance_current_position(m, 3);
        RegExpMacroAssemblerX64::push_backtrack(m, &raw mut backtrack);
        RegExpMacroAssemblerX64::succeed(m);
        RegExpMacroAssemblerX64::bind_jump_target(m, &raw mut backtrack);
        RegExpMacroAssemblerX64::backtrack(m);
        RegExpMacroAssemblerX64::bind_jump_target(m, &raw mut fail);
        RegExpMacroAssemblerX64::fail(m);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<5>(
            factory,
            rt::literal(b"^foo\0"),
            AllocationType::Young,
        ));
        let code_object = DirectHandle::<Object>::from_direct_handle_heap_object(RegExpMacroAssemblerX64::get_code(m, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let code = trusted_cast::<DirectHandle<Object>, DirectHandle<Code>, Code, Object>(code_object);
        let regexp = create_js_regexp(source, code, false);
        let mut captures: [i32; 4] = [42, 37, 87, 117];
        let mut input = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<7>(
            factory,
            rt::literal(b"foofoo\0"),
            AllocationType::Young,
        ));
        let mut seq_input =
            cast::<DirectHandle<String>, DirectHandle<SeqOneByteString>, SeqOneByteString, String>(input);
        let mut start_adr = SeqOneByteString::get_chars_address(seq_input.arrow().arrow().arrow());
        let mut result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String::length(input.arrow().arrow().arrow()) as usize),
            &raw mut captures as *mut i32,
        );
        let _cmp = cmp_eq_impl_native_regexp_macro_assembler_result(NativeRegExpMacroAssemblerResult::SUCCESS, result);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        check_eq!(0, captures[0], c"0 == captures[0]");
        check_eq!(3, captures[1], c"3 == captures[1]");
        check_eq!(-1, captures[2], c"-1 == captures[2]");
        check_eq!(-1, captures[3], c"-1 == captures[3]");
        input = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<10>(
            factory,
            rt::literal(b"barbarbar\0"),
            AllocationType::Young,
        ));
        seq_input = cast::<DirectHandle<String>, DirectHandle<SeqOneByteString>, SeqOneByteString, String>(input);
        start_adr = SeqOneByteString::get_chars_address(seq_input.arrow().arrow().arrow());
        result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String::length(input.arrow().arrow().arrow()) as usize),
            &raw mut captures as *mut i32,
        );
        let _cmp = cmp_eq_impl_native_regexp_macro_assembler_result(NativeRegExpMacroAssemblerResult::FAILURE, result);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::FAILURE == result");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SIMPLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_simple_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SIMPLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestMacroAssemblerNativeSimpleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MacroAssemblerNativeSimple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    764,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                764,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                764,
            ),
            UniquePtrRegExpTestMacroAssemblerNativeSimpleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestMacroAssemblerNativeSimpleTest>>(TestFactoryImplVtable::<RegExpTestMacroAssemblerNativeSimpleTest>::new_regexp_test_macro_assembler_native_simple_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestMacroAssemblerNativeSimpleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SIMPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestMacroAssemblerNativeSimpleTestVtable {
        destroy: RegExpTestMacroAssemblerNativeSimpleTest::destroy,
        delete: |p0| unsafe {
            RegExpTestMacroAssemblerNativeSimpleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestMacroAssemblerNativeSimpleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeSimpleUC16Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestMacroAssemblerNativeSimpleUC16Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(m = RegExpMacroAssemblerX64::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::UC16, 4));
        let mut fail = Label::new();
        let mut backtrack = Label::new();
        RegExpMacroAssemblerX64::push_backtrack(m, &raw mut fail);
        RegExpMacroAssemblerX64::check_not_at_start(m, 0, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            2,
            std::ptr::null_mut::<Label>(),
            true,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        RegExpMacroAssemblerX64::check_not_character(m, b'o' as u32, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            1,
            std::ptr::null_mut::<Label>(),
            false,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        RegExpMacroAssemblerX64::check_not_character(m, b'o' as u32, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            0,
            std::ptr::null_mut::<Label>(),
            false,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        RegExpMacroAssemblerX64::check_not_character(m, b'f' as u32, std::ptr::null_mut::<Label>());
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 0, 0);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 1, 3);
        RegExpMacroAssemblerX64::advance_current_position(m, 3);
        RegExpMacroAssemblerX64::push_backtrack(m, &raw mut backtrack);
        RegExpMacroAssemblerX64::succeed(m);
        RegExpMacroAssemblerX64::bind_jump_target(m, &raw mut backtrack);
        RegExpMacroAssemblerX64::backtrack(m);
        RegExpMacroAssemblerX64::bind_jump_target(m, &raw mut fail);
        RegExpMacroAssemblerX64::fail(m);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<5>(
            factory,
            rt::literal(b"^foo\0"),
            AllocationType::Young,
        ));
        let code_object = DirectHandle::<Object>::from_direct_handle_heap_object(RegExpMacroAssemblerX64::get_code(m, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let code = trusted_cast::<DirectHandle<Object>, DirectHandle<Code>, Code, Object>(code_object);
        let regexp = create_js_regexp(source, code, true);
        let mut captures: [i32; 4] = [42, 37, 87, 117];
        let mut input = DirectHandle::<String>::from_handle(
            Factory::new_string_from_two_byte(
                factory,
                ConstVector::<u16>::with_data(INPUT_DATA.p() as *const u16, 6),
                AllocationType::Young,
            )
            .to_handle_checked(),
        );
        let mut seq_input =
            cast::<DirectHandle<String>, DirectHandle<SeqTwoByteString>, SeqTwoByteString, String>(input);
        let mut start_adr = SeqTwoByteString::get_chars_address(seq_input.arrow().arrow().arrow());
        let mut result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String::length(input.arrow().arrow().arrow()) as usize),
            &raw mut captures as *mut i32,
        );
        let _cmp = cmp_eq_impl_native_regexp_macro_assembler_result(NativeRegExpMacroAssemblerResult::SUCCESS, result);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        check_eq!(0, captures[0], c"0 == captures[0]");
        check_eq!(3, captures[1], c"3 == captures[1]");
        check_eq!(-1, captures[2], c"-1 == captures[2]");
        check_eq!(-1, captures[3], c"-1 == captures[3]");
        input = DirectHandle::<String>::from_handle(
            Factory::new_string_from_two_byte(
                factory,
                ConstVector::<u16>::with_data(INPUT_DATA2.p() as *const u16, 9),
                AllocationType::Young,
            )
            .to_handle_checked(),
        );
        seq_input = cast::<DirectHandle<String>, DirectHandle<SeqTwoByteString>, SeqTwoByteString, String>(input);
        start_adr = SeqTwoByteString::get_chars_address(seq_input.arrow().arrow().arrow());
        result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String::length(input.arrow().arrow().arrow()).wrapping_mul(2) as usize),
            &raw mut captures as *mut i32,
        );
        let _cmp = cmp_eq_impl_native_regexp_macro_assembler_result(NativeRegExpMacroAssemblerResult::FAILURE, result);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::FAILURE == result");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SIMPLE_UC16_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_simple_uc16_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SIMPLE_UC16_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestMacroAssemblerNativeSimpleUC16Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MacroAssemblerNativeSimpleUC16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    821,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                821,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                821,
            ),
            UniquePtrRegExpTestMacroAssemblerNativeSimpleUC16Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestMacroAssemblerNativeSimpleUC16Test>>(TestFactoryImplVtable::<RegExpTestMacroAssemblerNativeSimpleUC16Test>::new_regexp_test_macro_assembler_native_simple_uc16_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_SIMPLE_UC16_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestMacroAssemblerNativeSimpleUC16TestVtable {
        destroy: RegExpTestMacroAssemblerNativeSimpleUC16Test::destroy,
        delete: |p0| unsafe {
            RegExpTestMacroAssemblerNativeSimpleUC16Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestMacroAssemblerNativeSimpleUC16Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeBacktrackTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestMacroAssemblerNativeBacktrackTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(m = RegExpMacroAssemblerX64::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1, 0));
        let mut fail = Label::new();
        let mut backtrack = Label::new();
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            10,
            &raw mut fail,
            true,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        RegExpMacroAssemblerX64::succeed(m);
        RegExpMacroAssemblerX64::bind_jump_target(m, &raw mut fail);
        RegExpMacroAssemblerX64::push_backtrack(m, &raw mut backtrack);
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            10,
            std::ptr::null_mut::<Label>(),
            true,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        RegExpMacroAssemblerX64::succeed(m);
        RegExpMacroAssemblerX64::bind_jump_target(m, &raw mut backtrack);
        RegExpMacroAssemblerX64::fail(m);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<11>(
            factory,
            rt::literal(b"..........\0"),
            AllocationType::Young,
        ));
        let code_object = DirectHandle::<Object>::from_direct_handle_heap_object(RegExpMacroAssemblerX64::get_code(m, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let code = trusted_cast::<DirectHandle<Object>, DirectHandle<Code>, Code, Object>(code_object);
        let regexp = create_js_regexp(source, code, false);
        let input = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<7>(
            factory,
            rt::literal(b"foofoo\0"),
            AllocationType::Young,
        ));
        let seq_input = cast::<DirectHandle<String>, DirectHandle<SeqOneByteString>, SeqOneByteString, String>(input);
        let start_adr = SeqOneByteString::get_chars_address(seq_input.arrow().arrow().arrow());
        let result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String::length(input.arrow().arrow().arrow()) as usize),
            std::ptr::null_mut::<i32>(),
        );
        let _cmp = cmp_eq_impl_native_regexp_macro_assembler_result(NativeRegExpMacroAssemblerResult::FAILURE, result);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::FAILURE == result");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACKTRACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_backtrack_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACKTRACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestMacroAssemblerNativeBacktrackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MacroAssemblerNativeBacktrack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    888,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                888,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                888,
            ),
            UniquePtrRegExpTestMacroAssemblerNativeBacktrackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestMacroAssemblerNativeBacktrackTest>>(TestFactoryImplVtable::<RegExpTestMacroAssemblerNativeBacktrackTest>::new_regexp_test_macro_assembler_native_backtrack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestMacroAssemblerNativeBacktrackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACKTRACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestMacroAssemblerNativeBacktrackTestVtable {
        destroy: RegExpTestMacroAssemblerNativeBacktrackTest::destroy,
        delete: |p0| unsafe {
            RegExpTestMacroAssemblerNativeBacktrackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestMacroAssemblerNativeBacktrackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(m = RegExpMacroAssemblerX64::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1, 4));
        let matched: i32 = 1;
        let label: i32 = 2;
        let backtrack: i32 = 3;
        let mut on_label = Label::new();
        let mut on_backtrack = Label::new();
        RegExpMacroAssemblerX64::push_backtrack(m, &raw mut on_backtrack);
        // All four characters as one word: bit 31 is bit 7 of the last character.
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            0,
            std::ptr::null_mut::<Label>(),
            true,
            4,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        RegExpMacroAssemblerX64::check_character_after_and(m, 0x80000000, 0x80000000, &raw mut on_label);
        // Two characters as a half-word: bit 15 is bit 7 of the second character.
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            0,
            std::ptr::null_mut::<Label>(),
            false,
            2,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        RegExpMacroAssemblerX64::check_not_character_after_and(m, 0, 0x8000, std::ptr::null_mut::<Label>());
        // Single characters.
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            0,
            std::ptr::null_mut::<Label>(),
            false,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        RegExpMacroAssemblerX64::check_not_character_after_and(m, 0, 0x80, std::ptr::null_mut::<Label>());
        RegExpMacroAssemblerX64::check_not_character_after_and(m, 1, 1, &raw mut on_label);
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            1,
            std::ptr::null_mut::<Label>(),
            false,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        RegExpMacroAssemblerX64::check_character_after_and(m, 0, 0x40, std::ptr::null_mut::<Label>());
        RegExpMacroAssemblerX64::check_character_after_and(m, 0x20, 0x20, &raw mut on_label);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 0, 0);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 1, 4);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 2, matched);
        RegExpMacroAssemblerX64::succeed(m);
        RegExpMacroAssemblerX64::bind(m, &raw mut on_label);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 2, label);
        RegExpMacroAssemblerX64::succeed(m);
        RegExpMacroAssemblerX64::bind_jump_target(m, &raw mut on_backtrack);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 2, backtrack);
        RegExpMacroAssemblerX64::succeed(m);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<5>(
            factory,
            rt::literal(b"....\0"),
            AllocationType::Young,
        ));
        let code_object = DirectHandle::<Object>::from_direct_handle_heap_object(RegExpMacroAssemblerX64::get_code(m, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let code = trusted_cast::<DirectHandle<Object>, DirectHandle<Code>, Code, Object>(code_object);
        let regexp = create_js_regexp(source, code, false);
        // 'a' (0x61) has bit 7 clear and bit 0 set, 'B' (0x42) has bit 6 set and
        // bit 5 clear, and no character has bit 7 set.
        let mut cases: [RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct; 7] = [
            RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct {
                input: c"aBcD".as_ptr(),
                exit: matched,
            },
            /* Bit 31 of the word set. */
            RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct {
                input: c"aBc\xc4".as_ptr(),
                exit: label,
            },
            /* Bit 15 of the half-word set. */
            RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct {
                input: c"a\xc2cD".as_ptr(),
                exit: backtrack,
            },
            /* Bit 7 of the first character set. */
            RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct {
                input: c"\xe1BcD".as_ptr(),
                exit: backtrack,
            },
            /* Bit 0 of the first character clear. */
            RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct {
                input: c"bBcD".as_ptr(),
                exit: label,
            },
            /* Bit 6 of the second character clear. */
            RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct {
                input: c"a\x02cD".as_ptr(),
                exit: backtrack,
            },
            /* Bit 5 of the second character set. */
            RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct {
                input: c"abcD".as_ptr(),
                exit: label,
            },
        ];
        for c in rt::each_in(&raw mut cases) {
            let input = DirectHandle::<String>::from_handle(
                FactoryBase::<Factory>::new_string_from_one_byte(
                    factory as *mut FactoryBase<Factory>,
                    one_byte_vector((*c).input),
                    AllocationType::Young,
                )
                .to_handle_checked(),
            );
            let seq_input =
                cast::<DirectHandle<String>, DirectHandle<SeqOneByteString>, SeqOneByteString, String>(input);
            let start_adr = SeqOneByteString::get_chars_address(seq_input.arrow().arrow().arrow());
            let mut captures: [i32; 4] = [42, 37, 87, 117];
            let result = execute_js_regexp(
                regexp.deref(),
                input.deref(),
                0,
                start_adr,
                start_adr.wrapping_add(String::length(input.arrow().arrow().arrow()) as usize),
                &raw mut captures as *mut i32,
            );
            let _cmp =
                cmp_eq_impl_native_regexp_macro_assembler_result(NativeRegExpMacroAssemblerResult::SUCCESS, result);
            rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
            check_eq!((*c).exit, captures[2], c"c.exit == captures[2]");
            check_eq!(
                if (*c).exit == matched { 0 } else { -1 },
                captures[0],
                c"c.exit == kMatched ? 0 : -1 == captures[0]"
            );
            check_eq!(
                if (*c).exit == matched { 4 } else { -1 },
                captures[1],
                c"c.exit == kMatched ? 4 : -1 == captures[1]"
            );
            check_eq!(-1, captures[3], c"-1 == captures[3]");
        }
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_CHECK_CHARACTER_AFTER_AND_SINGLE_BIT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_check_character_after_and_single_bit_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_CHECK_CHARACTER_AFTER_AND_SINGLE_BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MacroAssemblerNativeCheckCharacterAfterAndSingleBit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    929,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                929,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                929,
            ),
            UniquePtrRegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest>>(TestFactoryImplVtable::<RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest>::new_regexp_test_macro_assembler_native_check_character_after_and_single_bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestTestBodyStruct {
    pub input: *const i8,
    pub exit: i32,
}

impl RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_CHECK_CHARACTER_AFTER_AND_SINGLE_BIT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // A power-of-two mask compared against zero or against itself tests a single
        // bit of the loaded characters; arm64 folds each such check into tbz/tbnz.
        // Cover c == 0 and c == mask for both checks, with an explicit label and with
        // the implicit backtrack target, and bits above 7 through multi-character
        // loads. Every exit records itself in register 2 so the test can tell which
        // check fired.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTestVtable {
        destroy: RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest::destroy,
        delete: |p0| unsafe {
            RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestMacroAssemblerNativeCheckCharacterAfterAndSingleBitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(m = RegExpMacroAssemblerX64::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1, 4));
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 0, 0);
        RegExpMacroAssemblerX64::advance_current_position(m, 2);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 1, 0);
        let mut nomatch = Label::new();
        RegExpMacroAssemblerX64::check_not_back_reference(m, 0, false, &raw mut nomatch);
        RegExpMacroAssemblerX64::fail(m);
        RegExpMacroAssemblerX64::bind(m, &raw mut nomatch);
        RegExpMacroAssemblerX64::advance_current_position(m, 2);
        let mut missing_match = Label::new();
        RegExpMacroAssemblerX64::check_not_back_reference(m, 0, false, &raw mut missing_match);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 2, 0);
        RegExpMacroAssemblerX64::succeed(m);
        RegExpMacroAssemblerX64::bind(m, &raw mut missing_match);
        RegExpMacroAssemblerX64::fail(m);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<9>(
            factory,
            rt::literal(b"^(..)..\x01\0"),
            AllocationType::Young,
        ));
        let code_object = DirectHandle::<Object>::from_direct_handle_heap_object(RegExpMacroAssemblerX64::get_code(m, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let code = trusted_cast::<DirectHandle<Object>, DirectHandle<Code>, Code, Object>(code_object);
        let regexp = create_js_regexp(source, code, false);
        let input = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<7>(
            factory,
            rt::literal(b"fooofo\0"),
            AllocationType::Young,
        ));
        let seq_input = cast::<DirectHandle<String>, DirectHandle<SeqOneByteString>, SeqOneByteString, String>(input);
        let start_adr = SeqOneByteString::get_chars_address(seq_input.arrow().arrow().arrow());
        let mut output = rt::room!([i32; 4]);
        let result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String::length(input.arrow().arrow().arrow()) as usize),
            &raw mut output as *mut i32,
        );
        let _cmp = cmp_eq_impl_native_regexp_macro_assembler_result(NativeRegExpMacroAssemblerResult::SUCCESS, result);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        check_eq!(0, output[0], c"0 == output[0]");
        check_eq!(2, output[1], c"2 == output[1]");
        check_eq!(6, output[2], c"6 == output[2]");
        check_eq!(-1, output[3], c"-1 == output[3]");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REFERENCE_LATIN1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_back_reference_latin1_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REFERENCE_LATIN1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestMacroAssemblerNativeBackReferenceLATIN1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MacroAssemblerNativeBackReferenceLATIN1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1012,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1012,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1012,
            ),
            UniquePtrRegExpTestMacroAssemblerNativeBackReferenceLATIN1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test>>(TestFactoryImplVtable::<RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test>::new_regexp_test_macro_assembler_native_back_reference_latin1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REFERENCE_LATIN1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestMacroAssemblerNativeBackReferenceLATIN1TestVtable {
        destroy: RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test::destroy,
        delete: |p0| unsafe {
            RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestMacroAssemblerNativeBackReferenceLATIN1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeBackReferenceUC16Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestMacroAssemblerNativeBackReferenceUC16Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(m = RegExpMacroAssemblerX64::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::UC16, 4));
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 0, 0);
        RegExpMacroAssemblerX64::advance_current_position(m, 2);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 1, 0);
        let mut nomatch = Label::new();
        RegExpMacroAssemblerX64::check_not_back_reference(m, 0, false, &raw mut nomatch);
        RegExpMacroAssemblerX64::fail(m);
        RegExpMacroAssemblerX64::bind(m, &raw mut nomatch);
        RegExpMacroAssemblerX64::advance_current_position(m, 2);
        let mut missing_match = Label::new();
        RegExpMacroAssemblerX64::check_not_back_reference(m, 0, false, &raw mut missing_match);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 2, 0);
        RegExpMacroAssemblerX64::succeed(m);
        RegExpMacroAssemblerX64::bind(m, &raw mut missing_match);
        RegExpMacroAssemblerX64::fail(m);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<9>(
            factory,
            rt::literal(b"^(..)..\x01\0"),
            AllocationType::Young,
        ));
        let code_object = DirectHandle::<Object>::from_direct_handle_heap_object(RegExpMacroAssemblerX64::get_code(m, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let code = trusted_cast::<DirectHandle<Object>, DirectHandle<Code>, Code, Object>(code_object);
        let regexp = create_js_regexp(source, code, true);
        let input = DirectHandle::<String>::from_handle(
            Factory::new_string_from_two_byte(
                factory,
                ConstVector::<u16>::with_data(TEST_BODY_INPUT_DATA.p() as *const u16, 6),
                AllocationType::Young,
            )
            .to_handle_checked(),
        );
        let seq_input = cast::<DirectHandle<String>, DirectHandle<SeqTwoByteString>, SeqTwoByteString, String>(input);
        let start_adr = SeqTwoByteString::get_chars_address(seq_input.arrow().arrow().arrow());
        let mut output = rt::room!([i32; 4]);
        let result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String::length(input.arrow().arrow().arrow()).wrapping_mul(2) as usize),
            &raw mut output as *mut i32,
        );
        let _cmp = cmp_eq_impl_native_regexp_macro_assembler_result(NativeRegExpMacroAssemblerResult::SUCCESS, result);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        check_eq!(0, output[0], c"0 == output[0]");
        check_eq!(2, output[1], c"2 == output[1]");
        check_eq!(6, output[2], c"6 == output[2]");
        check_eq!(-1, output[3], c"-1 == output[3]");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REFERENCE_UC16_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_back_reference_uc16_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REFERENCE_UC16_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestMacroAssemblerNativeBackReferenceUC16Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MacroAssemblerNativeBackReferenceUC16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1056,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1056,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1056,
            ),
            UniquePtrRegExpTestMacroAssemblerNativeBackReferenceUC16Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestMacroAssemblerNativeBackReferenceUC16Test>>(TestFactoryImplVtable::<RegExpTestMacroAssemblerNativeBackReferenceUC16Test>::new_regexp_test_macro_assembler_native_back_reference_uc16_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_INPUT_DATA: rt::Const<[u16; 6]> =
    rt::Const::new([b'f' as u16, 0x2028, b'o' as u16, b'o' as u16, b'f' as u16, 0x2028]);

impl RegExpTestMacroAssemblerNativeBackReferenceUC16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REFERENCE_UC16_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestMacroAssemblerNativeBackReferenceUC16TestVtable {
        destroy: RegExpTestMacroAssemblerNativeBackReferenceUC16Test::destroy,
        delete: |p0| unsafe {
            RegExpTestMacroAssemblerNativeBackReferenceUC16Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestMacroAssemblerNativeBackReferenceUC16Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblernativeAtStartTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestMacroAssemblernativeAtStartTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(m = RegExpMacroAssemblerX64::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1, 0));
        let mut not_at_start = Label::new();
        let mut newline = Label::new();
        let mut fail = Label::new();
        RegExpMacroAssemblerX64::check_not_at_start(m, 0, &raw mut not_at_start);
        // Check that prevchar = '\n' and current = 'f'.
        RegExpMacroAssemblerX64::check_character(m, b'\n' as u32, &raw mut newline);
        RegExpMacroAssemblerX64::bind_jump_target(m, &raw mut fail);
        RegExpMacroAssemblerX64::fail(m);
        RegExpMacroAssemblerX64::bind(m, &raw mut newline);
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            0,
            &raw mut fail,
            true,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        RegExpMacroAssemblerX64::check_not_character(m, b'f' as u32, &raw mut fail);
        RegExpMacroAssemblerX64::succeed(m);
        RegExpMacroAssemblerX64::bind(m, &raw mut not_at_start);
        // Check that prevchar = 'o' and current = 'b'.
        let mut prevo = Label::new();
        RegExpMacroAssemblerX64::check_character(m, b'o' as u32, &raw mut prevo);
        RegExpMacroAssemblerX64::fail(m);
        RegExpMacroAssemblerX64::bind(m, &raw mut prevo);
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            0,
            &raw mut fail,
            true,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        RegExpMacroAssemblerX64::check_not_character(m, b'b' as u32, &raw mut fail);
        RegExpMacroAssemblerX64::succeed(m);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<8>(
            factory,
            rt::literal(b"(^f|ob)\0"),
            AllocationType::Young,
        ));
        let code_object = DirectHandle::<Object>::from_direct_handle_heap_object(RegExpMacroAssemblerX64::get_code(m, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let code = trusted_cast::<DirectHandle<Object>, DirectHandle<Code>, Code, Object>(code_object);
        let regexp = create_js_regexp(source, code, false);
        let input = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<7>(
            factory,
            rt::literal(b"foobar\0"),
            AllocationType::Young,
        ));
        let seq_input = cast::<DirectHandle<String>, DirectHandle<SeqOneByteString>, SeqOneByteString, String>(input);
        let start_adr = SeqOneByteString::get_chars_address(seq_input.arrow().arrow().arrow());
        let mut result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String::length(input.arrow().arrow().arrow()) as usize),
            std::ptr::null_mut::<i32>(),
        );
        let _cmp = cmp_eq_impl_native_regexp_macro_assembler_result(NativeRegExpMacroAssemblerResult::SUCCESS, result);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            3,
            start_adr.wrapping_add(3),
            start_adr.wrapping_add(String::length(input.arrow().arrow().arrow()) as usize),
            std::ptr::null_mut::<i32>(),
        );
        let _cmp = cmp_eq_impl_native_regexp_macro_assembler_result(NativeRegExpMacroAssemblerResult::SUCCESS, result);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLERNATIVE_AT_START_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assemblernative_at_start_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLERNATIVE_AT_START_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestMacroAssemblernativeAtStartTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MacroAssemblernativeAtStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1104,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1104,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1104,
            ),
            UniquePtrRegExpTestMacroAssemblernativeAtStartTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestMacroAssemblernativeAtStartTest>>(TestFactoryImplVtable::<RegExpTestMacroAssemblernativeAtStartTest>::new_regexp_test_macro_assemblernative_at_start_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestMacroAssemblernativeAtStartTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_MACRO_ASSEMBLERNATIVE_AT_START_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestMacroAssemblernativeAtStartTestVtable {
        destroy: RegExpTestMacroAssemblernativeAtStartTest::destroy,
        delete: |p0| unsafe {
            RegExpTestMacroAssemblernativeAtStartTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestMacroAssemblernativeAtStartTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeBackRefNoCaseTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestMacroAssemblerNativeBackRefNoCaseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(m = RegExpMacroAssemblerX64::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1, 4));
        let mut fail = Label::new();
        let mut succ = Label::new();
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 0, 0);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 2, 0);
        RegExpMacroAssemblerX64::advance_current_position(m, 3);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 3, 0);
        RegExpMacroAssemblerX64::check_not_back_reference_ignore_case(m, 2, false, false, &raw mut fail); // Match "AbC".
        RegExpMacroAssemblerX64::check_not_back_reference_ignore_case(m, 2, false, false, &raw mut fail); // Match "ABC".
        let mut expected_fail = Label::new();
        RegExpMacroAssemblerX64::check_not_back_reference_ignore_case(m, 2, false, false, &raw mut expected_fail);
        RegExpMacroAssemblerX64::bind_jump_target(m, &raw mut fail);
        RegExpMacroAssemblerX64::fail(m);
        RegExpMacroAssemblerX64::bind(m, &raw mut expected_fail);
        RegExpMacroAssemblerX64::advance_current_position(m, 3); // Skip "xYz"
        RegExpMacroAssemblerX64::check_not_back_reference_ignore_case(m, 2, false, false, &raw mut succ);
        RegExpMacroAssemblerX64::fail(m);
        RegExpMacroAssemblerX64::bind(m, &raw mut succ);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 1, 0);
        RegExpMacroAssemblerX64::succeed(m);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<22>(
            factory,
            rt::literal(b"^(abc)\x01\x01(?!\x01)...(?!\x01)\0"),
            AllocationType::Young,
        ));
        let code_object = DirectHandle::<Object>::from_direct_handle_heap_object(RegExpMacroAssemblerX64::get_code(m, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let code = trusted_cast::<DirectHandle<Object>, DirectHandle<Code>, Code, Object>(code_object);
        let regexp = create_js_regexp(source, code, false);
        let input = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<15>(
            factory,
            rt::literal(b"aBcAbCABCxYzab\0"),
            AllocationType::Young,
        ));
        let seq_input = cast::<DirectHandle<String>, DirectHandle<SeqOneByteString>, SeqOneByteString, String>(input);
        let start_adr = SeqOneByteString::get_chars_address(seq_input.arrow().arrow().arrow());
        let mut output = rt::room!([i32; 4]);
        let result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String::length(input.arrow().arrow().arrow()) as usize),
            &raw mut output as *mut i32,
        );
        let _cmp = cmp_eq_impl_native_regexp_macro_assembler_result(NativeRegExpMacroAssemblerResult::SUCCESS, result);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        check_eq!(0, output[0], c"0 == output[0]");
        check_eq!(12, output[1], c"12 == output[1]");
        check_eq!(0, output[2], c"0 == output[2]");
        check_eq!(3, output[3], c"3 == output[3]");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REF_NO_CASE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_back_ref_no_case_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REF_NO_CASE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestMacroAssemblerNativeBackRefNoCaseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MacroAssemblerNativeBackRefNoCase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1154,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1154,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1154,
            ),
            UniquePtrRegExpTestMacroAssemblerNativeBackRefNoCaseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestMacroAssemblerNativeBackRefNoCaseTest>>(TestFactoryImplVtable::<RegExpTestMacroAssemblerNativeBackRefNoCaseTest>::new_regexp_test_macro_assembler_native_back_ref_no_case_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestMacroAssemblerNativeBackRefNoCaseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_BACK_REF_NO_CASE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestMacroAssemblerNativeBackRefNoCaseTestVtable {
        destroy: RegExpTestMacroAssemblerNativeBackRefNoCaseTest::destroy,
        delete: |p0| unsafe {
            RegExpTestMacroAssemblerNativeBackRefNoCaseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestMacroAssemblerNativeBackRefNoCaseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeRegistersTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestMacroAssemblerNativeRegistersTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(m = RegExpMacroAssemblerX64::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1, 6));
        let mut foo_chars: [u16; 3] = [b'f' as u16, b'o' as u16, b'o' as u16];
        ConstVector::<u16>::with_data(&raw mut foo_chars as *const u16, 3);
        let mut fail = Label::new();
        let mut backtrack = Label::new();
        RegExpMacroAssemblerX64::write_current_position_to_register(m, TestBodyRegisters::out1 as i32, 0); // Output: [0]
        RegExpMacroAssemblerX64::push_register(m, TestBodyRegisters::out1 as i32, StackCheckFlag::NoStackLimitCheck);
        RegExpMacroAssemblerX64::push_backtrack(m, &raw mut backtrack);
        RegExpMacroAssemblerX64::write_stack_pointer_to_register(m, TestBodyRegisters::sp as i32);
        // Fill stack and registers
        RegExpMacroAssemblerX64::advance_current_position(m, 2);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, TestBodyRegisters::out1 as i32, 0);
        RegExpMacroAssemblerX64::push_register(m, TestBodyRegisters::out1 as i32, StackCheckFlag::NoStackLimitCheck);
        RegExpMacroAssemblerX64::push_backtrack(m, &raw mut fail);
        // Drop backtrack stack frames.
        RegExpMacroAssemblerX64::read_stack_pointer_from_register(m, TestBodyRegisters::sp as i32);
        // And take the first backtrack (to &backtrack)
        RegExpMacroAssemblerX64::backtrack(m);
        RegExpMacroAssemblerX64::push_current_position(m);
        RegExpMacroAssemblerX64::advance_current_position(m, 2);
        RegExpMacroAssemblerX64::pop_current_position(m);
        RegExpMacroAssemblerX64::bind_jump_target(m, &raw mut backtrack);
        RegExpMacroAssemblerX64::pop_register(m, TestBodyRegisters::out1 as i32);
        RegExpMacroAssemblerX64::read_current_position_from_register(m, TestBodyRegisters::out1 as i32);
        RegExpMacroAssemblerX64::advance_current_position(m, 3);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, TestBodyRegisters::out2 as i32, 0); // [0,3]
        let mut loop_ = Label::new();
        RegExpMacroAssemblerX64::set_register(m, TestBodyRegisters::loop_cnt as i32, 0); // loop counter
        RegExpMacroAssemblerX64::bind(m, &raw mut loop_);
        RegExpMacroAssemblerX64::advance_register(m, TestBodyRegisters::loop_cnt as i32, 1);
        RegExpMacroAssemblerX64::advance_current_position(m, 1);
        RegExpMacroAssemblerX64::if_register_lt(m, TestBodyRegisters::loop_cnt as i32, 3, &raw mut loop_);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, TestBodyRegisters::out3 as i32, 0); // [0,3,6]
        let mut loop2 = Label::new();
        RegExpMacroAssemblerX64::set_register(m, TestBodyRegisters::loop_cnt as i32, 2); // loop counter
        RegExpMacroAssemblerX64::bind(m, &raw mut loop2);
        RegExpMacroAssemblerX64::advance_register(m, TestBodyRegisters::loop_cnt as i32, -1);
        RegExpMacroAssemblerX64::advance_current_position(m, 1);
        RegExpMacroAssemblerX64::if_register_ge(m, TestBodyRegisters::loop_cnt as i32, 0, &raw mut loop2);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, TestBodyRegisters::out4 as i32, 0); // [0,3,6,9]
        let mut loop3 = Label::new();
        let mut exit_loop3 = Label::new();
        RegExpMacroAssemblerX64::push_register(m, TestBodyRegisters::out4 as i32, StackCheckFlag::NoStackLimitCheck);
        RegExpMacroAssemblerX64::push_register(m, TestBodyRegisters::out4 as i32, StackCheckFlag::NoStackLimitCheck);
        RegExpMacroAssemblerX64::read_current_position_from_register(m, TestBodyRegisters::out3 as i32);
        RegExpMacroAssemblerX64::bind(m, &raw mut loop3);
        RegExpMacroAssemblerX64::advance_current_position(m, 1);
        RegExpMacroAssemblerX64::check_fixed_length_loop(m, &raw mut exit_loop3);
        RegExpMacroAssemblerX64::go_to(m, &raw mut loop3);
        RegExpMacroAssemblerX64::bind(m, &raw mut exit_loop3);
        RegExpMacroAssemblerX64::pop_current_position(m);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, TestBodyRegisters::out5 as i32, 0); // [0,3,6,9,9,-1]
        RegExpMacroAssemblerX64::succeed(m);
        RegExpMacroAssemblerX64::bind_jump_target(m, &raw mut fail);
        RegExpMacroAssemblerX64::fail(m);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<12>(
            factory,
            rt::literal(b"<loop test>\0"),
            AllocationType::Young,
        ));
        let code_object = DirectHandle::<Object>::from_direct_handle_heap_object(RegExpMacroAssemblerX64::get_code(m, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let code = trusted_cast::<DirectHandle<Object>, DirectHandle<Code>, Code, Object>(code_object);
        let regexp = create_js_regexp(source, code, false);
        // String long enough for test (content doesn't matter).
        let input = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<16>(
            factory,
            rt::literal(b"foofoofoofoofoo\0"),
            AllocationType::Young,
        ));
        let seq_input = cast::<DirectHandle<String>, DirectHandle<SeqOneByteString>, SeqOneByteString, String>(input);
        let start_adr = SeqOneByteString::get_chars_address(seq_input.arrow().arrow().arrow());
        rt::local!(output, [i32; 6]);
        let result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String::length(input.arrow().arrow().arrow()) as usize),
            output as *mut i32,
        );
        let _cmp = cmp_eq_impl_native_regexp_macro_assembler_result(NativeRegExpMacroAssemblerResult::SUCCESS, result);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        check_eq!(0, (*output)[0], c"0 == output[0]");
        check_eq!(3, (*output)[1], c"3 == output[1]");
        check_eq!(6, (*output)[2], c"6 == output[2]");
        check_eq!(9, (*output)[3], c"9 == output[3]");
        check_eq!(9, (*output)[4], c"9 == output[4]");
        check_eq!(-1, (*output)[5], c"-1 == output[5]");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_REGISTERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_registers_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_REGISTERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestMacroAssemblerNativeRegistersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MacroAssemblerNativeRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1207,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1207,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1207,
            ),
            UniquePtrRegExpTestMacroAssemblerNativeRegistersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestMacroAssemblerNativeRegistersTest>>(TestFactoryImplVtable::<RegExpTestMacroAssemblerNativeRegistersTest>::new_regexp_test_macro_assembler_native_registers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestBodyRegisters {
    out1,
    out2,
    out3,
    out4,
    out5,
    out6,
    sp,
    loop_cnt,
}

impl RegExpTestMacroAssemblerNativeRegistersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_REGISTERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestMacroAssemblerNativeRegistersTestVtable {
        destroy: RegExpTestMacroAssemblerNativeRegistersTest::destroy,
        delete: |p0| unsafe {
            RegExpTestMacroAssemblerNativeRegistersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestMacroAssemblerNativeRegistersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerStackOverflowTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestMacroAssemblerStackOverflowTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(m = RegExpMacroAssemblerX64::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1, 0));
        let mut loop_ = Label::new();
        RegExpMacroAssemblerX64::bind(m, &raw mut loop_);
        RegExpMacroAssemblerX64::push_backtrack(m, &raw mut loop_);
        RegExpMacroAssemblerX64::go_to(m, &raw mut loop_);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<22>(
            factory,
            rt::literal(b"<stack overflow test>\0"),
            AllocationType::Young,
        ));
        let code_object = DirectHandle::<Object>::from_direct_handle_heap_object(RegExpMacroAssemblerX64::get_code(m, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let code = trusted_cast::<DirectHandle<Object>, DirectHandle<Code>, Code, Object>(code_object);
        let regexp = create_js_regexp(source, code, false);
        // String long enough for test (content doesn't matter).
        let input = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<6>(
            factory,
            rt::literal(b"dummy\0"),
            AllocationType::Young,
        ));
        let seq_input = cast::<DirectHandle<String>, DirectHandle<SeqOneByteString>, SeqOneByteString, String>(input);
        let start_adr = SeqOneByteString::get_chars_address(seq_input.arrow().arrow().arrow());
        let result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String::length(input.arrow().arrow().arrow()) as usize),
            std::ptr::null_mut::<i32>(),
        );
        let _cmp =
            cmp_eq_impl_native_regexp_macro_assembler_result(NativeRegExpMacroAssemblerResult::EXCEPTION, result);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::EXCEPTION == result");
        check!(
            Isolate::has_exception(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >
            )),
            c"isolate()->has_exception()"
        );
        Isolate::clear_exception(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ));
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_STACK_OVERFLOW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_stack_overflow_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_STACK_OVERFLOW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestMacroAssemblerStackOverflowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MacroAssemblerStackOverflow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1309,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1309,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1309,
            ),
            UniquePtrRegExpTestMacroAssemblerStackOverflowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestMacroAssemblerStackOverflowTest>>(TestFactoryImplVtable::<RegExpTestMacroAssemblerStackOverflowTest>::new_regexp_test_macro_assembler_stack_overflow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestMacroAssemblerStackOverflowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_MACRO_ASSEMBLER_STACK_OVERFLOW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestMacroAssemblerStackOverflowTestVtable {
        destroy: RegExpTestMacroAssemblerStackOverflowTest::destroy,
        delete: |p0| unsafe {
            RegExpTestMacroAssemblerStackOverflowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestMacroAssemblerStackOverflowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerNativeLotsOfRegistersTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestMacroAssemblerNativeLotsOfRegistersTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(initializer = ContextInitializer::construct());
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(m = RegExpMacroAssemblerX64::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1, 2));
        // At least 2048, to ensure the allocated space for registers
        // span one full page.
        let large_number: i32 = 8000;
        RegExpMacroAssemblerX64::write_current_position_to_register(m, large_number, 42);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 0, 0);
        RegExpMacroAssemblerX64::write_current_position_to_register(m, 1, 1);
        let mut done = Label::new();
        RegExpMacroAssemblerX64::check_not_back_reference(m, 0, false, &raw mut done); // Performs a system-stack push.
        RegExpMacroAssemblerX64::bind(m, &raw mut done);
        RegExpMacroAssemblerX64::push_register(m, large_number, StackCheckFlag::NoStackLimitCheck);
        RegExpMacroAssemblerX64::pop_register(m, 1);
        RegExpMacroAssemblerX64::succeed(m);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<27>(
            factory,
            rt::literal(b"<huge register space test>\0"),
            AllocationType::Young,
        ));
        let code_object = DirectHandle::<Object>::from_direct_handle_heap_object(RegExpMacroAssemblerX64::get_code(m, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let code = trusted_cast::<DirectHandle<Object>, DirectHandle<Code>, Code, Object>(code_object);
        let regexp = create_js_regexp(source, code, false);
        // String long enough for test (content doesn't matter).
        let input = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<12>(
            factory,
            rt::literal(b"sample text\0"),
            AllocationType::Young,
        ));
        let seq_input = cast::<DirectHandle<String>, DirectHandle<SeqOneByteString>, SeqOneByteString, String>(input);
        let start_adr = SeqOneByteString::get_chars_address(seq_input.arrow().arrow().arrow());
        let mut captures = rt::room!([i32; 2]);
        let result = execute_js_regexp(
            regexp.deref(),
            input.deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String::length(input.arrow().arrow().arrow()) as usize),
            &raw mut captures as *mut i32,
        );
        let _cmp = cmp_eq_impl_native_regexp_macro_assembler_result(NativeRegExpMacroAssemblerResult::SUCCESS, result);
        rt::check!(_cmp, v8_fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        check_eq!(0, captures[0], c"0 == captures[0]");
        check_eq!(42, captures[1], c"42 == captures[1]");
        Isolate::clear_exception(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ));
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_LOTS_OF_REGISTERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_native_lots_of_registers_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_LOTS_OF_REGISTERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestMacroAssemblerNativeLotsOfRegistersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MacroAssemblerNativeLotsOfRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1342,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1342,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1342,
            ),
            UniquePtrRegExpTestMacroAssemblerNativeLotsOfRegistersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestMacroAssemblerNativeLotsOfRegistersTest>>(TestFactoryImplVtable::<RegExpTestMacroAssemblerNativeLotsOfRegistersTest>::new_regexp_test_macro_assembler_native_lots_of_registers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestMacroAssemblerNativeLotsOfRegistersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_MACRO_ASSEMBLER_NATIVE_LOTS_OF_REGISTERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestMacroAssemblerNativeLotsOfRegistersTestVtable {
        destroy: RegExpTestMacroAssemblerNativeLotsOfRegistersTest::destroy,
        delete: |p0| unsafe {
            RegExpTestMacroAssemblerNativeLotsOfRegistersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestMacroAssemblerNativeLotsOfRegistersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestMacroAssemblerTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestMacroAssemblerTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(m = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        // ^f(o)o.
        let mut start = Label::new();
        let mut fail = Label::new();
        let mut backtrack = Label::new();
        BytecodeGenerator::set_register(m, 4, 42);
        BytecodeGenerator::push_register(m, 4, StackCheckFlag::NoStackLimitCheck);
        BytecodeGenerator::advance_register(m, 4, 42);
        BytecodeGenerator::go_to(m, &raw mut start);
        BytecodeGenerator::fail(m);
        BytecodeGenerator::bind(m, &raw mut start);
        BytecodeGenerator::push_backtrack(m, &raw mut fail);
        BytecodeGenerator::check_not_at_start(m, 0, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            0,
            std::ptr::null_mut::<Label>(),
            true,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        BytecodeGenerator::check_not_character(m, b'f' as u32, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            1,
            std::ptr::null_mut::<Label>(),
            true,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        BytecodeGenerator::check_not_character(m, b'o' as u32, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::load_current_character(
            m as *mut RegExpMacroAssembler,
            2,
            std::ptr::null_mut::<Label>(),
            true,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        BytecodeGenerator::check_not_character(m, b'o' as u32, std::ptr::null_mut::<Label>());
        BytecodeGenerator::write_current_position_to_register(m, 0, 0);
        BytecodeGenerator::write_current_position_to_register(m, 1, 3);
        BytecodeGenerator::write_current_position_to_register(m, 2, 1);
        BytecodeGenerator::write_current_position_to_register(m, 3, 2);
        BytecodeGenerator::advance_current_position(m, 3);
        BytecodeGenerator::push_backtrack(m, &raw mut backtrack);
        BytecodeGenerator::succeed(m);
        RegExpMacroAssembler::bind_jump_target(m as *mut RegExpMacroAssembler, &raw mut backtrack);
        BytecodeGenerator::clear_registers(m, 2, 3);
        BytecodeGenerator::backtrack(m);
        RegExpMacroAssembler::bind_jump_target(m as *mut RegExpMacroAssembler, &raw mut fail);
        BytecodeGenerator::pop_register(m, 0);
        BytecodeGenerator::fail(m);
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(handles::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<7>(
            factory,
            rt::literal(b"^f(o)o\0"),
            AllocationType::Young,
        ));
        let array = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(m, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        rt::local!(captures, [i32; 5]);
        rt::memset_inline(captures as *mut rt::c_void, 0i32, size_of::<[i32; 5]>());
        let f1_16 = DirectHandle::<String>::from_handle(
            Factory::new_string_from_two_byte(
                factory,
                ConstVector::<u16>::with_data(TEST_BODY_STR1.p() as *const u16, 6),
                AllocationType::Young,
            )
            .to_handle_checked(),
        );
        let mut array_unhandlified = array.deref();
        let mut subject_unhandlified = f1_16.deref();
        let _cmp = cmp_eq_impl_irregexp_interpreter_result(
            IrregexpInterpreterResult::SUCCESS,
            IrregexpInterpreter::match_internal(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut array_unhandlified,
                &raw mut subject_unhandlified,
                captures as *mut i32,
                5,
                5,
                0,
                RegExpCallOrigin::FromRuntime,
                JSRegExp::NO_BACKTRACK_LIMIT,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"regexp::IrregexpInterpreter::SUCCESS == regexp::IrregexpInterpreter::MatchInternal( isolate(), &array_unhandlified, &subject_unhandlified, captures, 5, 5, 0, RegExp::CallOrigin::kFromRuntime, JSRegExp::kNoBacktrackLimit)");
        check_eq!(0, (*captures)[0], c"0 == captures[0]");
        check_eq!(3, (*captures)[1], c"3 == captures[1]");
        check_eq!(1, (*captures)[2], c"1 == captures[2]");
        check_eq!(2, (*captures)[3], c"2 == captures[3]");
        check_eq!(84, (*captures)[4], c"84 == captures[4]");
        let f2_16 = DirectHandle::<String>::from_handle(
            Factory::new_string_from_two_byte(
                factory,
                ConstVector::<u16>::with_data(TEST_BODY_STR2.p() as *const u16, 6),
                AllocationType::Young,
            )
            .to_handle_checked(),
        );
        let mut array_unhandlified = array.deref();
        let mut subject_unhandlified = f2_16.deref();
        rt::memset_inline(captures as *mut rt::c_void, 0i32, size_of::<[i32; 5]>());
        let _cmp = cmp_eq_impl_irregexp_interpreter_result(
            IrregexpInterpreterResult::FAILURE,
            IrregexpInterpreter::match_internal(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut array_unhandlified,
                &raw mut subject_unhandlified,
                captures as *mut i32,
                5,
                5,
                0,
                RegExpCallOrigin::FromRuntime,
                JSRegExp::NO_BACKTRACK_LIMIT,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"regexp::IrregexpInterpreter::FAILURE == regexp::IrregexpInterpreter::MatchInternal( isolate(), &array_unhandlified, &subject_unhandlified, captures, 5, 5, 0, RegExp::CallOrigin::kFromRuntime, JSRegExp::kNoBacktrackLimit)");
        // Failed matches don't alter output registers.
        check_eq!(0, (*captures)[0], c"0 == captures[0]");
        check_eq!(0, (*captures)[1], c"0 == captures[1]");
        check_eq!(0, (*captures)[2], c"0 == captures[2]");
        check_eq!(0, (*captures)[3], c"0 == captures[3]");
        check_eq!(0, (*captures)[4], c"0 == captures[4]");
    }
}

pub static REGEXP_TEST_MACRO_ASSEMBLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_macro_assembler_test_test_info() {
    *REGEXP_TEST_MACRO_ASSEMBLER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestMacroAssemblerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MacroAssembler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1388,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1388,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1388,
            ),
            UniquePtrRegExpTestMacroAssemblerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestMacroAssemblerTest>>(
                    TestFactoryImplVtable::<RegExpTestMacroAssemblerTest>::new_regexp_test_macro_assembler_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_STR1: rt::Const<[u16; 6]> =
    rt::Const::new([b'f' as u16, b'o' as u16, b'o' as u16, b'b' as u16, b'a' as u16, b'r' as u16]);

pub static TEST_BODY_STR2: rt::Const<[u16; 6]> =
    rt::Const::new([b'b' as u16, b'a' as u16, b'r' as u16, b'f' as u16, b'o' as u16, b'o' as u16]);

impl RegExpTestMacroAssemblerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_MACRO_ASSEMBLER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: RegExpTestMacroAssemblerTestVtable {
            destroy: RegExpTestMacroAssemblerTest::destroy,
            delete: |p0| unsafe {
                RegExpTestMacroAssemblerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RegExpTestMacroAssemblerTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn canonicalize_non_unicode_for_test(c: i32) -> i32 {
    rt::object!(UnicodeString, upper = construct_from_i32(c));
    to_upper(upper, get_root());
    if UnicodeString::length(upper) != 1 {
        return c;
    }
    let result = UnicodeString::char_at(upper, 0) as i32;
    if c >= 128 && result < 128 { c } else { result }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestNonUnicodeCaseEquivalenceTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestNonUnicodeCaseEquivalenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(canonical = VectorI32Allocator::construct(0x10000));
        rt::object!(classes = VectorI32VectorAllocator::construct(0x10000));
        let mut c: i32 = 0;
        while c <= 0xffff {
            *VectorI32Allocator::index(canonical, c as usize) = canonicalize_non_unicode_for_test(c);
            VectorI32Allocator::push_back(
                VectorI32VectorAllocator::index(classes, *VectorI32Allocator::index(canonical, c as usize) as usize),
                c,
            );
            c = c.wrapping_add(1);
        }
        rt::object!(canonical_to_key = VectorI32Allocator::construct_with_x(0x10000, &-1));
        rt::object!(key_to_canonical = VectorI32Allocator::construct_with_x(0x10000, &-1));
        let mut c: i32 = 0;
        while c <= 0xffff {
            {
                let key = CaseFolding::equivalence_key(c, CaseFoldingMode::NonUnicode);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_ge_i32(&raw mut gtest_ar, c"key".as_ptr(), c"0".as_ptr(), &raw const key, &0);
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                1503,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_le_i32_i32(
                        &raw mut gtest_ar,
                        c"key".as_ptr(),
                        c"0xffff".as_ptr(),
                        &raw const key,
                        &0xffff,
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
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                1504,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                        return;
                    }
                }
                if *VectorI32Allocator::index(
                    canonical_to_key,
                    *VectorI32Allocator::index(canonical, c as usize) as usize,
                ) == -1
                {
                    *VectorI32Allocator::index(
                        canonical_to_key,
                        *VectorI32Allocator::index(canonical, c as usize) as usize,
                    ) = key;
                }
                if *VectorI32Allocator::index(key_to_canonical, key as usize) == -1 {
                    *VectorI32Allocator::index(key_to_canonical, key as usize) =
                        *VectorI32Allocator::index(canonical, c as usize);
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"canonical_to_key[canonical[c]]".as_ptr(),
                        c"key".as_ptr(),
                        VectorI32Allocator::index(
                            canonical_to_key,
                            *VectorI32Allocator::index(canonical, c as usize) as usize,
                        ),
                        &raw const key,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = Message::shl::<i32>(t.live(), c) as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                1509,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"key_to_canonical[key]".as_ptr(),
                        c"canonical[c]".as_ptr(),
                        VectorI32Allocator::index(key_to_canonical, key as usize),
                        VectorI32Allocator::index(canonical, c as usize),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = Message::shl::<i32>(t.live(), c) as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                1510,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                        return;
                    }
                }
                rt::object!(UnicodeSet, expected = construct_4());
                let range = VectorI32VectorAllocator::index(
                    classes,
                    *VectorI32Allocator::index(canonical, c as usize) as usize,
                );
                for member in rt::values(VectorI32Allocator::begin(range).__i, VectorI32Allocator::end(range).__i) {
                    add(expected, member);
                }
                rt::object!(UnicodeSet, actual = construct_with_start(c, c));
                CaseFolding::close_over(actual, CaseFoldingMode::NonUnicode);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(eq_unicode_set(expected, actual)),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = Message::shl::<i32>(t.live(), c) as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::FatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                    __size: 46,
                                    _of: std::marker::PhantomData,
                                },
                                1516,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"expected == actual".as_ptr(),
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
            }
            c = c.wrapping_add(1);
        }
    }
}

pub static REGEXP_TEST_NON_UNICODE_CASE_EQUIVALENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_non_unicode_case_equivalence_test_test_info() {
    *REGEXP_TEST_NON_UNICODE_CASE_EQUIVALENCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestNonUnicodeCaseEquivalenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NonUnicodeCaseEquivalence".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1490,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1490,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1490,
            ),
            UniquePtrRegExpTestNonUnicodeCaseEquivalenceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestNonUnicodeCaseEquivalenceTest>>(TestFactoryImplVtable::<RegExpTestNonUnicodeCaseEquivalenceTest>::new_regexp_test_non_unicode_case_equivalence_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestNonUnicodeCaseEquivalenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_NON_UNICODE_CASE_EQUIVALENCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestNonUnicodeCaseEquivalenceTestVtable {
        destroy: RegExpTestNonUnicodeCaseEquivalenceTest::destroy,
        delete: |p0| unsafe {
            RegExpTestNonUnicodeCaseEquivalenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestNonUnicodeCaseEquivalenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestSupplementaryCaseEquivalentsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestSupplementaryCaseEquivalentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(UnicodeSet, expected = construct_4());
        let mut c: i32 = 0;
        while c <= 0xffff {
            {
                rt::object!(UnicodeSet, closure = construct_with_start(c, c));
                close_over(closure, USET_SIMPLE_CASE_INSENSITIVE as i32);
                let has_supplementary = UnicodeSet::contains_some(closure, 0x10000, 0x10ffff) != 0;
                if has_supplementary {
                    add(expected, c);
                }
                let actual = CaseFolding::has_supplementary_equivalents(c as u16);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<bool, bool>(
                        &raw mut gtest_ar,
                        c"has_supplementary".as_ptr(),
                        c"actual".as_ptr(),
                        &raw const has_supplementary,
                        &raw const actual,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = Message::shl::<i32>(t.live(), c) as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                1530,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                        return;
                    }
                }
                // Non-unicode closure must never yield supplementary code points.
                rt::object!(UnicodeSet, non_unicode = construct_with_start(c, c));
                CaseFolding::close_over(non_unicode, CaseFoldingMode::NonUnicode);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_i8(UnicodeSet::contains_some(
                                non_unicode,
                                0x10000,
                                0x10ffff
                            )),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = Message::shl::<i32>(t.live(), c) as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::FatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                    __size: 46,
                                    _of: std::marker::PhantomData,
                                },
                                1535,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"non_unicode.containsSome(0x10000, 0x10ffff)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                        return;
                    }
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
                        assertion_result: AssertionResult::from_i8(contains(expected, 0xdf)),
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
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            1540,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"expected.contains(0xdf)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_i8(contains(expected, 0x1e9e)),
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
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            1541,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"expected.contains(0x1e9e)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static REGEXP_TEST_SUPPLEMENTARY_CASE_EQUIVALENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_supplementary_case_equivalents_test_test_info() {
    *REGEXP_TEST_SUPPLEMENTARY_CASE_EQUIVALENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestSupplementaryCaseEquivalentsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SupplementaryCaseEquivalents".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1520,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1520,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1520,
            ),
            UniquePtrRegExpTestSupplementaryCaseEquivalentsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestSupplementaryCaseEquivalentsTest>>(TestFactoryImplVtable::<RegExpTestSupplementaryCaseEquivalentsTest>::new_regexp_test_supplementary_case_equivalents_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestSupplementaryCaseEquivalentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_SUPPLEMENTARY_CASE_EQUIVALENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestSupplementaryCaseEquivalentsTestVtable {
        destroy: RegExpTestSupplementaryCaseEquivalentsTest::destroy,
        delete: |p0| unsafe {
            RegExpTestSupplementaryCaseEquivalentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestSupplementaryCaseEquivalentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestCaseClosureMixedSetsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestCaseClosureMixedSetsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([CaseFoldingMode; 2]);
            *(&raw mut t as *mut CaseFoldingMode) = CaseFoldingMode::NonUnicode;
            *(&raw mut t as *mut CaseFoldingMode).add(1) = CaseFoldingMode::Unicode;
            let range =
                initializer_list::<CaseFoldingMode> { __begin: &raw mut t as *const CaseFoldingMode, __size: 2 };
            for mode in rt::values(range.begin(), range.end()) {
                rt::object!(UnicodeSet, actual = construct_4());
                add(add(add(add_with_end(actual, b'a' as i32, b'c' as i32), b'k' as i32), 0x017f), 0x00df);
                rt::object!(UnicodeSet, expected = construct_copy_unicode_set(actual));
                add(add_with_end(expected, b'A' as i32, b'C' as i32), b'K' as i32);
                if matches!(mode, CaseFoldingMode::Unicode) {
                    add(add(add(add(expected, b's' as i32), b'S' as i32), 0x212a), 0x1e9e);
                    // Since Unicode 18, U+1DF95 case-folds to U+00DF.
                    if u_fold_case_78(0x1df95, 0) == 0xdf {
                        add(expected, 0x1df95);
                    }
                    add(actual, 0x10400);
                    add(add(expected, 0x10400), 0x10428);
                }
                CaseFolding::close_over(actual, mode);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(eq_unicode_set(expected, actual)),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, basic_string<i8>);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_2.p());
                            let a_2 = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                    __size: 46,
                                    _of: std::marker::PhantomData,
                                },
                                1564,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_3.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"expected == actual".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_3.live()
                                }),
                            );
                            AssertHelper::assign(t_4.live(), a_2);
                        }
                    }
                }
                CaseFolding::close_over(actual, mode);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(eq_unicode_set(expected, actual)),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, basic_string<i8>);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_2.p());
                            let a_2 = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                    __size: 46,
                                    _of: std::marker::PhantomData,
                                },
                                1566,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_3.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"expected == actual".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_3.live()
                                }),
                            );
                            AssertHelper::assign(t_4.live(), a_2);
                        }
                    }
                }
            }
        }
    }
}

pub static REGEXP_TEST_CASE_CLOSURE_MIXED_SETS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_case_closure_mixed_sets_test_test_info() {
    *REGEXP_TEST_CASE_CLOSURE_MIXED_SETS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestCaseClosureMixedSetsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CaseClosureMixedSets".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1546,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1546,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1546,
            ),
            UniquePtrRegExpTestCaseClosureMixedSetsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestCaseClosureMixedSetsTest>>(TestFactoryImplVtable::<RegExpTestCaseClosureMixedSetsTest>::new_regexp_test_case_closure_mixed_sets_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestCaseClosureMixedSetsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_CASE_CLOSURE_MIXED_SETS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestCaseClosureMixedSetsTestVtable {
        destroy: RegExpTestCaseClosureMixedSetsTest::destroy,
        delete: |p0| unsafe {
            RegExpTestCaseClosureMixedSetsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestCaseClosureMixedSetsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_range_case_independence(
    isolate: *mut Isolate,
    input: CharacterRange,
    expected: Vector<CharacterRange>,
) {
    rt::object!(
        zone = Zone::construct(
            Isolate::allocator(v8_isolate::Isolate::get_current() as *mut Isolate),
            c"TestRangeCaseIndependence".as_ptr()
        )
    );
    let count = expected.length();
    let list = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(count, zone));
    ZoneList::<CharacterRange>::add(list, &raw const input, zone);
    CharacterRange::add_case_equivalents(isolate, zone, list, false);
    ZoneList::<CharacterRange>::remove_character_range(list, 0); // Remove the input before checking results.
    check_eq!(count, ZoneList::<CharacterRange>::length(list), c"count == list->length()");
    for i in 0..ZoneList::<CharacterRange>::length(list) {
        check_eq_2!(
            (*expected.index(i as usize)).from(),
            (*ZoneList::<CharacterRange>::at(list, i)).from(),
            c"expected[i].from() == list->at(i).from()"
        );
        check_eq_2!(
            (*expected.index(i as usize)).to(),
            (*ZoneList::<CharacterRange>::at(list, i)).to(),
            c"expected[i].to() == list->at(i).to()"
        );
    }
}

pub unsafe fn test_simple_range_case_independence(
    isolate: *mut Isolate,
    input: CharacterRange,
    expected: CharacterRange,
) {
    let mut vector = array::<CharacterRange, 1>::new();
    *array::<CharacterRange, 1>::index(&raw mut vector, 0) = expected;
    test_range_case_independence(isolate, input, Vector::<CharacterRange>::from_array::<1>(&raw mut vector));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestCharacterRangeCaseIndependenceTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestCharacterRangeCaseIndependenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_simple_range_case_independence(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), CharacterRange::singleton(b'a' as u32), CharacterRange::singleton(b'A' as u32));
        test_simple_range_case_independence(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), CharacterRange::singleton(b'z' as u32), CharacterRange::singleton(b'Z' as u32));
        test_simple_range_case_independence(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), CharacterRange::range(b'c' as u32, b'f' as u32), CharacterRange::range(b'C' as u32, b'F' as u32));
        test_simple_range_case_independence(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), CharacterRange::range(b'a' as u32, b'b' as u32), CharacterRange::range(b'A' as u32, b'B' as u32));
        test_simple_range_case_independence(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), CharacterRange::range(b'y' as u32, b'z' as u32), CharacterRange::range(b'Y' as u32, b'Z' as u32));
        test_simple_range_case_independence(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), CharacterRange::range(b'C' as u32, b'F' as u32), CharacterRange::range(b'c' as u32, b'f' as u32));
    }
}

pub static REGEXP_TEST_CHARACTER_RANGE_CASE_INDEPENDENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_character_range_case_independence_test_test_info() {
    *REGEXP_TEST_CHARACTER_RANGE_CASE_INDEPENDENCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestCharacterRangeCaseIndependenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CharacterRangeCaseIndependence".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1692,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1692,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1692,
            ),
            UniquePtrRegExpTestCharacterRangeCaseIndependenceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestCharacterRangeCaseIndependenceTest>>(TestFactoryImplVtable::<RegExpTestCharacterRangeCaseIndependenceTest>::new_regexp_test_character_range_case_independence_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestCharacterRangeCaseIndependenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_CHARACTER_RANGE_CASE_INDEPENDENCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestCharacterRangeCaseIndependenceTestVtable {
        destroy: RegExpTestCharacterRangeCaseIndependenceTest::destroy,
        delete: |p0| unsafe {
            RegExpTestCharacterRangeCaseIndependenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestCharacterRangeCaseIndependenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn in_class(c: u32, ranges: *const SmallVector<CharacterRange, 8>) -> bool {
    if ranges.is_null() {
        return false;
    }
    for i in 0..<SmallVector<CharacterRange, 8>>::size(ranges) {
        let range = *<SmallVector<CharacterRange, 8>>::at_const(ranges, i);
        if range.from() <= c && c <= range.to() {
            return true;
        }
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestUnicodeRangeSplitterTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestUnicodeRangeSplitterTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        let base = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(1, zone));
        ZoneList::<CharacterRange>::add(base, &CharacterRange::everything(), zone);
        rt::object!(splitter = UnicodeRangeSplitter::construct(base));
        // BMP
        for c in 0..0xD800u32 {
            check!(in_class(c, UnicodeRangeSplitter::bmp(splitter)), c"InClass(c, splitter.bmp())");
            check!(
                !in_class(c, UnicodeRangeSplitter::lead_surrogates(splitter)),
                c"!InClass(c, splitter.lead_surrogates())"
            );
            check!(
                !in_class(c, UnicodeRangeSplitter::trail_surrogates(splitter)),
                c"!InClass(c, splitter.trail_surrogates())"
            );
            check!(!in_class(c, UnicodeRangeSplitter::non_bmp(splitter)), c"!InClass(c, splitter.non_bmp())");
        }
        // Lead surrogates
        for c in 0xD800..0xDBFFu32 {
            check!(!in_class(c, UnicodeRangeSplitter::bmp(splitter)), c"!InClass(c, splitter.bmp())");
            check!(
                in_class(c, UnicodeRangeSplitter::lead_surrogates(splitter)),
                c"InClass(c, splitter.lead_surrogates())"
            );
            check!(
                !in_class(c, UnicodeRangeSplitter::trail_surrogates(splitter)),
                c"!InClass(c, splitter.trail_surrogates())"
            );
            check!(!in_class(c, UnicodeRangeSplitter::non_bmp(splitter)), c"!InClass(c, splitter.non_bmp())");
        }
        // Trail surrogates
        for c in 0xDC00..0xDFFFu32 {
            check!(!in_class(c, UnicodeRangeSplitter::bmp(splitter)), c"!InClass(c, splitter.bmp())");
            check!(
                !in_class(c, UnicodeRangeSplitter::lead_surrogates(splitter)),
                c"!InClass(c, splitter.lead_surrogates())"
            );
            check!(
                in_class(c, UnicodeRangeSplitter::trail_surrogates(splitter)),
                c"InClass(c, splitter.trail_surrogates())"
            );
            check!(!in_class(c, UnicodeRangeSplitter::non_bmp(splitter)), c"!InClass(c, splitter.non_bmp())");
        }
        // BMP
        for c in 0xE000..0xFFFFu32 {
            check!(in_class(c, UnicodeRangeSplitter::bmp(splitter)), c"InClass(c, splitter.bmp())");
            check!(
                !in_class(c, UnicodeRangeSplitter::lead_surrogates(splitter)),
                c"!InClass(c, splitter.lead_surrogates())"
            );
            check!(
                !in_class(c, UnicodeRangeSplitter::trail_surrogates(splitter)),
                c"!InClass(c, splitter.trail_surrogates())"
            );
            check!(!in_class(c, UnicodeRangeSplitter::non_bmp(splitter)), c"!InClass(c, splitter.non_bmp())");
        }
        // Non-BMP
        for c in 0x10000..0x10FFFFu32 {
            check!(!in_class(c, UnicodeRangeSplitter::bmp(splitter)), c"!InClass(c, splitter.bmp())");
            check!(
                !in_class(c, UnicodeRangeSplitter::lead_surrogates(splitter)),
                c"!InClass(c, splitter.lead_surrogates())"
            );
            check!(
                !in_class(c, UnicodeRangeSplitter::trail_surrogates(splitter)),
                c"!InClass(c, splitter.trail_surrogates())"
            );
            check!(in_class(c, UnicodeRangeSplitter::non_bmp(splitter)), c"InClass(c, splitter.non_bmp())");
        }
    }
}

pub static REGEXP_TEST_UNICODE_RANGE_SPLITTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_unicode_range_splitter_test_test_info() {
    *REGEXP_TEST_UNICODE_RANGE_SPLITTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestUnicodeRangeSplitterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnicodeRangeSplitter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1748,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1748,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1748,
            ),
            UniquePtrRegExpTestUnicodeRangeSplitterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestUnicodeRangeSplitterTest>>(TestFactoryImplVtable::<RegExpTestUnicodeRangeSplitterTest>::new_regexp_test_unicode_range_splitter_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestUnicodeRangeSplitterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_UNICODE_RANGE_SPLITTER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestUnicodeRangeSplitterTestVtable {
        destroy: RegExpTestUnicodeRangeSplitterTest::destroy,
        delete: |p0| unsafe {
            RegExpTestUnicodeRangeSplitterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestUnicodeRangeSplitterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestCanonicalizeCharacterSetsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestCanonicalizeCharacterSetsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        let list = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(4, zone));
        let mut set = CharacterSet::from_character_range(list);
        ZoneList::<CharacterRange>::add(list, &CharacterRange::range(10, 20), zone);
        ZoneList::<CharacterRange>::add(list, &CharacterRange::range(30, 40), zone);
        ZoneList::<CharacterRange>::add(list, &CharacterRange::range(50, 60), zone);
        CharacterSet::canonicalize(&raw mut set);
        check_eq!(3, ZoneList::<CharacterRange>::length(list), c"3 == list->length()");
        let _cmp = cmp_eq_impl_i32_2(10, (*ZoneList::<CharacterRange>::at(list, 0)).from());
        rt::check!(_cmp, v8_fatal, c"10 == list->at(0).from()");
        let _cmp = cmp_eq_impl_i32_2(20, (*ZoneList::<CharacterRange>::at(list, 0)).to());
        rt::check!(_cmp, v8_fatal, c"20 == list->at(0).to()");
        let _cmp = cmp_eq_impl_i32_2(30, (*ZoneList::<CharacterRange>::at(list, 1)).from());
        rt::check!(_cmp, v8_fatal, c"30 == list->at(1).from()");
        let _cmp = cmp_eq_impl_i32_2(40, (*ZoneList::<CharacterRange>::at(list, 1)).to());
        rt::check!(_cmp, v8_fatal, c"40 == list->at(1).to()");
        let _cmp = cmp_eq_impl_i32_2(50, (*ZoneList::<CharacterRange>::at(list, 2)).from());
        rt::check!(_cmp, v8_fatal, c"50 == list->at(2).from()");
        let _cmp = cmp_eq_impl_i32_2(60, (*ZoneList::<CharacterRange>::at(list, 2)).to());
        rt::check!(_cmp, v8_fatal, c"60 == list->at(2).to()");
        ZoneList::<CharacterRange>::rewind(list, 0);
        ZoneList::<CharacterRange>::add(list, &CharacterRange::range(10, 20), zone);
        ZoneList::<CharacterRange>::add(list, &CharacterRange::range(50, 60), zone);
        ZoneList::<CharacterRange>::add(list, &CharacterRange::range(30, 40), zone);
        CharacterSet::canonicalize(&raw mut set);
        check_eq!(3, ZoneList::<CharacterRange>::length(list), c"3 == list->length()");
        let _cmp = cmp_eq_impl_i32_2(10, (*ZoneList::<CharacterRange>::at(list, 0)).from());
        rt::check!(_cmp, v8_fatal, c"10 == list->at(0).from()");
        let _cmp = cmp_eq_impl_i32_2(20, (*ZoneList::<CharacterRange>::at(list, 0)).to());
        rt::check!(_cmp, v8_fatal, c"20 == list->at(0).to()");
        let _cmp = cmp_eq_impl_i32_2(30, (*ZoneList::<CharacterRange>::at(list, 1)).from());
        rt::check!(_cmp, v8_fatal, c"30 == list->at(1).from()");
        let _cmp = cmp_eq_impl_i32_2(40, (*ZoneList::<CharacterRange>::at(list, 1)).to());
        rt::check!(_cmp, v8_fatal, c"40 == list->at(1).to()");
        let _cmp = cmp_eq_impl_i32_2(50, (*ZoneList::<CharacterRange>::at(list, 2)).from());
        rt::check!(_cmp, v8_fatal, c"50 == list->at(2).from()");
        let _cmp = cmp_eq_impl_i32_2(60, (*ZoneList::<CharacterRange>::at(list, 2)).to());
        rt::check!(_cmp, v8_fatal, c"60 == list->at(2).to()");
        ZoneList::<CharacterRange>::rewind(list, 0);
        ZoneList::<CharacterRange>::add(list, &CharacterRange::range(30, 40), zone);
        ZoneList::<CharacterRange>::add(list, &CharacterRange::range(10, 20), zone);
        ZoneList::<CharacterRange>::add(list, &CharacterRange::range(25, 25), zone);
        ZoneList::<CharacterRange>::add(list, &CharacterRange::range(100, 100), zone);
        ZoneList::<CharacterRange>::add(list, &CharacterRange::range(1, 1), zone);
        CharacterSet::canonicalize(&raw mut set);
        check_eq!(5, ZoneList::<CharacterRange>::length(list), c"5 == list->length()");
        let _cmp = cmp_eq_impl_i32_2(1, (*ZoneList::<CharacterRange>::at(list, 0)).from());
        rt::check!(_cmp, v8_fatal, c"1 == list->at(0).from()");
        let _cmp = cmp_eq_impl_i32_2(1, (*ZoneList::<CharacterRange>::at(list, 0)).to());
        rt::check!(_cmp, v8_fatal, c"1 == list->at(0).to()");
        let _cmp = cmp_eq_impl_i32_2(10, (*ZoneList::<CharacterRange>::at(list, 1)).from());
        rt::check!(_cmp, v8_fatal, c"10 == list->at(1).from()");
        let _cmp = cmp_eq_impl_i32_2(20, (*ZoneList::<CharacterRange>::at(list, 1)).to());
        rt::check!(_cmp, v8_fatal, c"20 == list->at(1).to()");
        let _cmp = cmp_eq_impl_i32_2(25, (*ZoneList::<CharacterRange>::at(list, 2)).from());
        rt::check!(_cmp, v8_fatal, c"25 == list->at(2).from()");
        let _cmp = cmp_eq_impl_i32_2(25, (*ZoneList::<CharacterRange>::at(list, 2)).to());
        rt::check!(_cmp, v8_fatal, c"25 == list->at(2).to()");
        let _cmp = cmp_eq_impl_i32_2(30, (*ZoneList::<CharacterRange>::at(list, 3)).from());
        rt::check!(_cmp, v8_fatal, c"30 == list->at(3).from()");
        let _cmp = cmp_eq_impl_i32_2(40, (*ZoneList::<CharacterRange>::at(list, 3)).to());
        rt::check!(_cmp, v8_fatal, c"40 == list->at(3).to()");
        let _cmp = cmp_eq_impl_i32_2(100, (*ZoneList::<CharacterRange>::at(list, 4)).from());
        rt::check!(_cmp, v8_fatal, c"100 == list->at(4).from()");
        let _cmp = cmp_eq_impl_i32_2(100, (*ZoneList::<CharacterRange>::at(list, 4)).to());
        rt::check!(_cmp, v8_fatal, c"100 == list->at(4).to()");
        ZoneList::<CharacterRange>::rewind(list, 0);
        ZoneList::<CharacterRange>::add(list, &CharacterRange::range(10, 19), zone);
        ZoneList::<CharacterRange>::add(list, &CharacterRange::range(21, 30), zone);
        ZoneList::<CharacterRange>::add(list, &CharacterRange::range(20, 20), zone);
        CharacterSet::canonicalize(&raw mut set);
        check_eq!(1, ZoneList::<CharacterRange>::length(list), c"1 == list->length()");
        let _cmp = cmp_eq_impl_i32_2(10, (*ZoneList::<CharacterRange>::at(list, 0)).from());
        rt::check!(_cmp, v8_fatal, c"10 == list->at(0).from()");
        let _cmp = cmp_eq_impl_i32_2(30, (*ZoneList::<CharacterRange>::at(list, 0)).to());
        rt::check!(_cmp, v8_fatal, c"30 == list->at(0).to()");
    }
}

pub static REGEXP_TEST_CANONICALIZE_CHARACTER_SETS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_canonicalize_character_sets_test_test_info() {
    *REGEXP_TEST_CANONICALIZE_CHARACTER_SETS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestCanonicalizeCharacterSetsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CanonicalizeCharacterSets".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1791,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1791,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1791,
            ),
            UniquePtrRegExpTestCanonicalizeCharacterSetsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestCanonicalizeCharacterSetsTest>>(TestFactoryImplVtable::<RegExpTestCanonicalizeCharacterSetsTest>::new_regexp_test_canonicalize_character_sets_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestCanonicalizeCharacterSetsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_CANONICALIZE_CHARACTER_SETS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestCanonicalizeCharacterSetsTestVtable {
        destroy: RegExpTestCanonicalizeCharacterSetsTest::destroy,
        delete: |p0| unsafe {
            RegExpTestCanonicalizeCharacterSetsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestCanonicalizeCharacterSetsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestCharacterRangeMergeTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestCharacterRangeMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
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
            ZoneList::<CharacterRange>::add(
                &raw mut l1,
                &CharacterRange::singleton(offset.wrapping_add(2) as u32),
                zone,
            );
            ZoneList::<CharacterRange>::add(
                &raw mut l2,
                &CharacterRange::singleton(offset.wrapping_add(i) as u32),
                zone,
            );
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
            ZoneList::<CharacterRange>::add(
                &raw mut l1,
                &CharacterRange::range(offset.wrapping_add(2) as u32, offset.wrapping_add(4) as u32),
                zone,
            );
            ZoneList::<CharacterRange>::add(
                &raw mut l2,
                &CharacterRange::singleton(offset.wrapping_add(i) as u32),
                zone,
            );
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
            ZoneList::<CharacterRange>::add(
                &raw mut l1,
                &CharacterRange::range(offset.wrapping_add(6) as u32, offset.wrapping_add(15) as u32),
                zone,
            ); // Length 8.
            ZoneList::<CharacterRange>::add(
                &raw mut l2,
                &CharacterRange::range(
                    offset.wrapping_add(2 * i) as u32,
                    offset.wrapping_add(2 * i).wrapping_add(3) as u32,
                ),
                zone,
            );
            offset = offset.wrapping_add(22);
        }
        ZoneList::<CharacterRange>::add(
            &raw mut l1,
            &CharacterRange::range(offset.wrapping_add(6) as u32, offset.wrapping_add(15) as u32),
            zone,
        );
        ZoneList::<CharacterRange>::add(
            &raw mut l2,
            &CharacterRange::range(offset.wrapping_add(6) as u32, offset.wrapping_add(15) as u32),
            zone,
        );
        offset = offset.wrapping_add(22);
        ZoneList::<CharacterRange>::add(
            &raw mut l1,
            &CharacterRange::range(offset.wrapping_add(6) as u32, offset.wrapping_add(15) as u32),
            zone,
        );
        ZoneList::<CharacterRange>::add(
            &raw mut l2,
            &CharacterRange::range(offset.wrapping_add(4) as u32, offset.wrapping_add(17) as u32),
            zone,
        );
        offset = offset.wrapping_add(22);
        // Different kinds of multi-range overlap:
        // XXXXXXXXXXXXXXXXXXXXXX         XXXXXXXXXXXXXXXXXXXXXX
        //   YYYY  Y  YYYY  Y  YYYY  Y  YYYY  Y  YYYY  Y  YYYY  Y

        ZoneList::<CharacterRange>::add(
            &raw mut l1,
            &CharacterRange::range(offset as u32, offset.wrapping_add(21) as u32),
            zone,
        );
        ZoneList::<CharacterRange>::add(
            &raw mut l1,
            &CharacterRange::range(offset.wrapping_add(31) as u32, offset.wrapping_add(52) as u32),
            zone,
        );
        for _ in 0..6i32 {
            ZoneList::<CharacterRange>::add(
                &raw mut l2,
                &CharacterRange::range(offset.wrapping_add(2) as u32, offset.wrapping_add(5) as u32),
                zone,
            );
            ZoneList::<CharacterRange>::add(
                &raw mut l2,
                &CharacterRange::singleton(offset.wrapping_add(8) as u32),
                zone,
            );
            offset = offset.wrapping_add(9);
        }
        check!(CharacterRange::is_canonical(&raw const l1), c"regexp::CharacterRange::IsCanonical(&l1)");
        check!(CharacterRange::is_canonical(&raw const l2), c"regexp::CharacterRange::IsCanonical(&l2)");
        ZoneList::<CharacterRange>::new(4, zone);
        ZoneList::<CharacterRange>::new(4, zone);
        ZoneList::<CharacterRange>::new(4, zone);
    }
}

pub static REGEXP_TEST_CHARACTER_RANGE_MERGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_character_range_merge_test_test_info() {
    *REGEXP_TEST_CHARACTER_RANGE_MERGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestCharacterRangeMergeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CharacterRangeMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1851,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1851,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1851,
            ),
            UniquePtrRegExpTestCharacterRangeMergeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestCharacterRangeMergeTest>>(TestFactoryImplVtable::<RegExpTestCharacterRangeMergeTest>::new_regexp_test_character_range_merge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestCharacterRangeMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_CHARACTER_RANGE_MERGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestCharacterRangeMergeTestVtable {
        destroy: RegExpTestCharacterRangeMergeTest::destroy,
        delete: |p0| unsafe {
            RegExpTestCharacterRangeMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestCharacterRangeMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestGraphTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestGraphTest {
    pub unsafe fn test_body(this: *mut Self) { execute(c"\\b\\w+\\b".as_ptr(), false, true, true); }
}

pub static REGEXP_TEST_GRAPH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_graph_test_test_info() {
    *REGEXP_TEST_GRAPH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestGraphTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Graph".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1939,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1939,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1939,
            ),
            UniquePtrRegExpTestGraphTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestGraphTest>>(TestFactoryImplVtable::<
                    RegExpTestGraphTest,
                >::new_regexp_test_graph_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestGraphTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const REGEXP_TEST_GRAPH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: RegExpTestGraphTestVtable {
            destroy: RegExpTestGraphTest::destroy,
            delete: |p0| unsafe {
                RegExpTestGraphTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RegExpTestGraphTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestAssertionMergingToNodeTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestAssertionMergingToNodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        let count_all_nodes = RegExpTestAssertionMergingToNodeTestTestBodyClosure { _empty: 0 };
        let g1 = compile(c"\\b".as_ptr(), false, false, true, zone);
        let g2 = compile(c"\\b\\b".as_ptr(), false, false, true, zone);
        let g3 = compile(c"\\b(?:\\b)".as_ptr(), false, false, true, zone);
        let g4 = compile(c"\\b(?i:\\b)".as_ptr(), false, false, true, zone);
        let g5 = compile(c"\\b(\\b)".as_ptr(), false, false, true, zone);
        let g6 = compile(c"\\b(?=\\b)".as_ptr(), false, false, true, zone);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid_2::<Node>(
                &raw mut gtest_ar,
                c"g1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const g1,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1972,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid_2::<Node>(
                &raw mut gtest_ar,
                c"g2".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const g2,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1973,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid_2::<Node>(
                &raw mut gtest_ar,
                c"g3".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const g3,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1974,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid_2::<Node>(
                &raw mut gtest_ar,
                c"g4".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const g4,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1975,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid_2::<Node>(
                &raw mut gtest_ar,
                c"g5".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const g5,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1976,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid_2::<Node>(
                &raw mut gtest_ar,
                c"g6".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const g6,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1977,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let c1 = RegExpTestAssertionMergingToNodeTestTestBodyClosure::call(&raw const count_all_nodes, g1);
        let c2 = RegExpTestAssertionMergingToNodeTestTestBodyClosure::call(&raw const count_all_nodes, g2);
        let c3 = RegExpTestAssertionMergingToNodeTestTestBodyClosure::call(&raw const count_all_nodes, g3);
        // Same-flag non-capturing groups are flattened and assertions folded during
        // to_node:
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"c2".as_ptr(),
                &raw const c1,
                &raw const c2,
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
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1985,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"c3".as_ptr(),
                &raw const c1,
                &raw const c3,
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
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1986,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Different-flag groups, capturing groups, and lookarounds preserve
        // boundaries:
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_i32(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"CountAllNodes(g4)".as_ptr(),
                &raw const c1,
                &RegExpTestAssertionMergingToNodeTestTestBodyClosure::call(&raw const count_all_nodes, g4),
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
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1990,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_i32(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"CountAllNodes(g5)".as_ptr(),
                &raw const c1,
                &RegExpTestAssertionMergingToNodeTestTestBodyClosure::call(&raw const count_all_nodes, g5),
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
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1991,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_i32(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"CountAllNodes(g6)".as_ptr(),
                &raw const c1,
                &RegExpTestAssertionMergingToNodeTestTestBodyClosure::call(&raw const count_all_nodes, g6),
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
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1992,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static REGEXP_TEST_ASSERTION_MERGING_TO_NODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_assertion_merging_to_node_test_test_info() {
    *REGEXP_TEST_ASSERTION_MERGING_TO_NODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestAssertionMergingToNodeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssertionMergingToNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1941,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1941,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1941,
            ),
            UniquePtrRegExpTestAssertionMergingToNodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestAssertionMergingToNodeTest>>(TestFactoryImplVtable::<RegExpTestAssertionMergingToNodeTest>::new_regexp_test_assertion_merging_to_node_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestAssertionMergingToNodeTestTestBodyClosure {
    pub _empty: u8,
}

impl RegExpTestAssertionMergingToNodeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, root: *mut Node) -> i32 {
        rt::object!(visited = SetNodePtrAllocator_2::construct());
        rt::object!(
            worklist = VectorNodePtrAllocator_4::construct_from_initializer_list(initializer_list::<*mut Node> {
                __begin: &[root] as *const [*mut Node; 1] as *const *mut Node,
                __size: 1
            })
        );
        while !VectorNodePtrAllocator_4::empty(worklist) {
            let curr = *VectorNodePtrAllocator_4::back(worklist);
            VectorNodePtrAllocator_4::pop_back(worklist);
            if curr.is_null()
                || SetNodePtrAllocator_2::count::<LazySynthThreeWayComparatorNodePtr_2>(visited, &raw const curr) != 0
            {
                continue;
            }
            SetNodePtrAllocator_2::insert_2(visited, &raw const curr);
            let choice: *mut ChoiceNode = ((**(curr as *const *const NodeVtable)).as_choice_node)(curr);
            if !choice.is_null() {
                let range = ChoiceNode::alternatives(choice);
                for alt in
                    rt::each(ZoneList::<GuardedAlternative>::begin(range), ZoneList::<GuardedAlternative>::end(range))
                {
                    VectorNodePtrAllocator_4::push_back_move_move(worklist, (*alt).node());
                }
            } else if !((**(curr as *const *const NodeVtable)).as_seq_node)(curr).is_null() {
                VectorNodePtrAllocator_4::push_back_move_move(
                    worklist,
                    SeqNode::on_success(((**(curr as *const *const NodeVtable)).as_seq_node)(curr)),
                );
            }
        }
        SetNodePtrAllocator_2::size(visited) as i32
    }
}

impl RegExpTestAssertionMergingToNodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_ASSERTION_MERGING_TO_NODE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestAssertionMergingToNodeTestVtable {
        destroy: RegExpTestAssertionMergingToNodeTest::destroy,
        delete: |p0| unsafe {
            RegExpTestAssertionMergingToNodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestAssertionMergingToNodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static GLOBAL_USE_COUNTS: rt::Global<*mut i32> = rt::Global::new(std::ptr::null_mut::<i32>());

pub unsafe fn mock_use_counter_callback(isolate: *mut v8_isolate::Isolate, feature: UseCounterFeature) {
    let p = (*GLOBAL_USE_COUNTS.p()).offset(feature as isize);
    *p = (*p).wrapping_add(1);
}

pub unsafe fn mock_use_counter_callback_plain(p0: *mut v8_isolate::Isolate, p1: u32) {
    mock_use_counter_callback(p0, UseCounterFeature::use_counter_feature(p1))
}

/// Test that ES2015+ RegExp compatibility fixes are in place, that they
/// are not overly broad, and the appropriate UseCounters are incremented
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextUseCountRegExpTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestWithContextUseCountRegExpTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
            [0; UseCounterFeature::UseCounterFeatureCount as usize];
        *GLOBAL_USE_COUNTS.p() = &raw mut use_counts as *mut i32;
        v8_isolate::Isolate::set_use_counter_callback(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(mock_use_counter_callback_plain),
        );
        // Compat fix: RegExp.prototype.sticky == undefined; UseCounter tracks it
        let result_sticky =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"RegExp.prototype.sticky".as_ptr(),
            );
        check_eq!(1, use_counts[11], c"1 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]");
        check_eq!(0, use_counts[12], c"0 == use_counts[v8::Isolate::kRegExpPrototypeToString]");
        check!(Value::is_undefined(Local::<Value>::arrow(&raw const result_sticky)), c"resultSticky->IsUndefined()");
        // re.sticky has appropriate value and doesn't touch UseCounter
        let result_re_sticky =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"/a/.sticky".as_ptr(),
            );
        check_eq!(1, use_counts[11], c"1 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]");
        check_eq!(0, use_counts[12], c"0 == use_counts[v8::Isolate::kRegExpPrototypeToString]");
        check!(Value::is_false(Local::<Value>::arrow(&raw const result_re_sticky)), c"resultReSticky->IsFalse()");
        // When the getter is called on another object, throw an exception
        // and don't increment the UseCounter
        let result_sticky_error = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var exception;try {   Object.getOwnPropertyDescriptor(RegExp.prototype, 'sticky')      .get.call(null);} catch (e) {  exception = e;}exception".as_ptr());
        check_eq!(1, use_counts[11], c"1 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]");
        check_eq!(0, use_counts[12], c"0 == use_counts[v8::Isolate::kRegExpPrototypeToString]");
        check!(
            Value::is_object(Local::<Value>::arrow(&raw const result_sticky_error)),
            c"resultStickyError->IsObject()"
        );
        // RegExp.prototype.toString() returns '/(?:)/' as a compatibility fix;
        // a UseCounter is incremented to track it.
        let result_to_string =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"RegExp.prototype.toString().length".as_ptr(),
            );
        check_eq!(2, use_counts[11], c"2 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]");
        check_eq!(1, use_counts[12], c"1 == use_counts[v8::Isolate::kRegExpPrototypeToString]");
        check!(Value::is_int32(Local::<Value>::arrow(&raw const result_to_string)), c"resultToString->IsInt32()");
        check_eq!(
            6,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&raw const result_to_string),
                v8_isolate::Isolate::get_current_context(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            )),
            c"6 == resultToString->Int32Value(isolate()->GetCurrentContext()).FromJust()"
        );
        // .toString() works on normal RegExps
        let result_re_to_string =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"/a/.toString().length".as_ptr(),
            );
        check_eq!(2, use_counts[11], c"2 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]");
        check_eq!(1, use_counts[12], c"1 == use_counts[v8::Isolate::kRegExpPrototypeToString]");
        check!(Value::is_int32(Local::<Value>::arrow(&raw const result_re_to_string)), c"resultReToString->IsInt32()");
        check_eq!(
            3,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&raw const result_re_to_string),
                v8_isolate::Isolate::get_current_context(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            )),
            c"3 == resultReToString->Int32Value(isolate()->GetCurrentContext()).FromJust()"
        );
        // .toString() throws on non-RegExps that aren't RegExp.prototype
        let result_to_string_error = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"var exception;try { RegExp.prototype.toString.call(null) }catch (e) { exception = e; }exception".as_ptr(),
        );
        check_eq!(2, use_counts[11], c"2 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]");
        check_eq!(1, use_counts[12], c"1 == use_counts[v8::Isolate::kRegExpPrototypeToString]");
        check!(
            Value::is_object(Local::<Value>::arrow(&raw const result_to_string_error)),
            c"resultToStringError->IsObject()"
        );
        *GLOBAL_USE_COUNTS.p() = std::ptr::null_mut::<i32>();
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_USE_COUNT_REGEXP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_use_count_regexp_test_test_info() {
    *REGEXP_TEST_WITH_CONTEXT_USE_COUNT_REGEXP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestWithContextUseCountRegExpTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UseCountRegExp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2009,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2009,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2009,
            ),
            UniquePtrRegExpTestWithContextUseCountRegExpTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestWithContextUseCountRegExpTest>>(TestFactoryImplVtable::<RegExpTestWithContextUseCountRegExpTest>::new_regexp_test_with_context_use_count_regexp_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContextUseCountRegExpTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_WITH_CONTEXT_USE_COUNT_REGEXP_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test that ES2015+ RegExp compatibility fixes are in place, that they
        // are not overly broad, and the appropriate UseCounters are incremented
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestWithContextUseCountRegExpTestVtable {
        destroy: RegExpTestWithContextUseCountRegExpTest::destroy,
        delete: |p0| unsafe {
            RegExpTestWithContextUseCountRegExpTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestWithContextUseCountRegExpTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalStringResource {
    pub base: ExternalOneByteStringResource,
}

impl UncachedExternalStringResource {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new() };
        this.base.base.vptr = &raw const UNCACHED_EXTERNAL_STRING_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { c"abcdefghijklmnopqrstuvwxyz".as_ptr() }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { 26 }

    #[inline]
    pub unsafe fn is_cacheable(this: *const Self) -> bool { false }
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
        type_info: std::ptr::null(),
        slots: UncachedExternalStringResourceVtable {
            destroy: UncachedExternalStringResource::destroy,
            delete: |p0| unsafe {
                UncachedExternalStringResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: UncachedExternalStringResource::is_cacheable,
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: UncachedExternalStringResource::data,
            length: UncachedExternalStringResource::length,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextUncachedExternalStringTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestWithContextUncachedExternalStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let external = MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_external_one_byte(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), rt::new_at(rt::operator_new(size_of::<UncachedExternalStringResource>()) as *mut UncachedExternalStringResource, UncachedExternalStringResource::new()) as *mut ExternalOneByteStringResource));
        let _cmp = cmp_eq_impl_map(
            HeapObject::map(
                Utils::open_direct_handle_string(Local::<v8_primitive::String>::deref(&raw const external))
                    .arrow()
                    .arrow()
                    .arrow() as *const HeapObject,
            ),
            ReadOnlyRoots::from_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))
            .uncached_external_one_byte_string_map(),
        );
        rt::check!(_cmp, v8_fatal, c"v8::Utils::OpenDirectHandle(*external)->map() == ReadOnlyRoots(i_isolate()).uncached_external_one_byte_string_map()");
        let global = Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        )));
        Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&raw const global),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"external".as_ptr(),
            )),
            Local::<Value>::from_local(external),
        ));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"var re = /y(.)/; re.test('ab');".as_ptr(),
        );
        // TODO(v8:12781): once IsString matcher is added in
        // gmock-support.h, we could replace this.
        let result =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"external.substring(1).match(re)[1]".as_ptr(),
            );
        check!(Value::is_string(Local::<Value>::arrow(&raw const result)), c"result->IsString()");
        rt::object!(utf8 = Utf8Value::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), result));
        check_eq!(0, strcmp(c"z".as_ptr(), Utf8Value::deref(utf8)), c"0 == strcmp(\"z\", *utf8)");
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_UNCACHED_EXTERNAL_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_uncached_external_string_test_test_info() {
    *REGEXP_TEST_WITH_CONTEXT_UNCACHED_EXTERNAL_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestWithContextUncachedExternalStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UncachedExternalString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2082,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2082,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2082,
            ),
            UniquePtrRegExpTestWithContextUncachedExternalStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestWithContextUncachedExternalStringTest>>(TestFactoryImplVtable::<RegExpTestWithContextUncachedExternalStringTest>::new_regexp_test_with_context_uncached_external_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContextUncachedExternalStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_WITH_CONTEXT_UNCACHED_EXTERNAL_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestWithContextUncachedExternalStringTestVtable {
        destroy: RegExpTestWithContextUncachedExternalStringTest::destroy,
        delete: |p0| unsafe {
            RegExpTestWithContextUncachedExternalStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestWithContextUncachedExternalStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Test bytecode peephole optimization

pub unsafe fn create_peephole_no_change_bytecode(m: *mut RegExpMacroAssembler) {
    let mut fail = Label::new();
    let mut backtrack = Label::new();
    ((**(m as *const *const RegExpMacroAssemblerVtable)).push_backtrack)(m, &raw mut fail);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_not_at_start)(m, 0, std::ptr::null_mut::<Label>());
    RegExpMacroAssembler::load_current_character(
        m,
        2,
        std::ptr::null_mut::<Label>(),
        true,
        1,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_not_character)(
        m,
        b'o' as u32,
        std::ptr::null_mut::<Label>(),
    );
    RegExpMacroAssembler::load_current_character(
        m,
        1,
        std::ptr::null_mut::<Label>(),
        false,
        1,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_not_character)(
        m,
        b'o' as u32,
        std::ptr::null_mut::<Label>(),
    );
    RegExpMacroAssembler::load_current_character(
        m,
        0,
        std::ptr::null_mut::<Label>(),
        false,
        1,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_not_character)(
        m,
        b'f' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).write_current_position_to_register)(m, 0, 0);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).write_current_position_to_register)(m, 1, 3);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(m, 3);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).push_backtrack)(m, &raw mut backtrack);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).succeed)(m);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut backtrack);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).backtrack)(m);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut fail);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).fail)(m);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeNoChangeTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestPeepholeNoChangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(handles::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(orig = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        rt::object!(opt = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        create_peephole_no_change_bytecode(orig as *mut RegExpMacroAssembler);
        create_peephole_no_change_bytecode(opt as *mut RegExpMacroAssembler);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<5>(
            factory,
            rt::literal(b"^foo\0"),
            AllocationType::Young,
        ));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, false);
        let array = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(orig, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
            array.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
        ));
        let byte_array = PrimitiveArrayBaseTrustedByteArray::begin(
            array.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
        );
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, true);
        let array_optimized = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(opt, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let byte_array_optimized = PrimitiveArrayBaseTrustedByteArray::begin(
            array_optimized.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
        );
        check_eq!(
            0,
            rt::memcmp(byte_array as *const rt::c_void, byte_array_optimized as *const rt::c_void, length as usize),
            c"0 == memcmp(byte_array, byte_array_optimized, length)"
        );
    }
}

pub static REGEXP_TEST_PEEPHOLE_NO_CHANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_no_change_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_NO_CHANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestPeepholeNoChangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PeepholeNoChange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2124,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2124,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2124,
            ),
            UniquePtrRegExpTestPeepholeNoChangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestPeepholeNoChangeTest>>(
                    TestFactoryImplVtable::<RegExpTestPeepholeNoChangeTest>::new_regexp_test_peephole_no_change_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestPeepholeNoChangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_PEEPHOLE_NO_CHANGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: RegExpTestPeepholeNoChangeTestVtable {
            destroy: RegExpTestPeepholeNoChangeTest::destroy,
            delete: |p0| unsafe {
                RegExpTestPeepholeNoChangeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RegExpTestPeepholeNoChangeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn create_peephole_skip_until_bit_in_table_bytecode(m: *mut RegExpMacroAssembler, factory: *mut Factory) {
    let bit_table = FactoryBase::<Factory>::new_byte_array(
        factory as *mut FactoryBase<Factory>,
        RegExpMacroAssembler::TABLE_SIZE as u32,
        AllocationType::Old,
        AllocationAlignment::TaggedAligned,
    );
    for i in 0..RegExpMacroAssembler::TABLE_SIZE as u32 {
        <PrimitiveArrayBase<ByteArray, u8>>::set(
            bit_table.arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
            i as i32,
            0,
        );
    }
    let mut start = Label::new();
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut start);
    RegExpMacroAssembler::load_current_character(
        m,
        0,
        std::ptr::null_mut::<Label>(),
        true,
        1,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_bit_in_table)(
        m,
        rt::same_bytes(bit_table),
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(m, 1);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).go_to)(m, &raw mut start);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeSkipUntilBitInTableTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestPeepholeSkipUntilBitInTableTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(handles::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(orig = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        rt::object!(opt = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        create_peephole_skip_until_bit_in_table_bytecode(orig as *mut RegExpMacroAssembler, factory);
        create_peephole_skip_until_bit_in_table_bytecode(opt as *mut RegExpMacroAssembler, factory);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<6>(
            factory,
            rt::literal(b"dummy\0"),
            AllocationType::Young,
        ));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, false);
        let array = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(orig, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
            array.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
        ));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, true);
        let array_optimized = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(opt, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let length_optimized = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
            array_optimized.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
        ));
        let length_expected: u32 = 48;
        let length_optimized_expected: u32 = 40;
        check_eq_2!(length, length_expected, c"length == length_expected");
        check_eq_2!(length_optimized, length_optimized_expected, c"length_optimized == length_optimized_expected");
        let _cmp = cmp_eq_impl_bytecode(Bytecode::SkipUntilBitInTable, get_bytecode(array_optimized, 0));
        rt::check!(_cmp, v8_fatal, c"REB::kSkipUntilBitInTable == GetBytecode(array_optimized, 0)");
        let _cmp = cmp_eq_impl_bytecode(
            Bytecode::Backtrack,
            get_bytecode(array_optimized, Bytecodes::size(Bytecode::SkipUntilBitInTable) as i32),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"REB::kBacktrack == GetBytecode(array_optimized, regexp::Bytecodes::Size(REB::kSkipUntilBitInTable))"
        );
    }
}

pub static REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_BIT_IN_TABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_skip_until_bit_in_table_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_BIT_IN_TABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestPeepholeSkipUntilBitInTableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PeepholeSkipUntilBitInTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2170,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2170,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2170,
            ),
            UniquePtrRegExpTestPeepholeSkipUntilBitInTableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestPeepholeSkipUntilBitInTableTest>>(TestFactoryImplVtable::<RegExpTestPeepholeSkipUntilBitInTableTest>::new_regexp_test_peephole_skip_until_bit_in_table_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestPeepholeSkipUntilBitInTableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_BIT_IN_TABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestPeepholeSkipUntilBitInTableTestVtable {
        destroy: RegExpTestPeepholeSkipUntilBitInTableTest::destroy,
        delete: |p0| unsafe {
            RegExpTestPeepholeSkipUntilBitInTableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestPeepholeSkipUntilBitInTableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn create_peephole_skip_until_char_bytecode(m: *mut RegExpMacroAssembler) {
    let mut start = Label::new();
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut start);
    RegExpMacroAssembler::load_current_character(m, 0, std::ptr::null_mut::<Label>(), true, 1, 2);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(
        m,
        b'x' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(m, 1);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).go_to)(m, &raw mut start);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeSkipUntilCharTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestPeepholeSkipUntilCharTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(handles::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(orig = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        rt::object!(opt = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        create_peephole_skip_until_char_bytecode(orig as *mut RegExpMacroAssembler);
        create_peephole_skip_until_char_bytecode(opt as *mut RegExpMacroAssembler);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<6>(
            factory,
            rt::literal(b"dummy\0"),
            AllocationType::Young,
        ));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, false);
        let array = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(orig, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
            array.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
        ));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, true);
        let array_optimized = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(opt, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let length_optimized = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
            array_optimized.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
        ));
        let length_expected: u32 = 32;
        let length_optimized_expected: u32 = 24;
        check_eq_2!(length, length_expected, c"length == length_expected");
        check_eq_2!(length_optimized, length_optimized_expected, c"length_optimized == length_optimized_expected");
        let _cmp = cmp_eq_impl_bytecode(Bytecode::SkipUntilChar, get_bytecode(array_optimized, 0));
        rt::check!(_cmp, v8_fatal, c"REB::kSkipUntilChar == GetBytecode(array_optimized, 0)");
        let _cmp = cmp_eq_impl_bytecode(
            Bytecode::Backtrack,
            get_bytecode(array_optimized, Bytecodes::size(Bytecode::SkipUntilChar) as i32),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"REB::kBacktrack == GetBytecode(array_optimized, regexp::Bytecodes::Size(REB::kSkipUntilChar))"
        );
    }
}

pub static REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_skip_until_char_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestPeepholeSkipUntilCharTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PeepholeSkipUntilChar".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2223,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2223,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2223,
            ),
            UniquePtrRegExpTestPeepholeSkipUntilCharTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestPeepholeSkipUntilCharTest>>(TestFactoryImplVtable::<RegExpTestPeepholeSkipUntilCharTest>::new_regexp_test_peephole_skip_until_char_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestPeepholeSkipUntilCharTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestPeepholeSkipUntilCharTestVtable {
        destroy: RegExpTestPeepholeSkipUntilCharTest::destroy,
        delete: |p0| unsafe {
            RegExpTestPeepholeSkipUntilCharTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestPeepholeSkipUntilCharTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn create_peephole_skip_until_char_and_bytecode(m: *mut RegExpMacroAssembler) {
    let mut start = Label::new();
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut start);
    RegExpMacroAssembler::load_current_character(m, 0, std::ptr::null_mut::<Label>(), true, 1, 2);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character_after_and)(
        m,
        b'x' as u32,
        0xFF,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(m, 1);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).go_to)(m, &raw mut start);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeSkipUntilCharAndTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestPeepholeSkipUntilCharAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(handles::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(orig = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        rt::object!(opt = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        create_peephole_skip_until_char_and_bytecode(orig as *mut RegExpMacroAssembler);
        create_peephole_skip_until_char_and_bytecode(opt as *mut RegExpMacroAssembler);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<6>(
            factory,
            rt::literal(b"dummy\0"),
            AllocationType::Young,
        ));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, false);
        let array = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(orig, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
            array.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
        ));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, true);
        let array_optimized = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(opt, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let length_optimized = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
            array_optimized.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
        ));
        let length_expected: u32 = 36;
        let length_optimized_expected: u32 = 28;
        check_eq_2!(length, length_expected, c"length == length_expected");
        check_eq_2!(length_optimized, length_optimized_expected, c"length_optimized == length_optimized_expected");
        let _cmp = cmp_eq_impl_bytecode(Bytecode::SkipUntilCharAnd, get_bytecode(array_optimized, 0));
        rt::check!(_cmp, v8_fatal, c"REB::kSkipUntilCharAnd == GetBytecode(array_optimized, 0)");
        let _cmp = cmp_eq_impl_bytecode(
            Bytecode::Backtrack,
            get_bytecode(array_optimized, Bytecodes::size(Bytecode::SkipUntilCharAnd) as i32),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"REB::kBacktrack == GetBytecode(array_optimized, regexp::Bytecodes::Size(REB::kSkipUntilCharAnd))"
        );
    }
}

pub static REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_skip_until_char_and_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestPeepholeSkipUntilCharAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PeepholeSkipUntilCharAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2276,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2276,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2276,
            ),
            UniquePtrRegExpTestPeepholeSkipUntilCharAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestPeepholeSkipUntilCharAndTest>>(TestFactoryImplVtable::<RegExpTestPeepholeSkipUntilCharAndTest>::new_regexp_test_peephole_skip_until_char_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestPeepholeSkipUntilCharAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_AND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestPeepholeSkipUntilCharAndTestVtable {
        destroy: RegExpTestPeepholeSkipUntilCharAndTest::destroy,
        delete: |p0| unsafe {
            RegExpTestPeepholeSkipUntilCharAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestPeepholeSkipUntilCharAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn create_peephole_skip_until_char_or_char_bytecode(m: *mut RegExpMacroAssembler) {
    let mut start = Label::new();
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut start);
    RegExpMacroAssembler::load_current_character(
        m,
        0,
        std::ptr::null_mut::<Label>(),
        true,
        1,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(
        m,
        b'x' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(
        m,
        b'y' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(m, 1);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).go_to)(m, &raw mut start);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeSkipUntilCharOrCharTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestPeepholeSkipUntilCharOrCharTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(handles::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(orig = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        rt::object!(opt = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        create_peephole_skip_until_char_or_char_bytecode(orig as *mut RegExpMacroAssembler);
        create_peephole_skip_until_char_or_char_bytecode(opt as *mut RegExpMacroAssembler);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<6>(
            factory,
            rt::literal(b"dummy\0"),
            AllocationType::Young,
        ));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, false);
        let array = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(orig, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
            array.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
        ));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, true);
        let array_optimized = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(opt, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let length_optimized = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
            array_optimized.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
        ));
        let length_expected: u32 = 40;
        let length_optimized_expected: u32 = 28;
        check_eq_2!(length, length_expected, c"length == length_expected");
        check_eq_2!(length_optimized, length_optimized_expected, c"length_optimized == length_optimized_expected");
        let _cmp = cmp_eq_impl_bytecode(Bytecode::SkipUntilCharOrChar, get_bytecode(array_optimized, 0));
        rt::check!(_cmp, v8_fatal, c"REB::kSkipUntilCharOrChar == GetBytecode(array_optimized, 0)");
        let _cmp = cmp_eq_impl_bytecode(
            Bytecode::Backtrack,
            get_bytecode(array_optimized, Bytecodes::size(Bytecode::SkipUntilCharOrChar) as i32),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"REB::kBacktrack == GetBytecode(array_optimized, (regexp::Bytecodes::Size(REB::kSkipUntilCharOrChar)))"
        );
    }
}

pub static REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_OR_CHAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_skip_until_char_or_char_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_OR_CHAR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestPeepholeSkipUntilCharOrCharTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PeepholeSkipUntilCharOrChar".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2331,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2331,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2331,
            ),
            UniquePtrRegExpTestPeepholeSkipUntilCharOrCharTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestPeepholeSkipUntilCharOrCharTest>>(TestFactoryImplVtable::<RegExpTestPeepholeSkipUntilCharOrCharTest>::new_regexp_test_peephole_skip_until_char_or_char_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestPeepholeSkipUntilCharOrCharTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_CHAR_OR_CHAR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestPeepholeSkipUntilCharOrCharTestVtable {
        destroy: RegExpTestPeepholeSkipUntilCharOrCharTest::destroy,
        delete: |p0| unsafe {
            RegExpTestPeepholeSkipUntilCharOrCharTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestPeepholeSkipUntilCharOrCharTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn create_peephole_skip_until_gt_or_not_bit_in_table_bytecode(
    m: *mut RegExpMacroAssembler,
    factory: *mut Factory,
) {
    let bit_table = FactoryBase::<Factory>::new_byte_array(
        factory as *mut FactoryBase<Factory>,
        RegExpMacroAssembler::TABLE_SIZE as u32,
        AllocationType::Old,
        AllocationAlignment::TaggedAligned,
    );
    for i in 0..RegExpMacroAssembler::TABLE_SIZE as u32 {
        <PrimitiveArrayBase<ByteArray, u8>>::set(
            bit_table.arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
            i as i32,
            0,
        );
    }
    let mut start = Label::new();
    let mut end = Label::new();
    let mut advance = Label::new();
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut start);
    RegExpMacroAssembler::load_current_character(
        m,
        0,
        std::ptr::null_mut::<Label>(),
        true,
        1,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character_gt)(
        m,
        b'x' as u16,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_bit_in_table)(
        m,
        rt::same_bytes(bit_table),
        &raw mut advance,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).go_to)(m, &raw mut end);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut advance);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(m, 1);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).go_to)(m, &raw mut start);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut end);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(handles::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(orig = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        rt::object!(opt = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        create_peephole_skip_until_gt_or_not_bit_in_table_bytecode(orig as *mut RegExpMacroAssembler, factory);
        create_peephole_skip_until_gt_or_not_bit_in_table_bytecode(opt as *mut RegExpMacroAssembler, factory);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<6>(
            factory,
            rt::literal(b"dummy\0"),
            AllocationType::Young,
        ));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, false);
        let array = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(orig, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
            array.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
        ));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, true);
        let array_optimized = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(opt, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let length_optimized = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
            array_optimized.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
        ));
        let length_expected: u32 = 64;
        let length_optimized_expected: u32 = 40;
        check_eq_2!(length, length_expected, c"length == length_expected");
        check_eq_2!(length_optimized, length_optimized_expected, c"length_optimized == length_optimized_expected");
        let _cmp = cmp_eq_impl_bytecode(Bytecode::SkipUntilGtOrNotBitInTable, get_bytecode(array_optimized, 0));
        rt::check!(_cmp, v8_fatal, c"REB::kSkipUntilGtOrNotBitInTable == GetBytecode(array_optimized, 0)");
        let _cmp = cmp_eq_impl_bytecode(
            Bytecode::Backtrack,
            get_bytecode(array_optimized, Bytecodes::size(Bytecode::SkipUntilGtOrNotBitInTable) as i32),
        );
        rt::check!(_cmp, v8_fatal, c"REB::kBacktrack == GetBytecode(array_optimized, regexp::Bytecodes::Size( REB::kSkipUntilGtOrNotBitInTable))");
    }
}

pub static REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_GT_OR_NOT_BIT_IN_TABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_skip_until_gt_or_not_bit_in_table_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_GT_OR_NOT_BIT_IN_TABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestPeepholeSkipUntilGtOrNotBitInTableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PeepholeSkipUntilGtOrNotBitInTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2396,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2396,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2396,
            ),
            UniquePtrRegExpTestPeepholeSkipUntilGtOrNotBitInTableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest>>(TestFactoryImplVtable::<RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest>::new_regexp_test_peephole_skip_until_gt_or_not_bit_in_table_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_PEEPHOLE_SKIP_UNTIL_GT_OR_NOT_BIT_IN_TABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestPeepholeSkipUntilGtOrNotBitInTableTestVtable {
        destroy: RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest::destroy,
        delete: |p0| unsafe {
            RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestPeepholeSkipUntilGtOrNotBitInTableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn create_peephole_label_fixups_inside_bytecode(
    m: *mut RegExpMacroAssembler,
    dummy_before: *mut Label,
    dummy_after: *mut Label,
    dummy_inside: *mut Label,
) {
    let mut loop_ = Label::new();
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, dummy_before);
    RegExpMacroAssembler::load_current_character(
        m,
        0,
        dummy_before,
        true,
        1,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(m, b'a' as u32, dummy_after);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(m, b'b' as u32, dummy_inside);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut loop_);
    RegExpMacroAssembler::load_current_character(
        m,
        0,
        std::ptr::null_mut::<Label>(),
        true,
        1,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(
        m,
        b'x' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, dummy_inside);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(
        m,
        b'y' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(m, 1);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).go_to)(m, &raw mut loop_);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, dummy_after);
    RegExpMacroAssembler::load_current_character(
        m,
        0,
        dummy_before,
        true,
        1,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(m, b'a' as u32, dummy_after);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(m, b'b' as u32, dummy_inside);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeLabelFixupsInsideTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestPeepholeLabelFixupsInsideTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(handles::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(orig = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        rt::object!(opt = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        let mut dummy_before = Label::new();
        let mut dummy_after = Label::new();
        let mut dummy_inside = Label::new();
        create_peephole_label_fixups_inside_bytecode(
            opt as *mut RegExpMacroAssembler,
            &raw mut dummy_before,
            &raw mut dummy_after,
            &raw mut dummy_inside,
        );
        let mut dummy_before = Label::new();
        let mut dummy_after = Label::new();
        let mut dummy_inside = Label::new();
        create_peephole_label_fixups_inside_bytecode(
            orig as *mut RegExpMacroAssembler,
            &raw mut dummy_before,
            &raw mut dummy_after,
            &raw mut dummy_inside,
        );
        check_eq!(0, dummy_before.pos(), c"0x00 == dummy_before.pos()");
        check_eq!(0x30, dummy_inside.pos(), c"0x30 == dummy_inside.pos()");
        check_eq!(0x40, dummy_after.pos(), c"0x40 == dummy_after.pos()");
        let mut labels: [*const Label; 3] = [&raw const dummy_before, &raw const dummy_after, &raw const dummy_inside];
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<6>(
            factory,
            rt::literal(b"dummy\0"),
            AllocationType::Young,
        ));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, false);
        let array = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(orig, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        for label_idx in 0..3i32 {
            for pos_idx in 0..2i32 {
                let _cmp = logging::cmp_eq_impl_i32_2(
                    (**(&raw mut labels as *mut *const Label).offset(label_idx as isize)).pos(),
                    PrimitiveArrayBaseTrustedByteArray::get(
                        array.arrow().arrow().arrow() as *const PrimitiveArrayBaseTrustedByteArray,
                        *((LABEL_POSITIONS.p() as *const [i32; 3]).offset(label_idx as isize) as *const i32)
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
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, true);
        let array_optimized = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(opt, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        for label_idx in 0..3i32 {
            for pos_idx in 0..2i32 {
                let label_pos = (*((LABEL_POSITIONS.p() as *const [i32; 3]).offset(label_idx as isize) as *const i32)
                    .offset(pos_idx as isize))
                .wrapping_add(*(POS_FIXUPS.p() as *const i32).offset(pos_idx as isize));
                let jump_address = *(PrimitiveArrayBaseTrustedByteArray::begin(
                    array_optimized.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
                )
                .offset(label_pos as isize) as *mut u32) as i32;
                let expected_jump_address = (**(&raw mut labels as *mut *const Label).offset(label_idx as isize))
                    .pos()
                    .wrapping_add(*(TARGET_FIXUPS.p() as *const i32).offset(label_idx as isize));
                check_eq!(expected_jump_address, jump_address, c"expected_jump_address == jump_address");
            }
        }
    }
}

pub static REGEXP_TEST_PEEPHOLE_LABEL_FIXUPS_INSIDE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_label_fixups_inside_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_LABEL_FIXUPS_INSIDE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestPeepholeLabelFixupsInsideTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PeepholeLabelFixupsInside".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2464,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2464,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2464,
            ),
            UniquePtrRegExpTestPeepholeLabelFixupsInsideTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestPeepholeLabelFixupsInsideTest>>(TestFactoryImplVtable::<RegExpTestPeepholeLabelFixupsInsideTest>::new_regexp_test_peephole_label_fixups_inside_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static LABEL_POSITIONS: rt::Const<[[i32; 3]; 4]> =
    rt::Const::new([[8, 0x48, 0], [0x10, 0x50, 0], [0x18, 0x58, 0], [0; 3]]);

pub static POS_FIXUPS: rt::Const<[i32; 2]> = rt::Const::new([0, 4]);

pub static TARGET_FIXUPS: rt::Const<[i32; 3]> = rt::Const::new([0, 4, 4]);

impl RegExpTestPeepholeLabelFixupsInsideTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_PEEPHOLE_LABEL_FIXUPS_INSIDE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestPeepholeLabelFixupsInsideTestVtable {
        destroy: RegExpTestPeepholeLabelFixupsInsideTest::destroy,
        delete: |p0| unsafe {
            RegExpTestPeepholeLabelFixupsInsideTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestPeepholeLabelFixupsInsideTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn create_peephole_label_fixups_complex_bytecode(
    m: *mut RegExpMacroAssembler,
    dummy_before: *mut Label,
    dummy_between: *mut Label,
    dummy_after: *mut Label,
    dummy_inside: *mut Label,
) {
    let mut loop1 = Label::new();
    let mut loop2 = Label::new();
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, dummy_before);
    RegExpMacroAssembler::load_current_character(
        m,
        0,
        dummy_before,
        true,
        1,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(m, b'a' as u32, dummy_between);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(m, b'b' as u32, dummy_after);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(m, b'c' as u32, dummy_inside);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut loop1);
    RegExpMacroAssembler::load_current_character(
        m,
        0,
        std::ptr::null_mut::<Label>(),
        true,
        1,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(
        m,
        b'x' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(
        m,
        b'y' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(m, 1);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).go_to)(m, &raw mut loop1);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, dummy_between);
    RegExpMacroAssembler::load_current_character(
        m,
        0,
        dummy_before,
        true,
        1,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(m, b'a' as u32, dummy_between);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(m, b'b' as u32, dummy_after);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(m, b'c' as u32, dummy_inside);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut loop2);
    RegExpMacroAssembler::load_current_character(
        m,
        0,
        std::ptr::null_mut::<Label>(),
        true,
        1,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(
        m,
        b'x' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, dummy_inside);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(
        m,
        b'y' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(m, 1);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).go_to)(m, &raw mut loop2);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, dummy_after);
    RegExpMacroAssembler::load_current_character(
        m,
        0,
        dummy_before,
        true,
        1,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(m, b'a' as u32, dummy_between);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(m, b'b' as u32, dummy_after);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character)(m, b'c' as u32, dummy_inside);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeLabelFixupsComplexTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestPeepholeLabelFixupsComplexTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(handles::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(orig = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        rt::object!(opt = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        let mut dummy_before = Label::new();
        let mut dummy_between = Label::new();
        let mut dummy_after = Label::new();
        let mut dummy_inside = Label::new();
        create_peephole_label_fixups_complex_bytecode(
            opt as *mut RegExpMacroAssembler,
            &raw mut dummy_before,
            &raw mut dummy_between,
            &raw mut dummy_after,
            &raw mut dummy_inside,
        );
        let mut dummy_before = Label::new();
        let mut dummy_between = Label::new();
        let mut dummy_after = Label::new();
        let mut dummy_inside = Label::new();
        create_peephole_label_fixups_complex_bytecode(
            orig as *mut RegExpMacroAssembler,
            &raw mut dummy_before,
            &raw mut dummy_between,
            &raw mut dummy_after,
            &raw mut dummy_inside,
        );
        check_eq!(0, dummy_before.pos(), c"0x00 == dummy_before.pos()");
        check_eq!(0x48, dummy_between.pos(), c"0x48 == dummy_between.pos()");
        check_eq!(0x80, dummy_inside.pos(), c"0x80 == dummy_inside.pos()");
        check_eq!(0x90, dummy_after.pos(), c"0x90 == dummy_after.pos()");
        let mut labels: [*const Label; 4] =
            [&raw const dummy_before, &raw const dummy_between, &raw const dummy_after, &raw const dummy_inside];
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<6>(
            factory,
            rt::literal(b"dummy\0"),
            AllocationType::Young,
        ));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, false);
        let array = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(orig, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        for label_idx in 0..4i32 {
            for pos_idx in 0..3i32 {
                let _cmp = logging::cmp_eq_impl_i32_2(
                    (**(&raw mut labels as *mut *const Label).offset(label_idx as isize)).pos(),
                    PrimitiveArrayBaseTrustedByteArray::get(
                        array.arrow().arrow().arrow() as *const PrimitiveArrayBaseTrustedByteArray,
                        *((TEST_BODY_LABEL_POSITIONS.p() as *const [i32; 3]).offset(label_idx as isize) as *const i32)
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
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, true);
        let array_optimized = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(opt, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        for label_idx in 0..4i32 {
            for pos_idx in 0..3i32 {
                let label_pos = (*((TEST_BODY_LABEL_POSITIONS.p() as *const [i32; 3]).offset(label_idx as isize)
                    as *const i32)
                    .offset(pos_idx as isize))
                .wrapping_add(*(TEST_BODY_POS_FIXUPS.p() as *const i32).offset(pos_idx as isize));
                let jump_address = *(PrimitiveArrayBaseTrustedByteArray::begin(
                    array_optimized.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
                )
                .offset(label_pos as isize) as *mut u32) as i32;
                let expected_jump_address = (**(&raw mut labels as *mut *const Label).offset(label_idx as isize))
                    .pos()
                    .wrapping_add(*(TEST_BODY_TARGET_FIXUPS.p() as *const i32).offset(label_idx as isize));
                check_eq!(expected_jump_address, jump_address, c"expected_jump_address == jump_address");
            }
        }
    }
}

pub static REGEXP_TEST_PEEPHOLE_LABEL_FIXUPS_COMPLEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_label_fixups_complex_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_LABEL_FIXUPS_COMPLEX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestPeepholeLabelFixupsComplexTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PeepholeLabelFixupsComplex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2571,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2571,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2571,
            ),
            UniquePtrRegExpTestPeepholeLabelFixupsComplexTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestPeepholeLabelFixupsComplexTest>>(TestFactoryImplVtable::<RegExpTestPeepholeLabelFixupsComplexTest>::new_regexp_test_peephole_label_fixups_complex_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_LABEL_POSITIONS: rt::Const<[[i32; 3]; 4]> =
    rt::Const::new([[8, 0x50, 0x98], [0x10, 0x58, 0xa0], [0x18, 0x60, 0xa8], [0x20, 0x68, 0xb0]]);

pub static TEST_BODY_POS_FIXUPS: rt::Const<[i32; 3]> = rt::Const::new([0, -12, -8]);

pub static TEST_BODY_TARGET_FIXUPS: rt::Const<[i32; 4]> = rt::Const::new([0, -12, -8, -8]);

impl RegExpTestPeepholeLabelFixupsComplexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_PEEPHOLE_LABEL_FIXUPS_COMPLEX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestPeepholeLabelFixupsComplexTestVtable {
        destroy: RegExpTestPeepholeLabelFixupsComplexTest::destroy,
        delete: |p0| unsafe {
            RegExpTestPeepholeLabelFixupsComplexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestPeepholeLabelFixupsComplexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

pub unsafe fn emit_masked3_precursor_region(m: *mut RegExpMacroAssembler, bit_table: Handle<ByteArray>) {
    // Region A precursor for skip_until_one_of_masked3. The skip_until_bit_in_table
    // header is itself peephole-derived (LCC+CBIT+ACAG) so that the Masked3 fold
    // is delayed to pass 3.
    let mut start = Label::new();
    let mut after_loop = Label::new();
    let mut bc4 = Label::new();
    let mut bc5 = Label::new();
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut start);
    RegExpMacroAssembler::load_current_character(
        m,
        0,
        &raw mut after_loop,
        true,
        1,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_bit_in_table)(
        m,
        rt::same_bytes(bit_table),
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(m, 1);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).go_to)(m, &raw mut start);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut after_loop);
    RegExpMacroAssembler::load_current_character(m, 0, std::ptr::null_mut::<Label>(), true, 4, 4);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character_after_and)(
        m,
        0x61626364,
        0xffffffff,
        &raw mut bc5,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut bc4);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(m, 1);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).go_to)(m, &raw mut start);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut bc5);
    RegExpMacroAssembler::load_current_character(
        m,
        0,
        &raw mut bc4,
        true,
        4,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character_after_and)(
        m,
        0x65666768,
        0xffffffff,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character_after_and)(
        m,
        0x696a6b6c,
        0xffffffff,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_not_character_after_and)(
        m,
        0x6d6e6f70,
        0xffffffff,
        &raw mut bc4,
    );
}

pub unsafe fn emit_masked_precursor_region(m: *mut RegExpMacroAssembler) {
    // Region B precursor for skip_until_one_of_masked. Folds in pass 2 and emits
    // on_match2 via OffsetAfterSequence.
    let mut start = Label::new();
    let mut second = Label::new();
    let mut adv = Label::new();
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut start);
    RegExpMacroAssembler::load_current_character(m, 0, std::ptr::null_mut::<Label>(), true, 4, 4);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character_after_and)(
        m,
        0x61616161,
        0xffffffff,
        &raw mut second,
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut adv);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(m, 1);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).go_to)(m, &raw mut start);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).bind)(m, &raw mut second);
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_character_after_and)(
        m,
        0x62626262,
        0xffffffff,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssemblerVtable)).check_not_character_after_and)(
        m,
        0x63636363,
        0xffffffff,
        &raw mut adv,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(handles::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(opt = BytecodeGenerator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, RegExpMacroAssembler::LATIN1));
        let bit_table = FactoryBase::<Factory>::new_byte_array(
            factory as *mut FactoryBase<Factory>,
            RegExpMacroAssembler::TABLE_SIZE as u32,
            AllocationType::Old,
            AllocationAlignment::TaggedAligned,
        );
        for i in 0..RegExpMacroAssembler::TABLE_SIZE as u32 {
            <PrimitiveArrayBase<ByteArray, u8>>::set(
                bit_table.arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
                i as i32,
                0,
            );
        }
        emit_masked3_precursor_region(opt as *mut RegExpMacroAssembler, bit_table);
        emit_masked3_precursor_region(opt as *mut RegExpMacroAssembler, bit_table);
        emit_masked_precursor_region(opt as *mut RegExpMacroAssembler);
        let source = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<6>(
            factory,
            rt::literal(b"dummy\0"),
            AllocationType::Young,
        ));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_peephole_optimization, true);
        let array_optimized = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<TrustedByteArray>, TrustedByteArray, HeapObject>(BytecodeGenerator::get_code(opt, create_regexp_data(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source), FlagsPropertyHandlerFlags::new_2()));
        let length_optimized = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
            array_optimized.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
        ));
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
                let on_match2 = *(PrimitiveArrayBaseTrustedByteArray::begin(
                    array_optimized.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
                )
                .offset(pc as isize)
                .offset(on_match2_off as isize) as *mut u32);
                check_lt_2!(on_match2, length_optimized, c"on_match2 < length_optimized");
                check!(
                    Bytecodes::is_valid_jump_target(
                        *PrimitiveArrayBaseTrustedByteArray::begin(
                            array_optimized.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
                        )
                        .offset(on_match2 as isize)
                    ),
                    c"regexp::Bytecodes::IsValidJumpTarget( array_optimized->begin()[on_match2])"
                );
                found = true;
            }
            pc = pc.wrapping_add(Bytecodes::size(bc) as u32);
        }
        check!(found, c"found");
    }
}

pub static REGEXP_TEST_PEEPHOLE_OFFSET_AFTER_SEQUENCE_TRACKED_ACROSS_PASSES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_peephole_offset_after_sequence_tracked_across_passes_test_test_info() {
    *REGEXP_TEST_PEEPHOLE_OFFSET_AFTER_SEQUENCE_TRACKED_ACROSS_PASSES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PeepholeOffsetAfterSequenceTrackedAcrossPasses".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2708,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2708,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2708,
            ),
            UniquePtrRegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest>,
                >(TestFactoryImplVtable::<
                    RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest,
                >::new_regexp_test_peephole_offset_after_sequence_tracked_across_passes_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_PEEPHOLE_OFFSET_AFTER_SEQUENCE_TRACKED_ACROSS_PASSES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTestVtable {
        destroy: RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest::destroy,
        delete: |p0| unsafe {
            RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestPeepholeOffsetAfterSequenceTrackedAcrossPassesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(f = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).regexp_tier_up, false));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let re = Utils::open_direct_handle_regexp(Local::<v8_regexp::RegExp>::deref(
            &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"const r = /\\p{L}\\p{L}\\p{L}/u; r.exec('\\u200b'); r;".as_ptr(),
            )
            .as_regexp(),
        ));
        let data = JSRegExp::data(
            re.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        let re_data = trusted_cast::<Tagged<RegExpData>, Tagged<IrRegExpData>, IrRegExpData, RegExpData>(data);
        if IrRegExpData::has_bytecode(re_data.arrow(), IS_NOT_LATIN1) {
            // On x64, excessive inlining produced >250KB.
            let _cmp = cmp_lt_impl(
                PrimitiveArrayBaseTrustedByteArray::allocated_size(
                    IrRegExpData::bytecode(re_data.arrow(), IS_NOT_LATIN1).arrow()
                        as *const PrimitiveArrayBaseTrustedByteArray,
                ),
                MAX_SIZE,
            );
            rt::check!(_cmp, v8_fatal, c"re_data->bytecode(kIsNotLatin1)->AllocatedSize() < kMaxSize");
        } else if IrRegExpData::has_code(re_data.arrow(), IS_NOT_LATIN1) {
            let code = IrRegExpData::code(
                re_data.arrow(),
                IsolateForSandbox::new::<Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
                IS_NOT_LATIN1,
            );
            // On x64, excessive inlining produced >360KB.
            let _cmp = cmp_lt_impl(HeapObject::size(code.arrow() as *const HeapObject), MAX_SIZE);
            rt::check!(_cmp, v8_fatal, c"code->Size() < kMaxSize");
            let _cmp = cmp_eq_impl_code_kind(Code::kind(code.arrow()), CodeKind::REGEXP);
            rt::check!(_cmp, v8_fatal, c"code->kind() == CodeKind::REGEXP");
        } else {
            unreachable!();
        }
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_UNICODE_PROPERTY_ESCAPE_CODE_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_unicode_property_escape_code_size_test_test_info() {
    *REGEXP_TEST_WITH_CONTEXT_UNICODE_PROPERTY_ESCAPE_CODE_SIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestWithContextUnicodePropertyEscapeCodeSizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnicodePropertyEscapeCodeSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2755,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2755,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2755,
            ),
            UniquePtrRegExpTestWithContextUnicodePropertyEscapeCodeSizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest>>(TestFactoryImplVtable::<RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest>::new_regexp_test_with_context_unicode_property_escape_code_size_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const MAX_SIZE: i32 = 200 * KB;

pub const IS_NOT_LATIN1: bool = false;

impl RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_WITH_CONTEXT_UNICODE_PROPERTY_ESCAPE_CODE_SIZE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestWithContextUnicodePropertyEscapeCodeSizeTestVtable {
        destroy: RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest::destroy,
        delete: |p0| unsafe {
            RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestWithContextUnicodePropertyEscapeCodeSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpExecData {
    pub isolate: *mut Isolate,
    pub regexp: Handle<JSRegExp>,
    pub subject: Handle<String>,
}

impl RegExpExecData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            isolate: std::ptr::null_mut::<Isolate>(),
            regexp: Handle::<JSRegExp>::new(),
            subject: Handle::<String>::new(),
        }
    }
}

pub unsafe fn regexp_exec(d: *const RegExpExecData) -> DirectHandle<Object> {
    RegExp::exec_single(
        (*d).isolate,
        DirectHandle::<JSRegExp>::from_handle((*d).regexp),
        DirectHandle::<String>::from_handle((*d).subject),
        0,
        DirectHandle::<RegExpMatchInfo>::from_handle(Isolate::regexp_last_match_info((*d).isolate)),
    )
    .to_handle_checked()
}

pub unsafe fn reenter_regexp(isolate: *mut v8_isolate::Isolate, data: *mut rt::c_void) {
    let d = data as *mut RegExpExecData;
    let result = regexp_exec(d);
    check!(is_null_object(result.deref_object()), c"IsNull(*result)");
}

/// Tests reentrant irregexp calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextRegExpInterruptReentrantExecutionTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestWithContextRegExpInterruptReentrantExecutionTest {
    pub unsafe fn test_body(this: *mut Self) {
        check!(!(*V8_FLAGS.p()).jitless.to_bool(), c"!v8_flags.jitless");
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).regexp_tier_up, false); // Enter irregexp, not the interpreter.
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let mut d = RegExpExecData::new();
        d.isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ) as *mut Isolate;
        d.regexp =
            Utils::open_handle_regexp(
                Local::<v8_regexp::RegExp>::deref(
                    &MaybeLocal::<v8_regexp::RegExp>::to_local_checked(
                        &mut v8_regexp::RegExp::make(
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >,
                            ),
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"(a*)*x".as_ptr(),
                            ),
                            v8_regexp::RegExp::NONE,
                        ),
                    ),
                ),
            );
        d.subject = Utils::open_handle_ptr(Local::<v8_primitive::String>::deref(&WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::new_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"aaaa".as_ptr(),
        )));
        v8_isolate::Isolate::request_interrupt(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(reenter_regexp),
            &raw mut d as *mut rt::c_void,
        );
        let result = regexp_exec(&raw const d);
        check!(is_null_object(result.deref_object()), c"IsNull(*result)");
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_REGEXP_INTERRUPT_REENTRANT_EXECUTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_regexp_interrupt_reentrant_execution_test_test_info() {
    *REGEXP_TEST_WITH_CONTEXT_REGEXP_INTERRUPT_REENTRANT_EXECUTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestWithContextRegExpInterruptReentrantExecutionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RegExpInterruptReentrantExecution".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2805,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2805,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2805,
            ),
            UniquePtrRegExpTestWithContextRegExpInterruptReentrantExecutionTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RegExpTestWithContextRegExpInterruptReentrantExecutionTest>,
                >(TestFactoryImplVtable::<
                    RegExpTestWithContextRegExpInterruptReentrantExecutionTest,
                >::new_regexp_test_with_context_regexp_interrupt_reentrant_execution_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContextRegExpInterruptReentrantExecutionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_WITH_CONTEXT_REGEXP_INTERRUPT_REENTRANT_EXECUTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Tests reentrant irregexp calls.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestWithContextRegExpInterruptReentrantExecutionTestVtable {
        destroy: RegExpTestWithContextRegExpInterruptReentrantExecutionTest::destroy,
        delete: |p0| unsafe {
            RegExpTestWithContextRegExpInterruptReentrantExecutionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestWithContextRegExpInterruptReentrantExecutionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestQuickCheckDeterminesPerfectlyTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestQuickCheckDeterminesPerfectlyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        // Create an EndNode to serve as the successor.
        let mut accept = Zone::make_end_node(zone, EndNodeAction::ACCEPT, FlagsPropertyHandlerFlags::new_2(), zone);
        let check_determines_perfectly =
            RegExpTestQuickCheckDeterminesPerfectlyTestTestBodyClosure { zone, accept: &raw mut accept, this_: this };
        // 1. Singleton range 'a' (always perfect)
        let ranges = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(1, zone));
        ZoneList::<CharacterRange>::add(ranges, &CharacterRange::singleton(b'a' as u32), zone);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        RegExpTestQuickCheckDeterminesPerfectlyTestTestBodyClosure::call(
                            &raw const check_determines_perfectly,
                            ranges,
                            true
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        2848,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"check_determines_perfectly(ranges, true)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        // 2. Disjoint ranges containing 'a' and 'A' (perfect, differing in 1 bit:
        // 0x20)
        let ranges = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(2, zone));
        ZoneList::<CharacterRange>::add(ranges, &CharacterRange::singleton(b'a' as u32), zone);
        ZoneList::<CharacterRange>::add(ranges, &CharacterRange::singleton(b'A' as u32), zone);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        RegExpTestQuickCheckDeterminesPerfectlyTestTestBodyClosure::call(
                            &raw const check_determines_perfectly,
                            ranges,
                            true
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        2858,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"check_determines_perfectly(ranges, true)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        // 3. Disjoint ranges 'a', 'A', 'b', 'B' (not perfect, zero bits = 3 (0x20,
        // 0x02, 0x01), combinations = 8, total = 4)
        let ranges = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(4, zone));
        ZoneList::<CharacterRange>::add(ranges, &CharacterRange::singleton(b'a' as u32), zone);
        ZoneList::<CharacterRange>::add(ranges, &CharacterRange::singleton(b'A' as u32), zone);
        ZoneList::<CharacterRange>::add(ranges, &CharacterRange::singleton(b'b' as u32), zone);
        ZoneList::<CharacterRange>::add(ranges, &CharacterRange::singleton(b'B' as u32), zone);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        RegExpTestQuickCheckDeterminesPerfectlyTestTestBodyClosure::call(
                            &raw const check_determines_perfectly,
                            ranges,
                            true
                        )
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        2870,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"check_determines_perfectly(ranges, true)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        // 4. Non-canonical ranges that overlap but can be canonicalized into a
        // perfect check. E.g., 'a' and 'a' (redundant), or overlapping ranges like
        // [0, 2] and [1, 3] which canonicalize to [0, 3] (perfect, zero bits = 2)
        let ranges = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(2, zone));
        ZoneList::<CharacterRange>::add(ranges, &CharacterRange::range(0, 2), zone);
        ZoneList::<CharacterRange>::add(ranges, &CharacterRange::range(1, 3), zone);
        // Canonicalized to [0, 3] (4 characters: 0, 1, 2, 3), zero bits = 2,
        // perfect! Without canonicalization, total_characters would be counted as 3
        // + 3 = 6, which != 4, and would fail determines_perfectly.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        RegExpTestQuickCheckDeterminesPerfectlyTestTestBodyClosure::call(
                            &raw const check_determines_perfectly,
                            ranges,
                            true
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        2884,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"check_determines_perfectly(ranges, true)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        // 5. Perfect single range [\x60-\x63] (diff = 3, contiguous block of trailing
        // 1s, starts at boundary)
        let ranges = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(1, zone));
        ZoneList::<CharacterRange>::add(ranges, &CharacterRange::range(0x60, 0x63), zone);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        RegExpTestQuickCheckDeterminesPerfectlyTestTestBodyClosure::call(
                            &raw const check_determines_perfectly,
                            ranges,
                            true
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        2893,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"check_determines_perfectly(ranges, true)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        // 6. Imperfect single range [\x61-\x62] (diff = 3, starts at incorrect
        // boundary, e.g. not aligned with block of 4)
        let ranges = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(1, zone));
        ZoneList::<CharacterRange>::add(ranges, &CharacterRange::range(0x61, 0x62), zone);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        RegExpTestQuickCheckDeterminesPerfectlyTestTestBodyClosure::call(
                            &raw const check_determines_perfectly,
                            ranges,
                            true
                        )
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        2902,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"check_determines_perfectly(ranges, true)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        // 7. Imperfect single range [\x60-\x62] (diff = 2, non-contiguous block of
        // trailing 1s, i.e. bit 0 is fixed)
        let ranges = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(1, zone));
        ZoneList::<CharacterRange>::add(ranges, &CharacterRange::range(0x60, 0x62), zone);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        RegExpTestQuickCheckDeterminesPerfectlyTestTestBodyClosure::call(
                            &raw const check_determines_perfectly,
                            ranges,
                            true
                        )
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        2911,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"check_determines_perfectly(ranges, true)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static REGEXP_TEST_QUICK_CHECK_DETERMINES_PERFECTLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_quick_check_determines_perfectly_test_test_info() {
    *REGEXP_TEST_QUICK_CHECK_DETERMINES_PERFECTLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestQuickCheckDeterminesPerfectlyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"QuickCheckDeterminesPerfectly".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2824,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2824,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2824,
            ),
            UniquePtrRegExpTestQuickCheckDeterminesPerfectlyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestQuickCheckDeterminesPerfectlyTest>>(TestFactoryImplVtable::<RegExpTestQuickCheckDeterminesPerfectlyTest>::new_regexp_test_quick_check_determines_perfectly_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestQuickCheckDeterminesPerfectlyTestTestBodyClosure {
    pub zone: *mut Zone,
    pub accept: *mut *mut EndNode,
    pub this_: *mut RegExpTestQuickCheckDeterminesPerfectlyTest,
}

impl RegExpTestQuickCheckDeterminesPerfectlyTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ranges: *mut ZoneList<CharacterRange>, is_one_byte: bool) -> bool {
        let node = TextNode::create_for_character_ranges(
            (*this).zone,
            ranges,
            false,
            *(*this).accept as *mut Node,
            FlagsPropertyHandlerFlags::new_2(),
        );
        rt::local!(compiler = Compiler::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate((*this).this_ as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), (*this).zone, 0, FlagsPropertyHandlerFlags::new_2(), is_one_byte));
        rt::local!(details = QuickCheckDetails::construct(1));
        TextNode::get_quick_check_details(node, details, compiler, 0, false, Node::RECURSION_BUDGET);
        (*QuickCheckDetails::positions(details, 0)).determines_perfectly
    }
}

impl RegExpTestQuickCheckDeterminesPerfectlyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_QUICK_CHECK_DETERMINES_PERFECTLY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestQuickCheckDeterminesPerfectlyTestVtable {
        destroy: RegExpTestQuickCheckDeterminesPerfectlyTest::destroy,
        delete: |p0| unsafe {
            RegExpTestQuickCheckDeterminesPerfectlyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestQuickCheckDeterminesPerfectlyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub data: ConstVector<i8>,
}

impl OneByteVectorResource {
    #[inline]
    pub unsafe fn new(vector: ConstVector<i8>) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data: vector };
        this.base.base.vptr = &raw const ONE_BYTE_VECTOR_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).data.length() as usize }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data.begin() }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) {}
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
        type_info: std::ptr::null(),
        slots: OneByteVectorResourceVtable {
            destroy: OneByteVectorResource::destroy,
            delete: |p0| unsafe {
                OneByteVectorResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: |p0| unsafe {
                ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
            },
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: OneByteVectorResource::dispose,
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: OneByteVectorResource::data,
            length: OneByteVectorResource::length,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UC16VectorResource {
    pub base: ExternalStringResource,
    pub data: ConstVector<u16>,
}

impl UC16VectorResource {
    #[inline]
    pub unsafe fn new(vector: ConstVector<u16>) -> Self {
        let mut this = Self { base: ExternalStringResource::new(), data: vector };
        this.base.base.vptr = &raw const UC16_VECTOR_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExternalStringResource::destroy(this as *mut ExternalStringResource); }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).data.length() as usize }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (*this).data.begin() }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) {}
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
        type_info: std::ptr::null(),
        slots: UC16VectorResourceVtable {
            destroy: UC16VectorResource::destroy,
            delete: |p0| unsafe {
                UC16VectorResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: |p0| unsafe {
                ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
            },
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: UC16VectorResource::dispose,
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: UC16VectorResource::data,
            length: UC16VectorResource::length,
        },
    },));

pub static ONE_BYTE_STRING_RESOURCE: rt::Global<OneByteVectorResource> = rt::Global::zeroed();

pub unsafe fn start_one_byte_string_resource() {
    *ONE_BYTE_STRING_RESOURCE.p() = OneByteVectorResource::new(ConstVector::<i8>::with_data(
        &raw const (*ONE_BYTE_SUBJECT_STRING.p())[0],
        SUBJECT_STRING_LENGTH as usize,
    ));
}

pub static TWO_BYTE_STRING_RESOURCE: rt::Global<UC16VectorResource> = rt::Global::zeroed();

pub unsafe fn start_two_byte_string_resource() {
    *TWO_BYTE_STRING_RESOURCE.p() = UC16VectorResource::new(ConstVector::<u16>::with_data(
        &raw const (*TWO_BYTE_SUBJECT_STRING.p())[0],
        SUBJECT_STRING_LENGTH as usize,
    ));
}

/// A regexp variant is compiled either to native code (the single-tier or
/// tiered-up pipeline) or to bytecode (--regexp-interpret-all, or before
/// tier-up in the two-tier pipeline). The transition test only cares whether a
/// variant of the given encoding exists, so accept either form.
pub unsafe fn has_compiled_latin1_variant(data: Tagged<IrRegExpData>) -> bool {
    IrRegExpData::has_latin1_code(data.arrow()) || IrRegExpData::has_latin1_bytecode(data.arrow())
}

pub unsafe fn has_compiled_uc16_variant(data: Tagged<IrRegExpData>) -> bool {
    IrRegExpData::has_uc16_code(data.arrow()) || IrRegExpData::has_uc16_bytecode(data.arrow())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptTest {
    /// Interrupt tests rely on quirks of the backtracking engine to trigger
    /// pattern execution long enough s.t. we can reliably trigger an interrupt
    /// while the regexp code is still executing.
    pub fallback_flag: FlagScope<bool>,
    pub i_thread: InterruptTestInterruptThread,
    pub isolate: *mut v8_isolate::Isolate,
    pub context: Global<Context>,
    /// Coordinates between main and interrupt threads.
    pub sem: Semaphore,
    pub subject_string_handle: Persistent<v8_primitive::String>,
    pub regexp_handle: Persistent<v8_regexp::RegExp>,
    pub ran_test_body: atomic<bool, AtomicBaseBool>,
    pub ran_to_completion: atomic<bool, AtomicBaseBool>,
}

impl InterruptTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Persistent::<v8_regexp::RegExp>::destroy(&raw mut (*this).regexp_handle);
        Persistent::<v8_primitive::String>::destroy(&raw mut (*this).subject_string_handle);
        Semaphore::destroy(&raw mut (*this).sem);
        Global::<Context>::destroy(&raw mut (*this).context);
        InterruptTestInterruptThread::destroy(&raw mut (*this).i_thread);
        FlagScope::<bool>::destroy(&raw mut (*this).fallback_flag);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptTestInterruptThread {
    pub base: Thread,
    pub test_body_fn: Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
    pub test: *mut InterruptTest,
}

impl InterruptTestInterruptThread {
    #[inline]
    pub unsafe fn construct(this: *mut Self, test: *mut InterruptTest) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"InterruptTest".as_ptr(), 0));
        (*this).base.vptr = &raw const INTERRUPT_TEST_INTERRUPT_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).test = test;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::check!(!(*this).test_body_fn.is_none(), v8_fatal, c"(test_body_fn_) != nullptr");
        // Wait for JS execution to start.
        Semaphore::wait(&raw mut (*(*this).test).sem);
        // Sleep for a bit to allow irregexp execution to start up, then run the
        // test body.
        OS::sleep(TimeDelta::from_milliseconds(50));
        v8_isolate::Isolate::request_interrupt(
            (*(*this).test).isolate,
            Some(Self::run_test_body),
            (*this).test as *mut rt::c_void,
        );
        v8_isolate::Isolate::request_interrupt(
            (*(*this).test).isolate,
            Some(InterruptTest::signal_semaphore),
            (*this).test as *mut rt::c_void,
        );
        // Wait for the scheduled interrupt to signal.
        Semaphore::wait(&raw mut (*(*this).test).sem);
        // Sleep again to resume irregexp execution, then terminate.
        OS::sleep(TimeDelta::from_milliseconds(50));
        AtomicBaseBool::store(&raw mut (*(*this).test).ran_to_completion.base, true, MEMORY_ORDER_SEQ_CST);
        v8_isolate::Isolate::terminate_execution((*(*this).test).isolate);
    }

    #[inline]
    pub unsafe fn run_test_body(isolate: *mut v8_isolate::Isolate, data: *mut rt::c_void) {
        let instance = data as *mut InterruptTest;
        rt::known((*instance).i_thread.test_body_fn)(isolate, data);
        AtomicBaseBool::store(&raw mut (*instance).ran_test_body.base, true, MEMORY_ORDER_SEQ_CST);
    }

    #[inline]
    pub unsafe fn set_test_body(
        this: *mut Self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
    ) {
        (*this).test_body_fn = callback;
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
    pub unsafe fn construct(this: *mut Self, isolate: *mut v8_isolate::Isolate, context: Local<Context>) {
        FlagScope::<bool>::construct(
            &raw mut (*this).fallback_flag,
            &raw mut (*V8_FLAGS.p()).enable_experimental_regexp_engine_on_excessive_backtracks,
            false,
        );
        InterruptTestInterruptThread::construct(&raw mut (*this).i_thread, this);
        (*this).isolate = isolate;
        (*this).context = Global::<Context>::with_isolate(isolate, context);
        Semaphore::construct(&raw mut (*this).sem, 0);
        (*this).subject_string_handle = Persistent::<v8_primitive::String>::new();
        (*this).regexp_handle = Persistent::<v8_regexp::RegExp>::new();
        (*this).ran_test_body = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).ran_to_completion = atomic::<bool, AtomicBaseBool>::from_d(false);
    }

    #[inline]
    pub unsafe fn run_test(
        this: *mut Self,
        test_body_fn: Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
    ) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        let re = MaybeLocal::<v8_regexp::RegExp>::to_local_checked(&mut v8_regexp::RegExp::make(
            PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate),
            v8_primitive::String::new_from_utf8_literal_with_type::<10, 10>(
                (*this).isolate,
                rt::literal(b"((a*)*)*b\0"),
                NewStringType::Normal,
            ),
            v8_regexp::RegExp::NONE,
        ));
        PersistentBase::<v8_regexp::RegExp>::reset_with_isolate(
            &raw mut (*this).regexp_handle.base,
            (*this).isolate,
            &raw const re,
        );
        InterruptTestInterruptThread::set_test_body(&raw mut (*this).i_thread, test_body_fn);
        check!(Thread::start(&raw mut (*this).i_thread.base), c"i_thread.Start()");
        Self::test_body(this);
        Thread::join(&raw mut (*this).i_thread.base);
    }

    #[inline]
    pub unsafe fn invoke_major_gc(isolate: *mut v8_isolate::Isolate, data: *mut rt::c_void) {
        let i_isolate = isolate as *mut Isolate;
        invoke_atomic_major_gc(i_isolate);
    }

    #[inline]
    pub unsafe fn make_subject_one_byte_external(isolate: *mut v8_isolate::Isolate, data: *mut rt::c_void) {
        let instance = data as *mut Self;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let string = Local::<v8_primitive::String>::make_persistent_base(
            isolate,
            &raw const (*instance).subject_string_handle.base,
        );
        // Externalizing strings is disallowed during API interrupts, but simulate
        // an externalization below to keep testing irregexp's subject reload path.
        check!(
            !v8_primitive::String::can_make_external(
                Local::<v8_primitive::String>::arrow(&raw const string),
                StringEncoding::ONE_BYTE_ENCODING
            ),
            c"!string->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
        check!(
            !v8_primitive::String::make_external_isolate_external_one_byte_string_resource(
                Local::<v8_primitive::String>::arrow(&raw const string),
                isolate,
                ONE_BYTE_STRING_RESOURCE.p() as *mut ExternalOneByteStringResource
            ),
            c"!string->MakeExternal(isolate, &one_byte_string_resource)"
        );
        let _pause_interrupt = rt::scoped(PauseApiInterruptScopeForTesting::new(Self::i_isolate(instance)));
        check!(
            v8_primitive::String::can_make_external(
                Local::<v8_primitive::String>::arrow(&raw const string),
                StringEncoding::ONE_BYTE_ENCODING
            ),
            c"string->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
        check!(
            v8_primitive::String::make_external_isolate_external_one_byte_string_resource(
                Local::<v8_primitive::String>::arrow(&raw const string),
                isolate,
                ONE_BYTE_STRING_RESOURCE.p() as *mut ExternalOneByteStringResource
            ),
            c"string->MakeExternal(isolate, &one_byte_string_resource)"
        );
    }

    #[inline]
    pub unsafe fn make_subject_two_byte_external(isolate: *mut v8_isolate::Isolate, data: *mut rt::c_void) {
        let instance = data as *mut Self;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let string = Local::<v8_primitive::String>::make_persistent_base(
            isolate,
            &raw const (*instance).subject_string_handle.base,
        );
        // Externalizing strings is disallowed during API interrupts, but simulate
        // an externalization below to keep testing irregexp's subject reload path.
        check!(
            !v8_primitive::String::can_make_external(
                Local::<v8_primitive::String>::arrow(&raw const string),
                StringEncoding::TWO_BYTE_ENCODING
            ),
            c"!string->CanMakeExternal(v8::String::Encoding::TWO_BYTE_ENCODING)"
        );
        check!(
            !v8_primitive::String::make_external_isolate(
                Local::<v8_primitive::String>::arrow(&raw const string),
                isolate,
                TWO_BYTE_STRING_RESOURCE.p() as *mut ExternalStringResource
            ),
            c"!string->MakeExternal(isolate, &two_byte_string_resource)"
        );
        let _pause_interrupt = rt::scoped(PauseApiInterruptScopeForTesting::new(Self::i_isolate(instance)));
        check!(
            v8_primitive::String::can_make_external(
                Local::<v8_primitive::String>::arrow(&raw const string),
                StringEncoding::TWO_BYTE_ENCODING
            ),
            c"string->CanMakeExternal(v8::String::Encoding::TWO_BYTE_ENCODING)"
        );
        check!(
            v8_primitive::String::make_external_isolate(
                Local::<v8_primitive::String>::arrow(&raw const string),
                isolate,
                TWO_BYTE_STRING_RESOURCE.p() as *mut ExternalStringResource
            ),
            c"string->MakeExternal(isolate, &two_byte_string_resource)"
        );
    }

    #[inline]
    pub unsafe fn two_byte_subject_to_one_byte(isolate: *mut v8_isolate::Isolate, data: *mut rt::c_void) {
        let instance = data as *mut Self;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let i_isolate = isolate as *mut Isolate;
        let re = PersistentBase::<v8_regexp::RegExp>::get(&raw const (*instance).regexp_handle.base, isolate);
        let regexp = Utils::open_direct_handle_regexp(Local::<v8_regexp::RegExp>::deref(&raw const re));
        // We executed on a two-byte subject so far, so we expect only a two-byte
        // variant to be present.
        let re_data = checked_cast_tagged::<RegExpData, Tagged<IrRegExpData>, IrRegExpData, CastTraitsIrRegExpData, ()>(
            JSRegExp::data(regexp.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(i_isolate)),
        );
        check!(!has_compiled_latin1_variant(re_data), c"!HasCompiledLatin1Variant(re_data)");
        check!(has_compiled_uc16_variant(re_data), c"HasCompiledUc16Variant(re_data)");
        // Transition the subject string to one-byte by internalizing it.
        // It already contains only one-byte characters.
        let string = Self::get_subject_string(instance);
        check!(
            !v8_primitive::String::is_one_byte(Local::<v8_primitive::String>::arrow(&raw const string)),
            c"!string->IsOneByte()"
        );
        check!(
            v8_primitive::String::contains_only_one_byte(Local::<v8_primitive::String>::arrow(&raw const string)),
            c"string->ContainsOnlyOneByte()"
        );
        // MakeThin is skipped during API interrupts, leaving the subject two-byte.
        v8_primitive::String::internalize_string(Local::<v8_primitive::String>::arrow(&raw const string), isolate);
        check!(
            !v8_primitive::String::is_one_byte(Local::<v8_primitive::String>::arrow(&raw const string)),
            c"!string->IsOneByte()"
        );
        // Simulate a ThinString transition to keep testing irregexp's encoding
        // change recovery path.
        {
            let _pause_interrupt = rt::scoped(PauseApiInterruptScopeForTesting::new(i_isolate));
            v8_primitive::String::internalize_string(Local::<v8_primitive::String>::arrow(&raw const string), isolate);
        }
        check!(
            v8_primitive::String::is_one_byte(Local::<v8_primitive::String>::arrow(&raw const string)),
            c"string->IsOneByte()"
        );
    }

    #[inline]
    pub unsafe fn iterate_stack(isolate: *mut v8_isolate::Isolate, data: *mut rt::c_void) {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let i_isolate = isolate as *mut Isolate;
        rt::object!(state = RegisterState::construct());
        (*state).pc = std::ptr::null_mut::<rt::c_void>();
        (*state).fp = state as *mut rt::c_void;
        (*state).sp = state as *mut rt::c_void;
        rt::local!(
            it = StackFrameIteratorForProfilerForTesting::construct(
                i_isolate,
                (*state).pc as usize,
                (*state).fp as usize,
                (*state).sp as usize,
                (*state).lr as usize,
                Isolate::js_entry_sp(i_isolate)
            )
        );
        while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            // Ideally we'd access the frame a bit (doesn't matter how); but this
            // iterator is very limited in what it may access, and prints run into
            // DCHECKs. So we can't do this:
            // it.frame()->Print(&accumulator, i::StackFrame::OVERVIEW,
            //                   frame_index++);
            StackFrameIteratorForProfilerForTesting::advance(it);
        }
    }

    #[inline]
    pub unsafe fn set_one_byte_subject_string(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        let i_isolate = Self::i_isolate(this);
        // The string must be in old space to support externalization.
        let i_one_byte_string =
            DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                &raw const (*ONE_BYTE_SUBJECT_STRING.p())[0],
                AllocationType::Old,
            ));
        Self::set_subject_string(this, Utils::to_local_string(i_one_byte_string));
    }

    #[inline]
    pub unsafe fn set_two_byte_subject_string(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        let i_isolate = Self::i_isolate(this);
        // The string must be in old space to support externalization.
        let i_two_byte_string = DirectHandle::<String>::from_handle(
            Factory::new_string_from_two_byte(
                Isolate::factory(i_isolate),
                ConstVector::<u16>::with_data(
                    &raw const (*TWO_BYTE_SUBJECT_STRING.p())[0],
                    SUBJECT_STRING_LENGTH as usize,
                ),
                AllocationType::Old,
            )
            .to_handle_checked(),
        );
        Self::set_subject_string(this, Utils::to_local_string(i_two_byte_string));
    }

    #[inline]
    pub unsafe fn set_subject_string(this: *mut Self, subject: Local<v8_primitive::String>) {
        let context = PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate);
        Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_primitive::String::new_from_utf8_literal_with_type::<15, 15>(
                (*this).isolate,
                rt::literal(b"subject_string\0"),
                NewStringType::Normal,
            )),
            Local::<Value>::from_local(subject),
        ));
        PersistentBase::<v8_primitive::String>::reset_with_isolate(
            &raw mut (*this).subject_string_handle.base,
            (*this).isolate,
            &raw const subject,
        );
    }

    #[inline]
    pub unsafe fn get_subject_string(this: *const Self) -> Local<v8_primitive::String> {
        PersistentBase::<v8_primitive::String>::get(&raw const (*this).subject_string_handle.base, (*this).isolate)
    }

    #[inline]
    pub unsafe fn get_regexp(this: *const Self) -> Local<v8_regexp::RegExp> {
        PersistentBase::<v8_regexp::RegExp>::get(&raw const (*this).regexp_handle.base, (*this).isolate)
    }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut Isolate { (*this).isolate as *mut Isolate }

    #[inline]
    pub unsafe fn signal_semaphore(isolate: *mut v8_isolate::Isolate, data: *mut rt::c_void) {
        Semaphore::signal(&raw mut (*(data as *mut Self)).sem);
    }

    #[inline]
    pub unsafe fn test_body(this: *mut Self) {
        check!(
            !AtomicBaseBool::load(&raw const (*this).ran_test_body.base, MEMORY_ORDER_SEQ_CST),
            c"!ran_test_body_.load()"
        );
        check!(
            !AtomicBaseBool::load(&raw const (*this).ran_to_completion.base, MEMORY_ORDER_SEQ_CST),
            c"!ran_to_completion_.load()"
        );
        rt::object!(try_catch = TryCatch::construct((*this).isolate));
        v8_isolate::Isolate::request_interrupt((*this).isolate, Some(Self::signal_semaphore), this as *mut rt::c_void);
        let result = v8_regexp::RegExp::exec_v2(
            Local::<v8_regexp::RegExp>::arrow(&PersistentBase::<v8_regexp::RegExp>::get(
                &raw const (*this).regexp_handle.base,
                (*this).isolate,
            )),
            PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate),
            PersistentBase::<v8_primitive::String>::get(&raw const (*this).subject_string_handle.base, (*this).isolate),
        );
        check!(result.is_empty(), c"result.IsEmpty()");
        check!(TryCatch::has_terminated(try_catch), c"try_catch.HasTerminated()");
        check!(
            AtomicBaseBool::load(&raw const (*this).ran_test_body.base, MEMORY_ORDER_SEQ_CST),
            c"ran_test_body_.load()"
        );
        check!(
            AtomicBaseBool::load(&raw const (*this).ran_to_completion.base, MEMORY_ORDER_SEQ_CST),
            c"ran_to_completion_.load()"
        );
    }
}

impl InterruptTestInterruptThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }
}

pub static INTERRUPT_TEST_INTERRUPT_THREAD_VTABLE: rt::Const<(rt::VTable<InterruptTestInterruptThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InterruptTestInterruptThreadVtable {
            destroy: InterruptTestInterruptThread::destroy,
            delete: |p0| unsafe {
                InterruptTestInterruptThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: InterruptTestInterruptThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

impl rt::Destroy for InterruptTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterruptTest) { InterruptTest::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextInterruptAndInvokeMajorGCTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestWithContextInterruptAndInvokeMajorGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Move all movable objects on GC.
        rt::object!(
            compact_flag = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).compact_on_every_full_gc, true)
        );
        rt::object!(test = InterruptTest::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>)));
        InterruptTest::set_one_byte_subject_string(test);
        InterruptTest::run_test(test, Some(InterruptTest::invoke_major_gc));
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_INVOKE_MAJOR_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_interrupt_and_invoke_major_gc_test_test_info() {
    *REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_INVOKE_MAJOR_GC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestWithContextInterruptAndInvokeMajorGCTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InterruptAndInvokeMajorGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3283,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3283,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3283,
            ),
            UniquePtrRegExpTestWithContextInterruptAndInvokeMajorGCTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestWithContextInterruptAndInvokeMajorGCTest>>(TestFactoryImplVtable::<RegExpTestWithContextInterruptAndInvokeMajorGCTest>::new_regexp_test_with_context_interrupt_and_invoke_major_gc_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContextInterruptAndInvokeMajorGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_INVOKE_MAJOR_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestWithContextInterruptAndInvokeMajorGCTestVtable {
        destroy: RegExpTestWithContextInterruptAndInvokeMajorGCTest::destroy,
        delete: |p0| unsafe {
            RegExpTestWithContextInterruptAndInvokeMajorGCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestWithContextInterruptAndInvokeMajorGCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(test = InterruptTest::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>)));
        InterruptTest::set_one_byte_subject_string(test);
        InterruptTest::run_test(test, Some(InterruptTest::make_subject_one_byte_external));
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_MAKE_SUBJECT_ONE_BYTE_EXTERNAL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_interrupt_and_make_subject_one_byte_external_test_test_info() {
    *REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_MAKE_SUBJECT_ONE_BYTE_EXTERNAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InterruptAndMakeSubjectOneByteExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3291,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3291,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3291,
            ),
            UniquePtrRegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest>>(TestFactoryImplVtable::<RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest>::new_regexp_test_with_context_interrupt_and_make_subject_one_byte_external_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_MAKE_SUBJECT_ONE_BYTE_EXTERNAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTestVtable {
        destroy: RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest::destroy,
        delete: |p0| unsafe {
            RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestWithContextInterruptAndMakeSubjectOneByteExternalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(test = InterruptTest::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>)));
        InterruptTest::set_two_byte_subject_string(test);
        InterruptTest::run_test(test, Some(InterruptTest::make_subject_two_byte_external));
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_MAKE_SUBJECT_TWO_BYTE_EXTERNAL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_interrupt_and_make_subject_two_byte_external_test_test_info() {
    *REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_MAKE_SUBJECT_TWO_BYTE_EXTERNAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InterruptAndMakeSubjectTwoByteExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3297,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3297,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3297,
            ),
            UniquePtrRegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest>>(TestFactoryImplVtable::<RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest>::new_regexp_test_with_context_interrupt_and_make_subject_two_byte_external_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_MAKE_SUBJECT_TWO_BYTE_EXTERNAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTestVtable {
        destroy: RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest::destroy,
        delete: |p0| unsafe {
            RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestWithContextInterruptAndMakeSubjectTwoByteExternalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextInterruptAndIterateStackTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestWithContextInterruptAndIterateStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(tier_up_flag = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).regexp_tier_up, false));
        rt::object!(test = InterruptTest::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>)));
        InterruptTest::set_one_byte_subject_string(test);
        InterruptTest::run_test(test, Some(InterruptTest::iterate_stack));
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_ITERATE_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_interrupt_and_iterate_stack_test_test_info() {
    *REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_ITERATE_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestWithContextInterruptAndIterateStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InterruptAndIterateStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3303,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3303,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3303,
            ),
            UniquePtrRegExpTestWithContextInterruptAndIterateStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegExpTestWithContextInterruptAndIterateStackTest>>(TestFactoryImplVtable::<RegExpTestWithContextInterruptAndIterateStackTest>::new_regexp_test_with_context_interrupt_and_iterate_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContextInterruptAndIterateStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_ITERATE_STACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestWithContextInterruptAndIterateStackTestVtable {
        destroy: RegExpTestWithContextInterruptAndIterateStackTest::destroy,
        delete: |p0| unsafe {
            RegExpTestWithContextInterruptAndIterateStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestWithContextInterruptAndIterateStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(test = InterruptTest::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>)));
        let i_iso = InterruptTest::i_isolate(test);
        let _handle_scope = rt::scoped(handles::HandleScope::new(i_iso));
        // Internalize a one-byte copy of the two-byte string we are going to
        // internalize during the interrupt. This ensures that the two-byte string
        // transitions to a ThinString pointing to a one-byte string.
        let internalized_string = MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw const (*ONE_BYTE_SUBJECT_STRING.p())[1], NewStringType::Internalized, SUBJECT_STRING_LENGTH - 1));
        check!(
            v8_primitive::String::is_one_byte(Local::<v8_primitive::String>::arrow(&raw const internalized_string)),
            c"internalized_string->IsOneByte()"
        );
        InterruptTest::set_two_byte_subject_string(test);
        let string = InterruptTest::get_subject_string(test);
        check!(
            !v8_primitive::String::is_one_byte(Local::<v8_primitive::String>::arrow(&raw const string)),
            c"!string->IsOneByte()"
        );
        // Set the subject string as a substring of the original subject (containing
        // only one-byte characters).
        let value =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"subject_string = subject_string.substring(1)".as_ptr(),
            );
        InterruptTest::set_subject_string(test, value.as_string());
        check!(
            v8_primitive::String::contains_only_one_byte(Local::<v8_primitive::String>::arrow(
                &InterruptTest::get_subject_string(test)
            )),
            c"test.GetSubjectString()->ContainsOnlyOneByte()"
        );
        InterruptTest::run_test(test, Some(InterruptTest::two_byte_subject_to_one_byte));
        // After the test, we expect that a one-byte variant has been installed
        // during the interrupt.
        let regexp =
            Utils::open_direct_handle_regexp(Local::<v8_regexp::RegExp>::deref(&InterruptTest::get_regexp(test)));
        let data = checked_cast_tagged::<RegExpData, Tagged<IrRegExpData>, IrRegExpData, CastTraitsIrRegExpData, ()>(
            JSRegExp::data(regexp.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(i_iso)),
        );
        check!(has_compiled_latin1_variant(data), c"HasCompiledLatin1Variant(data)");
    }
}

pub static REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_TRANSITION_SUBJECT_FROM_TWO_BYTE_TO_ONE_BYTE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_regexp_test_with_context_interrupt_and_transition_subject_from_two_byte_to_one_byte_test_test_info()
{
    *REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_TRANSITION_SUBJECT_FROM_TWO_BYTE_TO_ONE_BYTE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InterruptAndTransitionSubjectFromTwoByteToOneByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3311,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3311,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3311,
            ),
            UniquePtrRegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest,
                        >::new_regexp_test_with_context_interrupt_and_transition_subject_from_two_byte_to_one_byte_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REGEXP_TEST_WITH_CONTEXT_INTERRUPT_AND_TRANSITION_SUBJECT_FROM_TWO_BYTE_TO_ONE_BYTE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTestVtable {
        destroy: RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest::destroy,
        delete: |p0| unsafe {
            RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegExpTestWithContextInterruptAndTransitionSubjectFromTwoByteToOneByteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
