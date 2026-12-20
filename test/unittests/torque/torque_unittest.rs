// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/torque-unittest.cc

use crate::lib::algorithm::count;
use crate::lib::fstream::ofstream;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::ios_base;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrTorqueBitFieldLogicalAndTest, UniquePtrTorqueBuiltinReturnsNeverTest,
    UniquePtrTorqueCatchFirstHandlerTest, UniquePtrTorqueClassDefinitionTest, UniquePtrTorqueConditionalFieldsTest,
    UniquePtrTorqueConstClassFieldsTest, UniquePtrTorqueConstexprLetBindingDoesNotCrashTest,
    UniquePtrTorqueDoubleUnderScorePrefixIllegalForIdentifiersTest, UniquePtrTorqueEnumInTypeswitchTest,
    UniquePtrTorqueEnumTypeAnnotationsTest, UniquePtrTorqueEnumsTest,
    UniquePtrTorqueFailedImplicitCastFromConstexprDoesNotCrashTest, UniquePtrTorqueFieldAccessOnNonClassTypeTest,
    UniquePtrTorqueGenericAbstractTypeTest, UniquePtrTorqueImplicitTemplateParameterInferenceTest,
    UniquePtrTorqueImportNonExistentFileTest, UniquePtrTorqueLayoutLoaderAcceptsBitFieldGapTest,
    UniquePtrTorqueLayoutLoaderAcceptsBitFieldNamedTypeTest, UniquePtrTorqueLayoutLoaderAppliesFieldNameAnnotationTest,
    UniquePtrTorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest,
    UniquePtrTorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest,
    UniquePtrTorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest,
    UniquePtrTorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest,
    UniquePtrTorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest,
    UniquePtrTorqueLayoutLoaderDerivesWrappedPointerTypesTest,
    UniquePtrTorqueLayoutLoaderImporterAppliesNamedExtentTest,
    UniquePtrTorqueLayoutLoaderImporterAppliesTypeOverrideTest,
    UniquePtrTorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest,
    UniquePtrTorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest,
    UniquePtrTorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest,
    UniquePtrTorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest,
    UniquePtrTorqueLayoutLoaderImporterFallsBackToClassPositionTest,
    UniquePtrTorqueLayoutLoaderImporterImportsBodyLessClassTest,
    UniquePtrTorqueLayoutLoaderImporterImportsTailedBodyLessClassTest,
    UniquePtrTorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest,
    UniquePtrTorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest,
    UniquePtrTorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest,
    UniquePtrTorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest,
    UniquePtrTorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest,
    UniquePtrTorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest,
    UniquePtrTorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest,
    UniquePtrTorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest,
    UniquePtrTorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest,
    UniquePtrTorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest,
    UniquePtrTorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest,
    UniquePtrTorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest,
    UniquePtrTorqueLayoutLoaderImportsATailWithAnExpressionLengthTest,
    UniquePtrTorqueLayoutLoaderImportsFixedHeaderWithNoTailTest,
    UniquePtrTorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest,
    UniquePtrTorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest,
    UniquePtrTorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest,
    UniquePtrTorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest,
    UniquePtrTorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest,
    UniquePtrTorqueLayoutLoaderRejectsAMalformedTailLengthTest,
    UniquePtrTorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest,
    UniquePtrTorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest,
    UniquePtrTorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest,
    UniquePtrTorqueLayoutLoaderRejectsAnnotationWithWrongArityTest,
    UniquePtrTorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest,
    UniquePtrTorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest,
    UniquePtrTorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest,
    UniquePtrTorqueLayoutLoaderRejectsUnknownAnnotationTest, UniquePtrTorqueLayoutLoaderRejectsUnknownStorageKindTest,
    UniquePtrTorqueLayoutLoaderSchemaVersionMismatchAbortsTest,
    UniquePtrTorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest,
    UniquePtrTorqueLayoutLoaderVerifierAcceptsMatchingRecordTest,
    UniquePtrTorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest,
    UniquePtrTorqueLayoutLoaderVerifierAcceptsTailedRecordTest,
    UniquePtrTorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest,
    UniquePtrTorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest,
    UniquePtrTorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest,
    UniquePtrTorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest,
    UniquePtrTorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest,
    UniquePtrTorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest,
    UniquePtrTorqueLayoutLoaderVerifierRejectsOffsetMismatchTest,
    UniquePtrTorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest,
    UniquePtrTorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest,
    UniquePtrTorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest,
    UniquePtrTorqueLetShouldBeConstIsSkippedForStructsTest, UniquePtrTorqueLetShouldBeConstLintErrorTest,
    UniquePtrTorqueNoUnusedWarningForImplicitArgumentsTest,
    UniquePtrTorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest,
    UniquePtrTorqueOverlappingBitFieldInitializersTest, UniquePtrTorquePreludeTest, UniquePtrTorqueReferencesTest,
    UniquePtrTorqueSpecializationRequestersTest, UniquePtrTorqueStackDeleteRangeTest,
    UniquePtrTorqueStructNamingConventionLintErrorTest, UniquePtrTorqueTypeDeclarationOrderTest,
    UniquePtrTorqueTypeNamingConventionLintErrorTest, UniquePtrTorqueUnderscorePrefixSilencesUnusedWarningTest,
    UniquePtrTorqueUnusedArgumentLintErrorTest, UniquePtrTorqueUnusedImplicitTest,
    UniquePtrTorqueUnusedLabelLintErrorTest, UniquePtrTorqueUnusedLetBindingLintErrorTest,
    UniquePtrTorqueUsingUnderScorePrefixLabelSilencesWarningTest,
    UniquePtrTorqueUsingUnderscorePrefixedArgumentSilencesWarningTest,
    UniquePtrTorqueUsingUnderscorePrefixedIdentifierErrorTest, allocator, make_unique,
};
use crate::lib::optional::{OptionalDestructBaseTrue, OptionalSourceFileMap, __optional_storage_base, optional};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{add, add_copy, add_copy_copy_str, add_str, add_str_copy, add_str_string, string};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringHasSubstrMatcher, vector};
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::base::logging::check_ne;
use crate::src::common::globals::{
    CPP_HEAP_POINTER_SLOT_SIZE, EXTERNAL_POINTER_SLOT_SIZE, SYSTEM_POINTER_SIZE, TAGGED_SIZE, TRUSTED_POINTER_SIZE,
};
use crate::src::copies::lib::string::add_string_copy_string;
use crate::src::torque::source_positions::{LineAndColumn, SourceFileMap, SourcePosition};
use crate::src::torque::torque_compiler::{TorqueCompilerOptions, TorqueCompilerResult, compile_torque};
use crate::src::torque::utils::{BottomOffset, Stack, StackRange, TorqueMessage};
use crate::test_::unittests::copies::lib::string::NPOS_STATIC;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    EndsWithMatcher, HasSubstrMatcher, has_substr_string,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_usize_usize, cmp_helper_lt_usize_usize, cmp_helper_ne_usize,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, ends_with, has_substr, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info, temp_dir,
};
use crate::third_party::libc__::src::src::string::to_string;
use rt::offset_of;

/// This is a simplified version of the basic Torque type definitions.
/// Some class types are replaced by abstact types to keep it self-contained and
/// small.
pub static TEST_TORQUE_PRELUDE: rt::Const<*const i8> = rt::Const::new(c"\ntype void;\ntype never;\n\ntype IntegerLiteral constexpr 'IntegerLiteral';\n\nnamespace torque_internal {\n  struct Reference<T: type> {\n    const object: HeapObject;\n    const offset: intptr;\n  }\n  type ConstReference<T : type> extends Reference<T>;\n  type MutableReference<T : type> extends ConstReference<T>;\n\n  type UninitializedHeapObject extends HeapObject;\n  macro DownCastForTorqueClass<T : type extends HeapObject>(o: HeapObject):\n      T labels _CastError {\n    return %RawDownCast<T>(o);\n  }\n  macro IsWithContext<T : type extends HeapObject>(o: HeapObject): bool {\n    return false;\n  }\n}\n\nnamespace torque_internal {\n  intrinsic %SizeOf<T: type>(): constexpr int31;\n  macro TimesSizeOf<T: type>(i: intptr): intptr {\n    return i * %SizeOf<T>();\n  }\n  struct Slice<T: type, Reference: type> {\n    macro AtIndex(index: intptr): Reference {\n      return unsafe::NewReference<T>(\n          this.object, this.offset + TimesSizeOf<T>(index));\n    }\n    const object: HeapObject;\n    const offset: intptr;\n    const length: intptr;\n  }\n  namespace unsafe {\n    macro NewReference<T: type>(object: HeapObject, offset: intptr): &T {\n      return %RawDownCast<&T>(Reference<T>{object: object, offset: offset});\n    }\n    macro NewMutableSlice<T: type>(\n        object: HeapObject, offset: intptr, length: intptr): MutableSlice<T> {\n      return %RawDownCast<MutableSlice<T>>(\n          Slice<T, &T>{object: object, offset: offset, length: length});\n    }\n    macro NewConstSlice<T: type>(\n        object: HeapObject, offset: intptr, length: intptr): ConstSlice<T> {\n      return %RawDownCast<ConstSlice<T>>(\n          Slice<T, const &T>{object: object, offset: offset, length: length});\n    }\n  }\n  intrinsic %IndexedFieldLength<T: type>(o: T, f: constexpr string): intptr;\n  intrinsic %FieldSlice<T: type, TSlice: type>(o: T, f: constexpr string):\n      TSlice;\n}\ntype MutableSlice<T : type> extends torque_internal::Slice<T, &T>;\ntype ConstSlice<T : type> extends torque_internal::Slice<T, const &T>;\n\ntype Tagged generates 'TNode<MaybeObject>' constexpr 'MaybeObject';\ntype StrongTagged extends Tagged\n    generates 'TNode<Object>' constexpr 'Object';\ntype Smi extends StrongTagged generates 'TNode<Smi>' constexpr 'Smi';\ntype WeakHeapObject extends Tagged;\ntype Weak<T : type extends HeapObject> extends WeakHeapObject;\ntype TaggedIndex extends StrongTagged;\ntype TaggedZeroPattern extends TaggedIndex;\n\n@abstract\n@doNotGenerateCppClass\nextern class HeapObject extends StrongTagged {\n  map: Map;\n}\ntype Map extends HeapObject generates 'TNode<Map>';\ntype Object = Smi | HeapObject;\ntype Number = Smi|HeapNumber;\ntype JSReceiver extends HeapObject generates 'TNode<JSReceiver>';\ntype JSObject extends JSReceiver generates 'TNode<JSObject>';\ntype int32 generates 'TNode<Int32T>' constexpr 'int32_t';\ntype uint32 generates 'TNode<Uint32T>' constexpr 'uint32_t';\ntype int31 extends int32\n    generates 'TNode<Int32T>' constexpr 'int31_t';\ntype uint31 extends uint32\n    generates 'TNode<Uint32T>' constexpr 'uint31_t';\ntype int16 extends int31\n    generates 'TNode<Int16T>' constexpr 'int16_t';\ntype uint16 extends uint31\n    generates 'TNode<Uint16T>' constexpr 'uint16_t';\ntype int8 extends int16 generates 'TNode<Int8T>' constexpr 'int8_t';\ntype uint8 extends uint16\n    generates 'TNode<Uint8T>' constexpr 'uint8_t';\ntype int64 generates 'TNode<Int64T>' constexpr 'int64_t';\ntype uint64 generates 'TNode<UInt64T>' constexpr 'uint64_t';\ntype intptr generates 'TNode<IntPtrT>' constexpr 'intptr_t';\ntype uintptr generates 'TNode<UintPtrT>' constexpr 'uintptr_t';\ntype float32 generates 'TNode<Float32T>' constexpr 'float';\ntype float64 generates 'TNode<Float64T>' constexpr 'double';\ntype bool generates 'TNode<BoolT>' constexpr 'bool';\ntype bint generates 'TNode<BInt>' constexpr 'BInt';\ntype string constexpr 'const char*';\ntype RawPtr generates 'TNode<RawPtrT>' constexpr 'void*';\ntype ExternalPointer\n    generates 'TNode<ExternalPointerT>' constexpr 'ExternalPointer_t';\ntype CppHeapPointer\n    generates 'TNode<CppHeapPointerT>' constexpr 'CppHeapPointer_t';\ntype TrustedPointer\n    generates 'TNode<TrustedPointerT>' constexpr 'TrustedPointer_t';\ntype ProtectedPointer extends Tagged;\ntype InstructionStream extends HeapObject generates 'TNode<InstructionStream>';\ntype BuiltinPtr extends Smi generates 'TNode<BuiltinPtr>';\ntype Context extends HeapObject generates 'TNode<Context>';\ntype NativeContext extends Context;\ntype SmiTagged<T : type extends uint31> extends Smi;\ntype String extends HeapObject;\ntype HeapNumber extends HeapObject;\ntype FixedArrayBase extends HeapObject;\ntype Lazy<T: type>;\n\nstruct float64_or_undefined_or_hole {\n  is_undefined: bool;\n  is_hole: bool;\n  value: float64;\n}\n\nextern operator '+' macro IntPtrAdd(intptr, intptr): intptr;\nextern operator '*' macro IntPtrMul(intptr, intptr): intptr;\nextern operator '!' macro Word32BinaryNot(bool): bool;\nextern operator '==' macro Word32Equal(int32, int32): bool;\n\nintrinsic %FromConstexpr<To: type, From: type>(b: From): To;\nmacro Convert<To: type, From: type>(i: From): To;\nextern macro SmiUntag(Smi): intptr;\nConvert<intptr, Smi>(s: Smi): intptr {\n  return SmiUntag(s);\n}\nConvert<intptr, intptr>(i: intptr): intptr {\n  return i;\n}\nConvert<intptr, constexpr int31>(i: constexpr int31): intptr {\n  return %FromConstexpr<intptr>(i);\n}\nintrinsic %RawDownCast<To: type, From: type>(x: From): To;\nintrinsic %RawConstexprCast<To: type, From: type>(f: From): To;\nextern macro SmiConstant(constexpr Smi): Smi;\nextern macro TaggedToSmi(Object): Smi\n    labels CastError;\nextern macro TaggedToHeapObject(Object): HeapObject\n    labels CastError;\nextern macro Float64SilenceNaN(float64): float64;\n\nextern macro IntPtrConstant(constexpr int31): intptr;\nextern macro ConstexprIntegerLiteralToInt32(constexpr IntegerLiteral): constexpr int32;\nextern macro SmiFromInt32(int32): Smi;\n\nmacro FromConstexpr<To: type, From: type>(o: From): To;\nFromConstexpr<Smi, constexpr Smi>(s: constexpr Smi): Smi {\n  return SmiConstant(s);\n}\nFromConstexpr<Smi, constexpr int31>(s: constexpr int31): Smi {\n  return %FromConstexpr<Smi>(s);\n}\nFromConstexpr<intptr, constexpr int31>(i: constexpr int31): intptr {\n  return IntPtrConstant(i);\n}\nFromConstexpr<intptr, constexpr intptr>(i: constexpr intptr): intptr {\n  return %FromConstexpr<intptr>(i);\n}\nFromConstexpr<intptr, constexpr IntegerLiteral>(\n    i: constexpr IntegerLiteral): intptr {\n  return %FromConstexpr<intptr>(i);\n}\nextern macro BoolConstant(constexpr bool): bool;\nFromConstexpr<bool, constexpr bool>(b: constexpr bool): bool {\n  return BoolConstant(b);\n}\nFromConstexpr<int32, constexpr int31>(i: constexpr int31): int32 {\n  return %FromConstexpr<int32>(i);\n}\nFromConstexpr<int32, constexpr int32>(i: constexpr int32): int32 {\n  return %FromConstexpr<int32>(i);\n}\nFromConstexpr<int32, constexpr IntegerLiteral>(i: constexpr IntegerLiteral): int32 {\n  return FromConstexpr<int32>(ConstexprIntegerLiteralToInt32(i));\n}\nFromConstexpr<Smi, constexpr IntegerLiteral>(i: constexpr IntegerLiteral): Smi {\n  return SmiFromInt32(FromConstexpr<int32>(i));\n}\n\nmacro Cast<A : type extends Object>(implicit context: Context)(o: Object): A\n    labels CastError {\n  return Cast<A>(TaggedToHeapObject(o) otherwise CastError)\n      otherwise CastError;\n}\nmacro Cast<A : type extends HeapObject>(o: HeapObject): A\n    labels CastError;\nCast<Smi>(o: Object): Smi\n    labels CastError {\n  return TaggedToSmi(o) otherwise CastError;\n}\n".as_ptr());

pub unsafe fn test_compile_torque(ret: *mut TorqueCompilerResult, source: *mut string) {
    rt::object!(options = TorqueCompilerOptions::construct());
    string::assign_str_2(&raw mut (*options).output_directory, rt::EMPTY.as_ptr());
    (*options).collect_language_server_data = false;
    (*options).force_assert_statements = false;
    string::assign_str_2(&raw mut (*options).v8_root, c".".as_ptr());
    {
        rt::temp!(t, string);
        add_str_copy(t.p(), *TEST_TORQUE_PRELUDE.p(), source);
        string::assign_move(source, t.live());
    }
    {
        rt::temp!(t, TorqueCompilerOptions);
        TorqueCompilerOptions::construct_copy(t.p(), options);
        compile_torque(ret, source, t.live());
    }
}

pub unsafe fn expect_successful_compilation(source: *mut string) {
    rt::object!(TorqueCompilerResult, result = test_compile_torque(&mut rt::scoped(string::new_move(source)).0));
    rt::scoped!(vector<string, allocator<string>>, messages = vector::<string, allocator<string>>::new());
    for message in rt::each(
        vector::<TorqueMessage, allocator<TorqueMessage>>::begin_mut(&raw mut (*result).messages).__i,
        vector::<TorqueMessage, allocator<TorqueMessage>>::end_mut(&raw mut (*result).messages).__i,
    ) {
        vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
            &raw mut messages,
            &raw const (*message).message,
        );
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_string(
            &raw mut gtest_ar,
            c"messages".as_ptr(),
            c"std::vector<std::string>{}".as_ptr(),
            &raw const messages,
            &rt::scoped(vector::<string, allocator<string>>::new()).0,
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
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    243,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub unsafe fn expect_failing_compilation(source: *mut string, message_patterns: *mut VectorStringHasSubstrMatcher) {
    rt::object!(TorqueCompilerResult, result = test_compile_torque(&mut rt::scoped(string::new_move(source)).0));
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(vector::<TorqueMessage, allocator<TorqueMessage>>::empty(
                    &raw const (*result).messages
                )),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::FatalFailure,
                    string_view::of(c"../../test/unittests/torque/torque-unittest.cc"),
                    254,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"result.messages.empty()".as_ptr(),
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
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ge_usize_usize(
            &raw mut gtest_ar,
            c"result.messages.size()".as_ptr(),
            c"message_patterns.size()".as_ptr(),
            &vector::<TorqueMessage, allocator<TorqueMessage>>::size(&raw const (*result).messages),
            &VectorStringHasSubstrMatcher::size(message_patterns),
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
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    255,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let mut limit = VectorStringHasSubstrMatcher::size(message_patterns);
    if vector::<TorqueMessage, allocator<TorqueMessage>>::size(&raw const (*result).messages) < limit {
        limit = vector::<TorqueMessage, allocator<TorqueMessage>>::size(&raw const (*result).messages);
    }
    for i in 0..limit {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    *t.p() = PolymorphicMatcher::<HasSubstrMatcher>::new_copy(
                        &raw const (*VectorStringHasSubstrMatcher::index_mut(message_patterns, i)).first,
                    );
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.messages[i].message".as_ptr(),
                    &raw const (*vector::<TorqueMessage, allocator<TorqueMessage>>::index_mut(
                        &raw mut (*result).messages,
                        i,
                    ))
                    .message,
                );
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
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        if (*VectorStringHasSubstrMatcher::index_mut(message_patterns, i)).second.ne(&LineAndColumn::invalid()) {
            let mut actual =
                (*vector::<TorqueMessage, allocator<TorqueMessage>>::index_mut(&raw mut (*result).messages, i))
                    .position;
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(__optional_storage_base::<
                            SourcePosition,
                            OptionalDestructBaseTrue<SourcePosition>,
                        >::has_value_2(
                            &raw const actual.base.base.base.base.base
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/torque/torque-unittest.cc"),
                            264,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"actual.has_value()".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<LineAndColumn, LineAndColumn>(
                    &raw mut gtest_ar,
                    c"actual->start".as_ptr(),
                    c"message_patterns[i].second".as_ptr(),
                    &raw const (*optional::<SourcePosition>::arrow_mut(&raw mut actual)).start,
                    &raw const (*VectorStringHasSubstrMatcher::index_mut(message_patterns, i)).second,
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
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            265,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub unsafe fn expect_failing_compilation_string(
    source: *mut string,
    message_pattern: *mut PolymorphicMatcher<HasSubstrMatcher>,
) {
    expect_failing_compilation(
        &mut rt::scoped(string::new_copy(source)).0,
        &mut rt::scoped(VectorStringHasSubstrMatcher::from_initializer_list_initializer_list_2(initializer_list::<
            pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
        >::of(
            &rt::scoped([pair::<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>::with_u1_ref_2(
                message_pattern,
                &mut LineAndColumn::invalid(),
            )])
            .0,
        )))
        .0,
    );
}

// TODO(almuthanna): the definition of this function is skipped on Fuchsia
// because it causes an 'unused function' exception upon buidling gn
// Ticket: https://crbug.com/1028617

pub unsafe fn count_prelude_lines() -> i32 {
    if *COUNT_PRELUDE_LINES_RESULT.p() == -1 {
        rt::scoped!(string, prelude = string::with_s(*TEST_TORQUE_PRELUDE.p(), rt::zeroed!(allocator<i8>)));
        *COUNT_PRELUDE_LINES_RESULT.p() = count::<__wrap_iter<*mut i8>, *const i8>(
            string::begin_mut(&raw mut prelude),
            string::end_mut(&raw mut prelude),
            &(b'\n' as i8),
        ) as i32;
    }
    *COUNT_PRELUDE_LINES_RESULT.p()
}

pub static COUNT_PRELUDE_LINES_RESULT: rt::Global<i32> = rt::Global::new(-1);

// TODO(almuthanna): the definition of this function is skipped on Fuchsia
// because it causes an 'unused function' exception upon buidling gn
// Ticket: https://crbug.com/1028617

pub unsafe fn substr_tester(
    ret: *mut pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
    message: *const string,
    line: i32,
    col: i32,
) {
    // Change line and column from 1-based to 0-based.
    *ret = {
        rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
        has_substr_string(t.p(), message);
        pair::<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>::with_u1_5::<
            *mut PolymorphicMatcher<HasSubstrMatcher>,
        >(
            t.live(),
            &mut LineAndColumn::with_unknown_offset(
                line.wrapping_add(count_prelude_lines()).wrapping_sub(1),
                col.wrapping_sub(1),
            ),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorquePreludeTest {
    pub base: Test,
}

impl TorquePreludeTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(
            &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Prelude".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                312,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                312,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                312,
            ),
            UniquePtrTorquePreludeTest::release(
                &mut rt::scoped(make_unique::<TestFactoryImpl<TorquePreludeTest>, UniquePtrTorquePreludeTest>(
                    TestFactoryImpl::<TorquePreludeTest>::new_torque_prelude_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorquePreludeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_PRELUDE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorquePreludeTestVtable {
    pub destroy: unsafe fn(*mut TorquePreludeTest),
    pub delete: unsafe fn(*mut TorquePreludeTest),
    pub set_up: unsafe fn(*mut TorquePreludeTest),
    pub tear_down: unsafe fn(*mut TorquePreludeTest),
    pub test_body: unsafe fn(*mut TorquePreludeTest),
    pub setup: unsafe fn(*mut TorquePreludeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_PRELUDE_TEST_VTABLE: rt::Const<(rt::VTable<TorquePreludeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorquePreludeTestVtable {
            destroy: TorquePreludeTest::destroy,
            delete: |p0| unsafe {
                TorquePreludeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TorquePreludeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStackDeleteRangeTest {
    pub base: Test,
}

impl TorqueStackDeleteRangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(Stack<i32>, stack = Stack::<i32>::from_i32(initializer_list::<i32>::of(&[1, 2, 3, 4, 5, 6, 7])));
        Stack::<i32>::delete_range_i32(
            &raw mut stack,
            StackRange::new(BottomOffset { offset: 2 }, BottomOffset { offset: 4 }),
        );
        rt::scoped!(Stack<i32>, result = Stack::<i32>::from_i32(initializer_list::<i32>::of(&[1, 2, 5, 6, 7])));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Stack::<i32>::eq(&raw const stack, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/torque/torque-unittest.cc"),
                        318,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"stack == result".as_ptr(),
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
}

pub static TORQUE_STACK_DELETE_RANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_stack_delete_range_test_test_info() {
    *TORQUE_STACK_DELETE_RANGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"StackDeleteRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                314,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                314,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                314,
            ),
            UniquePtrTorqueStackDeleteRangeTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueStackDeleteRangeTest>,
                    UniquePtrTorqueStackDeleteRangeTest,
                >(
                    TestFactoryImpl::<TorqueStackDeleteRangeTest>::new_torque_stack_delete_range_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueStackDeleteRangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_STACK_DELETE_RANGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStackDeleteRangeTestVtable {
    pub destroy: unsafe fn(*mut TorqueStackDeleteRangeTest),
    pub delete: unsafe fn(*mut TorqueStackDeleteRangeTest),
    pub set_up: unsafe fn(*mut TorqueStackDeleteRangeTest),
    pub tear_down: unsafe fn(*mut TorqueStackDeleteRangeTest),
    pub test_body: unsafe fn(*mut TorqueStackDeleteRangeTest),
    pub setup: unsafe fn(*mut TorqueStackDeleteRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_STACK_DELETE_RANGE_TEST_VTABLE: rt::Const<(rt::VTable<TorqueStackDeleteRangeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorqueStackDeleteRangeTestVtable {
            destroy: TorqueStackDeleteRangeTest::destroy,
            delete: |p0| unsafe {
                TorqueStackDeleteRangeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TorqueStackDeleteRangeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueTypeNamingConventionLintErrorTest {
    pub base: Test,
}

impl TorqueTypeNamingConventionLintErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    type foo generates 'TNode<Foo>';\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<6>(t_2.p(), rt::literal(b"\"foo\"\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_TYPE_NAMING_CONVENTION_LINT_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_type_naming_convention_lint_error_test_test_info() {
    *TORQUE_TYPE_NAMING_CONVENTION_LINT_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TypeNamingConventionLintError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 322)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 322), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 322), UniquePtrTorqueTypeNamingConventionLintErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueTypeNamingConventionLintErrorTest>, UniquePtrTorqueTypeNamingConventionLintErrorTest>(TestFactoryImpl::<TorqueTypeNamingConventionLintErrorTest>::new_torque_type_naming_convention_lint_error_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueTypeNamingConventionLintErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_TYPE_NAMING_CONVENTION_LINT_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueTypeNamingConventionLintErrorTestVtable {
    pub destroy: unsafe fn(*mut TorqueTypeNamingConventionLintErrorTest),
    pub delete: unsafe fn(*mut TorqueTypeNamingConventionLintErrorTest),
    pub set_up: unsafe fn(*mut TorqueTypeNamingConventionLintErrorTest),
    pub tear_down: unsafe fn(*mut TorqueTypeNamingConventionLintErrorTest),
    pub test_body: unsafe fn(*mut TorqueTypeNamingConventionLintErrorTest),
    pub setup: unsafe fn(*mut TorqueTypeNamingConventionLintErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_TYPE_NAMING_CONVENTION_LINT_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueTypeNamingConventionLintErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueTypeNamingConventionLintErrorTestVtable {
        destroy: TorqueTypeNamingConventionLintErrorTest::destroy,
        delete: |p0| unsafe {
            TorqueTypeNamingConventionLintErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueTypeNamingConventionLintErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructNamingConventionLintErrorTest {
    pub base: Test,
}

impl TorqueStructNamingConventionLintErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    struct foo {}\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<6>(t_2.p(), rt::literal(b"\"foo\"\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_STRUCT_NAMING_CONVENTION_LINT_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_struct_naming_convention_lint_error_test_test_info() {
    *TORQUE_STRUCT_NAMING_CONVENTION_LINT_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"StructNamingConventionLintError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 329)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 329), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 329), UniquePtrTorqueStructNamingConventionLintErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueStructNamingConventionLintErrorTest>, UniquePtrTorqueStructNamingConventionLintErrorTest>(TestFactoryImpl::<TorqueStructNamingConventionLintErrorTest>::new_torque_struct_naming_convention_lint_error_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueStructNamingConventionLintErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_STRUCT_NAMING_CONVENTION_LINT_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueStructNamingConventionLintErrorTestVtable {
    pub destroy: unsafe fn(*mut TorqueStructNamingConventionLintErrorTest),
    pub delete: unsafe fn(*mut TorqueStructNamingConventionLintErrorTest),
    pub set_up: unsafe fn(*mut TorqueStructNamingConventionLintErrorTest),
    pub tear_down: unsafe fn(*mut TorqueStructNamingConventionLintErrorTest),
    pub test_body: unsafe fn(*mut TorqueStructNamingConventionLintErrorTest),
    pub setup: unsafe fn(*mut TorqueStructNamingConventionLintErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_STRUCT_NAMING_CONVENTION_LINT_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueStructNamingConventionLintErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueStructNamingConventionLintErrorTestVtable {
        destroy: TorqueStructNamingConventionLintErrorTest::destroy,
        delete: |p0| unsafe {
            TorqueStructNamingConventionLintErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueStructNamingConventionLintErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueClassDefinitionTest {
    pub base: Test,
}

impl TorqueClassDefinitionTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n    extern class TestClassWithAllTypes extends HeapObject {\n      a: int8;\n      b: uint8;\n      b2: uint8;\n      b3: uint8;\n      c: int16;\n      d: uint16;\n      e: int32;\n      f: uint32;\n      g: RawPtr;\n      h: intptr;\n      i: uintptr;\n    }\n\n    @export\n    macro TestClassWithAllTypesLoadsAndStores(\n        t: TestClassWithAllTypes, r: RawPtr, v1: int8, v2: uint8, v3: int16,\n        v4: uint16, v5: int32, v6: uint32, v7: intptr, v8: uintptr): void {\n      t.a = v1;\n      t.b = v2;\n      t.c = v3;\n      t.d = v4;\n      t.e = v5;\n      t.f = v6;\n      t.g = r;\n      t.h = v7;\n      t.i = v8;\n      t.a = t.a;\n      t.b = t.b;\n      t.c = t.c;\n      t.d = t.d;\n      t.e = t.e;\n      t.f = t.f;\n      t.g = t.g;\n      t.h = t.h;\n      t.i = t.i;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>))).0);
    }
}

pub static TORQUE_CLASS_DEFINITION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_class_definition_test_test_info() {
    *TORQUE_CLASS_DEFINITION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ClassDefinition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                336,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                336,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                336,
            ),
            UniquePtrTorqueClassDefinitionTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueClassDefinitionTest>,
                    UniquePtrTorqueClassDefinitionTest,
                >(
                    TestFactoryImpl::<TorqueClassDefinitionTest>::new_torque_class_definition_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueClassDefinitionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_CLASS_DEFINITION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueClassDefinitionTestVtable {
    pub destroy: unsafe fn(*mut TorqueClassDefinitionTest),
    pub delete: unsafe fn(*mut TorqueClassDefinitionTest),
    pub set_up: unsafe fn(*mut TorqueClassDefinitionTest),
    pub tear_down: unsafe fn(*mut TorqueClassDefinitionTest),
    pub test_body: unsafe fn(*mut TorqueClassDefinitionTest),
    pub setup: unsafe fn(*mut TorqueClassDefinitionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_CLASS_DEFINITION_TEST_VTABLE: rt::Const<(rt::VTable<TorqueClassDefinitionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorqueClassDefinitionTestVtable {
            destroy: TorqueClassDefinitionTest::destroy,
            delete: |p0| unsafe {
                TorqueClassDefinitionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TorqueClassDefinitionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueTypeDeclarationOrderTest {
    pub base: Test,
}

impl TorqueTypeDeclarationOrderTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n    type Baztype = Foo | FooType;\n\n    @abstract\n    extern class Foo extends HeapObject {\n      fooField: FooType;\n    }\n\n    extern class Bar extends Foo {\n      barField: Bartype;\n      bazfield: Baztype;\n    }\n\n    type Bartype = FooType;\n\n    type FooType = Smi | Bar;\n  ".as_ptr(), rt::zeroed!(allocator<i8>))).0);
    }
}

pub static TORQUE_TYPE_DECLARATION_ORDER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_type_declaration_order_test_test_info() {
    *TORQUE_TYPE_DECLARATION_ORDER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TypeDeclarationOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                378,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                378,
            ),
            UniquePtrTorqueTypeDeclarationOrderTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueTypeDeclarationOrderTest>,
                    UniquePtrTorqueTypeDeclarationOrderTest,
                >(
                    TestFactoryImpl::<TorqueTypeDeclarationOrderTest>::new_torque_type_declaration_order_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueTypeDeclarationOrderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_TYPE_DECLARATION_ORDER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueTypeDeclarationOrderTestVtable {
    pub destroy: unsafe fn(*mut TorqueTypeDeclarationOrderTest),
    pub delete: unsafe fn(*mut TorqueTypeDeclarationOrderTest),
    pub set_up: unsafe fn(*mut TorqueTypeDeclarationOrderTest),
    pub tear_down: unsafe fn(*mut TorqueTypeDeclarationOrderTest),
    pub test_body: unsafe fn(*mut TorqueTypeDeclarationOrderTest),
    pub setup: unsafe fn(*mut TorqueTypeDeclarationOrderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_TYPE_DECLARATION_ORDER_TEST_VTABLE: rt::Const<(rt::VTable<TorqueTypeDeclarationOrderTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorqueTypeDeclarationOrderTestVtable {
            destroy: TorqueTypeDeclarationOrderTest::destroy,
            delete: |p0| unsafe {
                TorqueTypeDeclarationOrderTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TorqueTypeDeclarationOrderTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

// TODO(almuthanna): These tests were skipped because they cause a crash when
// they are ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueConditionalFieldsTest {
    pub base: Test,
}

impl TorqueConditionalFieldsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This class should throw alignment errors if @if decorators aren't
        // working.
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n  extern class PreprocessingTest extends HeapObject {\n    @if(FALSE_FOR_TESTING) a: int8;\n    @if(TRUE_FOR_TESTING) a: int16;\n    b: int16;\n    d: int32;\n    @ifnot(TRUE_FOR_TESTING) e: int8;\n    @ifnot(FALSE_FOR_TESTING) f: int16;\n    g: int16;\n    h: int32;\n  }\n  ".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n  extern class PreprocessingTest extends HeapObject {\n    @if(TRUE_FOR_TESTING) a: int8;\n    @if(FALSE_FOR_TESTING) a: int16;\n    b: int16;\n    d: int32;\n    @ifnot(FALSE_FOR_TESTING) e: int8;\n    @ifnot(TRUE_FOR_TESTING) f: int16;\n    g: int16;\n    h: int32;\n  }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<8>(t_2.p(), rt::literal(b"aligned\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_CONDITIONAL_FIELDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_conditional_fields_test_test_info() {
    *TORQUE_CONDITIONAL_FIELDS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ConditionalFields".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                402,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                402,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                402,
            ),
            UniquePtrTorqueConditionalFieldsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueConditionalFieldsTest>,
                    UniquePtrTorqueConditionalFieldsTest,
                >(
                    TestFactoryImpl::<TorqueConditionalFieldsTest>::new_torque_conditional_fields_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueConditionalFieldsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_CONDITIONAL_FIELDS_TEST_VTABLE);
        // TODO(almuthanna): These tests were skipped because they cause a crash when
        // they are ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueConditionalFieldsTestVtable {
    pub destroy: unsafe fn(*mut TorqueConditionalFieldsTest),
    pub delete: unsafe fn(*mut TorqueConditionalFieldsTest),
    pub set_up: unsafe fn(*mut TorqueConditionalFieldsTest),
    pub tear_down: unsafe fn(*mut TorqueConditionalFieldsTest),
    pub test_body: unsafe fn(*mut TorqueConditionalFieldsTest),
    pub setup: unsafe fn(*mut TorqueConditionalFieldsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_CONDITIONAL_FIELDS_TEST_VTABLE: rt::Const<(rt::VTable<TorqueConditionalFieldsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorqueConditionalFieldsTestVtable {
            destroy: TorqueConditionalFieldsTest::destroy,
            delete: |p0| unsafe {
                TorqueConditionalFieldsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TorqueConditionalFieldsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueConstexprLetBindingDoesNotCrashTest {
    pub base: Test,
}

impl TorqueConstexprLetBindingDoesNotCrashTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(
                c"@export macro FooBar(): void { let foo = 0; check(foo >= 0); }".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            expect_failing_compilation_string(t.live(), {
                has_substr::<48>(t_2.p(), rt::literal(b"Use 'const' instead of 'let' for variable 'foo'\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_CONSTEXPR_LET_BINDING_DOES_NOT_CRASH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_constexpr_let_binding_does_not_crash_test_test_info() {
    *TORQUE_CONSTEXPR_LET_BINDING_DOES_NOT_CRASH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ConstexprLetBindingDoesNotCrash".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 432)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 432), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 432), UniquePtrTorqueConstexprLetBindingDoesNotCrashTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueConstexprLetBindingDoesNotCrashTest>, UniquePtrTorqueConstexprLetBindingDoesNotCrashTest>(TestFactoryImpl::<TorqueConstexprLetBindingDoesNotCrashTest>::new_torque_constexpr_let_binding_does_not_crash_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueConstexprLetBindingDoesNotCrashTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_CONSTEXPR_LET_BINDING_DOES_NOT_CRASH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueConstexprLetBindingDoesNotCrashTestVtable {
    pub destroy: unsafe fn(*mut TorqueConstexprLetBindingDoesNotCrashTest),
    pub delete: unsafe fn(*mut TorqueConstexprLetBindingDoesNotCrashTest),
    pub set_up: unsafe fn(*mut TorqueConstexprLetBindingDoesNotCrashTest),
    pub tear_down: unsafe fn(*mut TorqueConstexprLetBindingDoesNotCrashTest),
    pub test_body: unsafe fn(*mut TorqueConstexprLetBindingDoesNotCrashTest),
    pub setup: unsafe fn(*mut TorqueConstexprLetBindingDoesNotCrashTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_CONSTEXPR_LET_BINDING_DOES_NOT_CRASH_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueConstexprLetBindingDoesNotCrashTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueConstexprLetBindingDoesNotCrashTestVtable {
        destroy: TorqueConstexprLetBindingDoesNotCrashTest::destroy,
        delete: |p0| unsafe {
            TorqueConstexprLetBindingDoesNotCrashTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueConstexprLetBindingDoesNotCrashTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueFailedImplicitCastFromConstexprDoesNotCrashTest {
    pub base: Test,
}

impl TorqueFailedImplicitCastFromConstexprDoesNotCrashTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    extern enum SomeEnum {\n      kValue,\n      ...\n    }\n    macro Foo(): void {\n      Bar(SomeEnum::kValue);\n    }\n    macro Bar<T: type>(value: T): void {}\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<65>(
                    t_2.p(),
                    rt::literal(b"Cannot find non-constexpr type corresponding to constexpr kValue\0"),
                );
                t_2.live()
            });
        }
    }
}

pub static TORQUE_FAILED_IMPLICIT_CAST_FROM_CONSTEXPR_DOES_NOT_CRASH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_failed_implicit_cast_from_constexpr_does_not_crash_test_test_info() {
    *TORQUE_FAILED_IMPLICIT_CAST_FROM_CONSTEXPR_DOES_NOT_CRASH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FailedImplicitCastFromConstexprDoesNotCrash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                438,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                438,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                438,
            ),
            UniquePtrTorqueFailedImplicitCastFromConstexprDoesNotCrashTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueFailedImplicitCastFromConstexprDoesNotCrashTest>,
                    UniquePtrTorqueFailedImplicitCastFromConstexprDoesNotCrashTest,
                >(TestFactoryImpl::<
                    TorqueFailedImplicitCastFromConstexprDoesNotCrashTest,
                >::new_torque_failed_implicit_cast_from_constexpr_does_not_crash_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueFailedImplicitCastFromConstexprDoesNotCrashTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_FAILED_IMPLICIT_CAST_FROM_CONSTEXPR_DOES_NOT_CRASH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueFailedImplicitCastFromConstexprDoesNotCrashTestVtable {
    pub destroy: unsafe fn(*mut TorqueFailedImplicitCastFromConstexprDoesNotCrashTest),
    pub delete: unsafe fn(*mut TorqueFailedImplicitCastFromConstexprDoesNotCrashTest),
    pub set_up: unsafe fn(*mut TorqueFailedImplicitCastFromConstexprDoesNotCrashTest),
    pub tear_down: unsafe fn(*mut TorqueFailedImplicitCastFromConstexprDoesNotCrashTest),
    pub test_body: unsafe fn(*mut TorqueFailedImplicitCastFromConstexprDoesNotCrashTest),
    pub setup:
        unsafe fn(*mut TorqueFailedImplicitCastFromConstexprDoesNotCrashTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_FAILED_IMPLICIT_CAST_FROM_CONSTEXPR_DOES_NOT_CRASH_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueFailedImplicitCastFromConstexprDoesNotCrashTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueFailedImplicitCastFromConstexprDoesNotCrashTestVtable {
        destroy: TorqueFailedImplicitCastFromConstexprDoesNotCrashTest::destroy,
        delete: |p0| unsafe {
            TorqueFailedImplicitCastFromConstexprDoesNotCrashTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueFailedImplicitCastFromConstexprDoesNotCrashTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest {
    pub base: Test,
}

impl TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(
                c"\n    @export macro Foo(): void {\n      let __x;\n    }\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            expect_failing_compilation_string(t.live(), {
                has_substr::<12>(t_2.p(), rt::literal(b"Lexer Error\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_DOUBLE_UNDER_SCORE_PREFIX_ILLEGAL_FOR_IDENTIFIERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_double_under_score_prefix_illegal_for_identifiers_test_test_info() {
    *TORQUE_DOUBLE_UNDER_SCORE_PREFIX_ILLEGAL_FOR_IDENTIFIERS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DoubleUnderScorePrefixIllegalForIdentifiers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                454,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                454,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                454,
            ),
            UniquePtrTorqueDoubleUnderScorePrefixIllegalForIdentifiersTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest>,
                    UniquePtrTorqueDoubleUnderScorePrefixIllegalForIdentifiersTest,
                >(TestFactoryImpl::<
                    TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest,
                >::new_torque_double_under_score_prefix_illegal_for_identifiers_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_DOUBLE_UNDER_SCORE_PREFIX_ILLEGAL_FOR_IDENTIFIERS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueDoubleUnderScorePrefixIllegalForIdentifiersTestVtable {
    pub destroy: unsafe fn(*mut TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest),
    pub delete: unsafe fn(*mut TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest),
    pub set_up: unsafe fn(*mut TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest),
    pub tear_down: unsafe fn(*mut TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest),
    pub test_body: unsafe fn(*mut TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest),
    pub setup:
        unsafe fn(*mut TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_DOUBLE_UNDER_SCORE_PREFIX_ILLEGAL_FOR_IDENTIFIERS_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueDoubleUnderScorePrefixIllegalForIdentifiersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueDoubleUnderScorePrefixIllegalForIdentifiersTestVtable {
        destroy: TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest::destroy,
        delete: |p0| unsafe {
            TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUnusedLetBindingLintErrorTest {
    pub base: Test,
}

impl TorqueUnusedLetBindingLintErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(
                c"\n    @export macro Foo(y: Smi): void {\n      let x: Smi = y;\n    }\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            expect_failing_compilation_string(t.live(), {
                has_substr::<28>(t_2.p(), rt::literal(b"Variable 'x' is never used.\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_UNUSED_LET_BINDING_LINT_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_unused_let_binding_lint_error_test_test_info() {
    *TORQUE_UNUSED_LET_BINDING_LINT_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"UnusedLetBindingLintError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 464)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 464), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 464), UniquePtrTorqueUnusedLetBindingLintErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueUnusedLetBindingLintErrorTest>, UniquePtrTorqueUnusedLetBindingLintErrorTest>(TestFactoryImpl::<TorqueUnusedLetBindingLintErrorTest>::new_torque_unused_let_binding_lint_error_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueUnusedLetBindingLintErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_UNUSED_LET_BINDING_LINT_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUnusedLetBindingLintErrorTestVtable {
    pub destroy: unsafe fn(*mut TorqueUnusedLetBindingLintErrorTest),
    pub delete: unsafe fn(*mut TorqueUnusedLetBindingLintErrorTest),
    pub set_up: unsafe fn(*mut TorqueUnusedLetBindingLintErrorTest),
    pub tear_down: unsafe fn(*mut TorqueUnusedLetBindingLintErrorTest),
    pub test_body: unsafe fn(*mut TorqueUnusedLetBindingLintErrorTest),
    pub setup: unsafe fn(*mut TorqueUnusedLetBindingLintErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_UNUSED_LET_BINDING_LINT_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueUnusedLetBindingLintErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueUnusedLetBindingLintErrorTestVtable {
        destroy: TorqueUnusedLetBindingLintErrorTest::destroy,
        delete: |p0| unsafe {
            TorqueUnusedLetBindingLintErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueUnusedLetBindingLintErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUnderscorePrefixSilencesUnusedWarningTest {
    pub base: Test,
}

impl TorqueUnderscorePrefixSilencesUnusedWarningTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(
            &mut rt::scoped(string::with_s(
                c"\n    @export macro Foo(y: Smi): void {\n      let _x: Smi = y;\n    }\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
    }
}

pub static TORQUE_UNDERSCORE_PREFIX_SILENCES_UNUSED_WARNING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_underscore_prefix_silences_unused_warning_test_test_info() {
    *TORQUE_UNDERSCORE_PREFIX_SILENCES_UNUSED_WARNING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"UnderscorePrefixSilencesUnusedWarning".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 473)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 473), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 473), UniquePtrTorqueUnderscorePrefixSilencesUnusedWarningTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueUnderscorePrefixSilencesUnusedWarningTest>, UniquePtrTorqueUnderscorePrefixSilencesUnusedWarningTest>(TestFactoryImpl::<TorqueUnderscorePrefixSilencesUnusedWarningTest>::new_torque_underscore_prefix_silences_unused_warning_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueUnderscorePrefixSilencesUnusedWarningTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_UNDERSCORE_PREFIX_SILENCES_UNUSED_WARNING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUnderscorePrefixSilencesUnusedWarningTestVtable {
    pub destroy: unsafe fn(*mut TorqueUnderscorePrefixSilencesUnusedWarningTest),
    pub delete: unsafe fn(*mut TorqueUnderscorePrefixSilencesUnusedWarningTest),
    pub set_up: unsafe fn(*mut TorqueUnderscorePrefixSilencesUnusedWarningTest),
    pub tear_down: unsafe fn(*mut TorqueUnderscorePrefixSilencesUnusedWarningTest),
    pub test_body: unsafe fn(*mut TorqueUnderscorePrefixSilencesUnusedWarningTest),
    pub setup: unsafe fn(*mut TorqueUnderscorePrefixSilencesUnusedWarningTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_UNDERSCORE_PREFIX_SILENCES_UNUSED_WARNING_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueUnderscorePrefixSilencesUnusedWarningTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueUnderscorePrefixSilencesUnusedWarningTestVtable {
        destroy: TorqueUnderscorePrefixSilencesUnusedWarningTest::destroy,
        delete: |p0| unsafe {
            TorqueUnderscorePrefixSilencesUnusedWarningTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueUnderscorePrefixSilencesUnusedWarningTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// TODO(almuthanna): This test was skipped because it causes a crash when it is
// ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUsingUnderscorePrefixedIdentifierErrorTest {
    pub base: Test,
}

impl TorqueUsingUnderscorePrefixedIdentifierErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(
                c"\n    @export macro Foo(y: Smi): void {\n      let _x: Smi = y;\n      check(_x == y);\n    }\n  "
                    .as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            expect_failing_compilation_string(t.live(), {
                has_substr::<25>(t_2.p(), rt::literal(b"Trying to reference '_x'\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_USING_UNDERSCORE_PREFIXED_IDENTIFIER_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_using_underscore_prefixed_identifier_error_test_test_info() {
    *TORQUE_USING_UNDERSCORE_PREFIXED_IDENTIFIER_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"UsingUnderscorePrefixedIdentifierError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 485)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 485), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 485), UniquePtrTorqueUsingUnderscorePrefixedIdentifierErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueUsingUnderscorePrefixedIdentifierErrorTest>, UniquePtrTorqueUsingUnderscorePrefixedIdentifierErrorTest>(TestFactoryImpl::<TorqueUsingUnderscorePrefixedIdentifierErrorTest>::new_torque_using_underscore_prefixed_identifier_error_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueUsingUnderscorePrefixedIdentifierErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_USING_UNDERSCORE_PREFIXED_IDENTIFIER_ERROR_TEST_VTABLE);
        // TODO(almuthanna): This test was skipped because it causes a crash when it is
        // ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUsingUnderscorePrefixedIdentifierErrorTestVtable {
    pub destroy: unsafe fn(*mut TorqueUsingUnderscorePrefixedIdentifierErrorTest),
    pub delete: unsafe fn(*mut TorqueUsingUnderscorePrefixedIdentifierErrorTest),
    pub set_up: unsafe fn(*mut TorqueUsingUnderscorePrefixedIdentifierErrorTest),
    pub tear_down: unsafe fn(*mut TorqueUsingUnderscorePrefixedIdentifierErrorTest),
    pub test_body: unsafe fn(*mut TorqueUsingUnderscorePrefixedIdentifierErrorTest),
    pub setup: unsafe fn(*mut TorqueUsingUnderscorePrefixedIdentifierErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_USING_UNDERSCORE_PREFIXED_IDENTIFIER_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueUsingUnderscorePrefixedIdentifierErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueUsingUnderscorePrefixedIdentifierErrorTestVtable {
        destroy: TorqueUsingUnderscorePrefixedIdentifierErrorTest::destroy,
        delete: |p0| unsafe {
            TorqueUsingUnderscorePrefixedIdentifierErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueUsingUnderscorePrefixedIdentifierErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUnusedArgumentLintErrorTest {
    pub base: Test,
}

impl TorqueUnusedArgumentLintErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() =
                string::with_s(c"\n    @export macro Foo(x: Smi): void {}\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<28>(t_2.p(), rt::literal(b"Variable 'x' is never used.\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_UNUSED_ARGUMENT_LINT_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_unused_argument_lint_error_test_test_info() {
    *TORQUE_UNUSED_ARGUMENT_LINT_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"UnusedArgumentLintError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                496,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                496,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                496,
            ),
            UniquePtrTorqueUnusedArgumentLintErrorTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueUnusedArgumentLintErrorTest>,
                    UniquePtrTorqueUnusedArgumentLintErrorTest,
                >(
                    TestFactoryImpl::<TorqueUnusedArgumentLintErrorTest>::new_torque_unused_argument_lint_error_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueUnusedArgumentLintErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_UNUSED_ARGUMENT_LINT_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUnusedArgumentLintErrorTestVtable {
    pub destroy: unsafe fn(*mut TorqueUnusedArgumentLintErrorTest),
    pub delete: unsafe fn(*mut TorqueUnusedArgumentLintErrorTest),
    pub set_up: unsafe fn(*mut TorqueUnusedArgumentLintErrorTest),
    pub tear_down: unsafe fn(*mut TorqueUnusedArgumentLintErrorTest),
    pub test_body: unsafe fn(*mut TorqueUnusedArgumentLintErrorTest),
    pub setup: unsafe fn(*mut TorqueUnusedArgumentLintErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_UNUSED_ARGUMENT_LINT_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueUnusedArgumentLintErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueUnusedArgumentLintErrorTestVtable {
        destroy: TorqueUnusedArgumentLintErrorTest::destroy,
        delete: |p0| unsafe {
            TorqueUnusedArgumentLintErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueUnusedArgumentLintErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest {
    pub base: Test,
}

impl TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(
            &mut rt::scoped(string::with_s(
                c"\n    @export macro Foo(_y: Smi): void {}\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
    }
}

pub static TORQUE_USING_UNDERSCORE_PREFIXED_ARGUMENT_SILENCES_WARNING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_using_underscore_prefixed_argument_silences_warning_test_test_info() {
    *TORQUE_USING_UNDERSCORE_PREFIXED_ARGUMENT_SILENCES_WARNING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"UsingUnderscorePrefixedArgumentSilencesWarning".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                503,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                503,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                503,
            ),
            UniquePtrTorqueUsingUnderscorePrefixedArgumentSilencesWarningTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest>,
                    UniquePtrTorqueUsingUnderscorePrefixedArgumentSilencesWarningTest,
                >(TestFactoryImpl::<
                    TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest,
                >::new_torque_using_underscore_prefixed_argument_silences_warning_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_USING_UNDERSCORE_PREFIXED_ARGUMENT_SILENCES_WARNING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUsingUnderscorePrefixedArgumentSilencesWarningTestVtable {
    pub destroy: unsafe fn(*mut TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest),
    pub delete: unsafe fn(*mut TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest),
    pub set_up: unsafe fn(*mut TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest),
    pub tear_down: unsafe fn(*mut TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest),
    pub test_body: unsafe fn(*mut TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest),
    pub setup:
        unsafe fn(*mut TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_USING_UNDERSCORE_PREFIXED_ARGUMENT_SILENCES_WARNING_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueUsingUnderscorePrefixedArgumentSilencesWarningTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueUsingUnderscorePrefixedArgumentSilencesWarningTestVtable {
        destroy: TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest::destroy,
        delete: |p0| unsafe {
            TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUnusedLabelLintErrorTest {
    pub base: Test,
}

impl TorqueUnusedLabelLintErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(
                c"\n    @export macro Foo(): void labels Bar {}\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            expect_failing_compilation_string(t.live(), {
                has_substr::<27>(t_2.p(), rt::literal(b"Label 'Bar' is never used.\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_UNUSED_LABEL_LINT_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_unused_label_lint_error_test_test_info() {
    *TORQUE_UNUSED_LABEL_LINT_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"UnusedLabelLintError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                509,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                509,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                509,
            ),
            UniquePtrTorqueUnusedLabelLintErrorTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueUnusedLabelLintErrorTest>,
                    UniquePtrTorqueUnusedLabelLintErrorTest,
                >(
                    TestFactoryImpl::<TorqueUnusedLabelLintErrorTest>::new_torque_unused_label_lint_error_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueUnusedLabelLintErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_UNUSED_LABEL_LINT_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUnusedLabelLintErrorTestVtable {
    pub destroy: unsafe fn(*mut TorqueUnusedLabelLintErrorTest),
    pub delete: unsafe fn(*mut TorqueUnusedLabelLintErrorTest),
    pub set_up: unsafe fn(*mut TorqueUnusedLabelLintErrorTest),
    pub tear_down: unsafe fn(*mut TorqueUnusedLabelLintErrorTest),
    pub test_body: unsafe fn(*mut TorqueUnusedLabelLintErrorTest),
    pub setup: unsafe fn(*mut TorqueUnusedLabelLintErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_UNUSED_LABEL_LINT_ERROR_TEST_VTABLE: rt::Const<(rt::VTable<TorqueUnusedLabelLintErrorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorqueUnusedLabelLintErrorTestVtable {
            destroy: TorqueUnusedLabelLintErrorTest::destroy,
            delete: |p0| unsafe {
                TorqueUnusedLabelLintErrorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TorqueUnusedLabelLintErrorTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUsingUnderScorePrefixLabelSilencesWarningTest {
    pub base: Test,
}

impl TorqueUsingUnderScorePrefixLabelSilencesWarningTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(
            &mut rt::scoped(string::with_s(
                c"\n    @export macro Foo(): void labels _Bar {}\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
    }
}

pub static TORQUE_USING_UNDER_SCORE_PREFIX_LABEL_SILENCES_WARNING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_using_under_score_prefix_label_silences_warning_test_test_info() {
    *TORQUE_USING_UNDER_SCORE_PREFIX_LABEL_SILENCES_WARNING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"UsingUnderScorePrefixLabelSilencesWarning".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                516,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                516,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                516,
            ),
            UniquePtrTorqueUsingUnderScorePrefixLabelSilencesWarningTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueUsingUnderScorePrefixLabelSilencesWarningTest>,
                    UniquePtrTorqueUsingUnderScorePrefixLabelSilencesWarningTest,
                >(TestFactoryImpl::<
                    TorqueUsingUnderScorePrefixLabelSilencesWarningTest,
                >::new_torque_using_under_score_prefix_label_silences_warning_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueUsingUnderScorePrefixLabelSilencesWarningTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_USING_UNDER_SCORE_PREFIX_LABEL_SILENCES_WARNING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUsingUnderScorePrefixLabelSilencesWarningTestVtable {
    pub destroy: unsafe fn(*mut TorqueUsingUnderScorePrefixLabelSilencesWarningTest),
    pub delete: unsafe fn(*mut TorqueUsingUnderScorePrefixLabelSilencesWarningTest),
    pub set_up: unsafe fn(*mut TorqueUsingUnderScorePrefixLabelSilencesWarningTest),
    pub tear_down: unsafe fn(*mut TorqueUsingUnderScorePrefixLabelSilencesWarningTest),
    pub test_body: unsafe fn(*mut TorqueUsingUnderScorePrefixLabelSilencesWarningTest),
    pub setup:
        unsafe fn(*mut TorqueUsingUnderScorePrefixLabelSilencesWarningTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_USING_UNDER_SCORE_PREFIX_LABEL_SILENCES_WARNING_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueUsingUnderScorePrefixLabelSilencesWarningTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueUsingUnderScorePrefixLabelSilencesWarningTestVtable {
        destroy: TorqueUsingUnderScorePrefixLabelSilencesWarningTest::destroy,
        delete: |p0| unsafe {
            TorqueUsingUnderScorePrefixLabelSilencesWarningTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueUsingUnderScorePrefixLabelSilencesWarningTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueNoUnusedWarningForImplicitArgumentsTest {
    pub base: Test,
}

impl TorqueNoUnusedWarningForImplicitArgumentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(
            &mut rt::scoped(string::with_s(
                c"\n    @export macro Foo(implicit c: Context, r: JSReceiver)(): void {}\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
    }
}

pub static TORQUE_NO_UNUSED_WARNING_FOR_IMPLICIT_ARGUMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_no_unused_warning_for_implicit_arguments_test_test_info() {
    *TORQUE_NO_UNUSED_WARNING_FOR_IMPLICIT_ARGUMENTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NoUnusedWarningForImplicitArguments".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 522)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 522), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 522), UniquePtrTorqueNoUnusedWarningForImplicitArgumentsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueNoUnusedWarningForImplicitArgumentsTest>, UniquePtrTorqueNoUnusedWarningForImplicitArgumentsTest>(TestFactoryImpl::<TorqueNoUnusedWarningForImplicitArgumentsTest>::new_torque_no_unused_warning_for_implicit_arguments_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueNoUnusedWarningForImplicitArgumentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_NO_UNUSED_WARNING_FOR_IMPLICIT_ARGUMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueNoUnusedWarningForImplicitArgumentsTestVtable {
    pub destroy: unsafe fn(*mut TorqueNoUnusedWarningForImplicitArgumentsTest),
    pub delete: unsafe fn(*mut TorqueNoUnusedWarningForImplicitArgumentsTest),
    pub set_up: unsafe fn(*mut TorqueNoUnusedWarningForImplicitArgumentsTest),
    pub tear_down: unsafe fn(*mut TorqueNoUnusedWarningForImplicitArgumentsTest),
    pub test_body: unsafe fn(*mut TorqueNoUnusedWarningForImplicitArgumentsTest),
    pub setup: unsafe fn(*mut TorqueNoUnusedWarningForImplicitArgumentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_NO_UNUSED_WARNING_FOR_IMPLICIT_ARGUMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueNoUnusedWarningForImplicitArgumentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueNoUnusedWarningForImplicitArgumentsTestVtable {
        destroy: TorqueNoUnusedWarningForImplicitArgumentsTest::destroy,
        delete: |p0| unsafe {
            TorqueNoUnusedWarningForImplicitArgumentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueNoUnusedWarningForImplicitArgumentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest {
    pub base: Test,
}

impl TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(
            &mut rt::scoped(string::with_s(
                c"\n    @export macro Foo(x: bool): void {\n      dcheck(x);\n    }\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
    }
}

pub static TORQUE_NO_UNUSED_WARNING_FOR_VARIABLES_ONLY_USED_IN_DCHECKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_no_unused_warning_for_variables_only_used_in_dchecks_test_test_info() {
    *TORQUE_NO_UNUSED_WARNING_FOR_VARIABLES_ONLY_USED_IN_DCHECKS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NoUnusedWarningForVariablesOnlyUsedInDchecks".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 528)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 528), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 528), UniquePtrTorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest>, UniquePtrTorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest>(TestFactoryImpl::<TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest>::new_torque_no_unused_warning_for_variables_only_used_in_dchecks_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_NO_UNUSED_WARNING_FOR_VARIABLES_ONLY_USED_IN_DCHECKS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTestVtable {
    pub destroy: unsafe fn(*mut TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest),
    pub delete: unsafe fn(*mut TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest),
    pub set_up: unsafe fn(*mut TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest),
    pub tear_down: unsafe fn(*mut TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest),
    pub test_body: unsafe fn(*mut TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest),
    pub setup:
        unsafe fn(*mut TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_NO_UNUSED_WARNING_FOR_VARIABLES_ONLY_USED_IN_DCHECKS_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTestVtable {
        destroy: TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest::destroy,
        delete: |p0| unsafe {
            TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// TODO(almuthanna): This test was skipped because it causes a crash when it is
// ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueImportNonExistentFileTest {
    pub base: Test,
}

impl TorqueImportNonExistentFileTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"import \"foo/bar.tq\"".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<29>(t_2.p(), rt::literal(b"File 'foo/bar.tq' not found.\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_IMPORT_NON_EXISTENT_FILE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_import_non_existent_file_test_test_info() {
    *TORQUE_IMPORT_NON_EXISTENT_FILE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ImportNonExistentFile".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                540,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                540,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                540,
            ),
            UniquePtrTorqueImportNonExistentFileTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueImportNonExistentFileTest>,
                    UniquePtrTorqueImportNonExistentFileTest,
                >(
                    TestFactoryImpl::<TorqueImportNonExistentFileTest>::new_torque_import_non_existent_file_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueImportNonExistentFileTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_IMPORT_NON_EXISTENT_FILE_TEST_VTABLE);
        // TODO(almuthanna): This test was skipped because it causes a crash when it is
        // ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueImportNonExistentFileTestVtable {
    pub destroy: unsafe fn(*mut TorqueImportNonExistentFileTest),
    pub delete: unsafe fn(*mut TorqueImportNonExistentFileTest),
    pub set_up: unsafe fn(*mut TorqueImportNonExistentFileTest),
    pub tear_down: unsafe fn(*mut TorqueImportNonExistentFileTest),
    pub test_body: unsafe fn(*mut TorqueImportNonExistentFileTest),
    pub setup: unsafe fn(*mut TorqueImportNonExistentFileTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_IMPORT_NON_EXISTENT_FILE_TEST_VTABLE: rt::Const<
    (rt::VTable<TorqueImportNonExistentFileTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueImportNonExistentFileTestVtable {
        destroy: TorqueImportNonExistentFileTest::destroy,
        delete: |p0| unsafe {
            TorqueImportNonExistentFileTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueImportNonExistentFileTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLetShouldBeConstLintErrorTest {
    pub base: Test,
}

impl TorqueLetShouldBeConstLintErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(
                c"\n    @export macro Foo(y: Smi): Smi {\n      let x: Smi = y;\n      return x;\n    }".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            expect_failing_compilation_string(t.live(), {
                has_substr::<35>(t_2.p(), rt::literal(b"Variable 'x' is never assigned to.\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_LET_SHOULD_BE_CONST_LINT_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_let_should_be_const_lint_error_test_test_info() {
    *TORQUE_LET_SHOULD_BE_CONST_LINT_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"LetShouldBeConstLintError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 546)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 546), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 546), UniquePtrTorqueLetShouldBeConstLintErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLetShouldBeConstLintErrorTest>, UniquePtrTorqueLetShouldBeConstLintErrorTest>(TestFactoryImpl::<TorqueLetShouldBeConstLintErrorTest>::new_torque_let_should_be_const_lint_error_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLetShouldBeConstLintErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LET_SHOULD_BE_CONST_LINT_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLetShouldBeConstLintErrorTestVtable {
    pub destroy: unsafe fn(*mut TorqueLetShouldBeConstLintErrorTest),
    pub delete: unsafe fn(*mut TorqueLetShouldBeConstLintErrorTest),
    pub set_up: unsafe fn(*mut TorqueLetShouldBeConstLintErrorTest),
    pub tear_down: unsafe fn(*mut TorqueLetShouldBeConstLintErrorTest),
    pub test_body: unsafe fn(*mut TorqueLetShouldBeConstLintErrorTest),
    pub setup: unsafe fn(*mut TorqueLetShouldBeConstLintErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LET_SHOULD_BE_CONST_LINT_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLetShouldBeConstLintErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLetShouldBeConstLintErrorTestVtable {
        destroy: TorqueLetShouldBeConstLintErrorTest::destroy,
        delete: |p0| unsafe {
            TorqueLetShouldBeConstLintErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLetShouldBeConstLintErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLetShouldBeConstIsSkippedForStructsTest {
    pub base: Test,
}

impl TorqueLetShouldBeConstIsSkippedForStructsTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n    struct Foo{ a: Smi; }\n    @export macro Bar(x: Smi): Foo {\n      let foo = Foo{a: x};\n      return foo;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>))).0);
    }
}

pub static TORQUE_LET_SHOULD_BE_CONST_IS_SKIPPED_FOR_STRUCTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_let_should_be_const_is_skipped_for_structs_test_test_info() {
    *TORQUE_LET_SHOULD_BE_CONST_IS_SKIPPED_FOR_STRUCTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"LetShouldBeConstIsSkippedForStructs".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 555)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 555), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 555), UniquePtrTorqueLetShouldBeConstIsSkippedForStructsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLetShouldBeConstIsSkippedForStructsTest>, UniquePtrTorqueLetShouldBeConstIsSkippedForStructsTest>(TestFactoryImpl::<TorqueLetShouldBeConstIsSkippedForStructsTest>::new_torque_let_should_be_const_is_skipped_for_structs_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLetShouldBeConstIsSkippedForStructsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LET_SHOULD_BE_CONST_IS_SKIPPED_FOR_STRUCTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLetShouldBeConstIsSkippedForStructsTestVtable {
    pub destroy: unsafe fn(*mut TorqueLetShouldBeConstIsSkippedForStructsTest),
    pub delete: unsafe fn(*mut TorqueLetShouldBeConstIsSkippedForStructsTest),
    pub set_up: unsafe fn(*mut TorqueLetShouldBeConstIsSkippedForStructsTest),
    pub tear_down: unsafe fn(*mut TorqueLetShouldBeConstIsSkippedForStructsTest),
    pub test_body: unsafe fn(*mut TorqueLetShouldBeConstIsSkippedForStructsTest),
    pub setup: unsafe fn(*mut TorqueLetShouldBeConstIsSkippedForStructsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LET_SHOULD_BE_CONST_IS_SKIPPED_FOR_STRUCTS_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLetShouldBeConstIsSkippedForStructsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLetShouldBeConstIsSkippedForStructsTestVtable {
        destroy: TorqueLetShouldBeConstIsSkippedForStructsTest::destroy,
        delete: |p0| unsafe {
            TorqueLetShouldBeConstIsSkippedForStructsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLetShouldBeConstIsSkippedForStructsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// TODO(almuthanna): These tests were skipped because they cause a crash when
// they are ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueGenericAbstractTypeTest {
    pub base: Test,
}

impl TorqueGenericAbstractTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n    type Foo<T: type> extends HeapObject;\n    extern macro F1(HeapObject): void;\n    macro F2<T: type>(x: Foo<T>): void {\n      F1(x);\n    }\n    @export\n    macro F3(a: Foo<Smi>, b: Foo<HeapObject>): void {\n      F2(a);\n      F2(b);\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    type Foo<T: type> extends HeapObject;\n    macro F1<T: type>(x: Foo<T>): void {}\n    @export\n    macro F2(a: Foo<Smi>): void {\n      F1<HeapObject>(a);\n    }".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<30>(t_2.p(), rt::literal(b"cannot find suitable callable\0"));
                t_2.live()
            });
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    type Foo<T: type> extends HeapObject;\n    extern macro F1(Foo<HeapObject>): void;\n    @export\n    macro F2(a: Foo<Smi>): void {\n      F1(a);\n    }".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<30>(t_2.p(), rt::literal(b"cannot find suitable callable\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_GENERIC_ABSTRACT_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_generic_abstract_type_test_test_info() {
    *TORQUE_GENERIC_ABSTRACT_TYPE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"GenericAbstractType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                569,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                569,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                569,
            ),
            UniquePtrTorqueGenericAbstractTypeTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueGenericAbstractTypeTest>,
                    UniquePtrTorqueGenericAbstractTypeTest,
                >(
                    TestFactoryImpl::<TorqueGenericAbstractTypeTest>::new_torque_generic_abstract_type_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueGenericAbstractTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_GENERIC_ABSTRACT_TYPE_TEST_VTABLE);
        // TODO(almuthanna): These tests were skipped because they cause a crash when
        // they are ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueGenericAbstractTypeTestVtable {
    pub destroy: unsafe fn(*mut TorqueGenericAbstractTypeTest),
    pub delete: unsafe fn(*mut TorqueGenericAbstractTypeTest),
    pub set_up: unsafe fn(*mut TorqueGenericAbstractTypeTest),
    pub tear_down: unsafe fn(*mut TorqueGenericAbstractTypeTest),
    pub test_body: unsafe fn(*mut TorqueGenericAbstractTypeTest),
    pub setup: unsafe fn(*mut TorqueGenericAbstractTypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_GENERIC_ABSTRACT_TYPE_TEST_VTABLE: rt::Const<(rt::VTable<TorqueGenericAbstractTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorqueGenericAbstractTypeTestVtable {
            destroy: TorqueGenericAbstractTypeTest::destroy,
            delete: |p0| unsafe {
                TorqueGenericAbstractTypeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TorqueGenericAbstractTypeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueSpecializationRequestersTest {
    pub base: Test,
}

impl TorqueSpecializationRequestersTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, [pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>; 3]);
            rt::temp!(t_6, VectorStringHasSubstrMatcher);
            *t.p() = string::with_s(c"\n    macro A<T: type extends HeapObject>(): void {}\n    macro B<T: type>(): void {\n      A<T>();\n    }\n    macro C<T: type>(): void {\n      B<T>();\n    }\n    macro D(): void {\n      C<Smi>();\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation(t.live(), {
                let a = t_5.p() as *mut pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>;
                *t_2.p() = string::with_s(c"cannot find suitable callable".as_ptr(), rt::zeroed!(allocator<i8>));
                substr_tester(a, t_2.live(), 4, 7);
                substr_tester(
                    a.add(1),
                    {
                        *t_3.p() = string::with_s(
                            c"Note: in specialization B<Smi> requested here".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    7,
                    7,
                );
                substr_tester(
                    a.add(2),
                    {
                        *t_4.p() = string::with_s(
                            c"Note: in specialization C<Smi> requested here".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_4.live()
                    },
                    10,
                    7,
                );
                *t_6.p() = VectorStringHasSubstrMatcher::from_initializer_list_initializer_list_2(initializer_list::<
                    pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
                >::of(
                    t_5.live()
                ));
                t_6.live()
            });
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, [pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>; 3]);
            rt::temp!(t_6, VectorStringHasSubstrMatcher);
            *t.p() = string::with_s(c"\n    extern macro RetVal(): Object;\n    builtin A<T: type extends HeapObject>(implicit context: Context)(): Object {\n      return RetVal();\n    }\n    builtin B<T: type>(implicit context: Context)(): Object {\n      return A<T>();\n    }\n    builtin C<T: type>(implicit context: Context)(): Object {\n      return B<T>();\n    }\n    builtin D(implicit context: Context)(): Object {\n      return C<Smi>();\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation(t.live(), {
                let a = t_5.p() as *mut pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>;
                *t_2.p() = string::with_s(c"cannot find suitable callable".as_ptr(), rt::zeroed!(allocator<i8>));
                substr_tester(a, t_2.live(), 7, 14);
                substr_tester(
                    a.add(1),
                    {
                        *t_3.p() = string::with_s(
                            c"Note: in specialization B<Smi> requested here".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    10,
                    14,
                );
                substr_tester(
                    a.add(2),
                    {
                        *t_4.p() = string::with_s(
                            c"Note: in specialization C<Smi> requested here".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_4.live()
                    },
                    13,
                    14,
                );
                *t_6.p() = VectorStringHasSubstrMatcher::from_initializer_list_initializer_list_2(initializer_list::<
                    pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
                >::of(
                    t_5.live()
                ));
                t_6.live()
            });
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, [pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>; 3]);
            rt::temp!(t_6, VectorStringHasSubstrMatcher);
            *t.p() = string::with_s(c"\n    struct A<T: type extends HeapObject> {}\n    struct B<T: type> {\n      a: A<T>;\n    }\n    struct C<T: type> {\n      b: B<T>;\n    }\n    struct D {\n      c: C<Smi>;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation(t.live(), {
                let a = t_5.p() as *mut pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>;
                *t_2.p() = string::with_s(c"Could not instantiate generic".as_ptr(), rt::zeroed!(allocator<i8>));
                substr_tester(a, t_2.live(), 4, 10);
                substr_tester(
                    a.add(1),
                    {
                        *t_3.p() = string::with_s(
                            c"Note: in specialization B<Smi> requested here".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    7,
                    10,
                );
                substr_tester(
                    a.add(2),
                    {
                        *t_4.p() = string::with_s(
                            c"Note: in specialization C<Smi> requested here".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_4.live()
                    },
                    10,
                    10,
                );
                *t_6.p() = VectorStringHasSubstrMatcher::from_initializer_list_initializer_list_2(initializer_list::<
                    pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
                >::of(
                    t_5.live()
                ));
                t_6.live()
            });
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, [pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>; 3]);
            rt::temp!(t_6, VectorStringHasSubstrMatcher);
            *t.p() = string::with_s(c"\n    macro A<T: type extends HeapObject>(): void {}\n    macro B<T: type>(): void {\n      A<T>();\n    }\n    struct C<T: type> {\n      macro Method(): void {\n        B<T>();\n      }\n    }\n    macro D(_b: C<Smi>): void {}\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation(t.live(), {
                let a = t_5.p() as *mut pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>;
                *t_2.p() = string::with_s(c"cannot find suitable callable".as_ptr(), rt::zeroed!(allocator<i8>));
                substr_tester(a, t_2.live(), 4, 7);
                substr_tester(
                    a.add(1),
                    {
                        *t_3.p() = string::with_s(
                            c"Note: in specialization B<Smi> requested here".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    8,
                    9,
                );
                substr_tester(
                    a.add(2),
                    {
                        *t_4.p() = string::with_s(
                            c"Note: in specialization C<Smi> requested here".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_4.live()
                    },
                    11,
                    5,
                );
                *t_6.p() = VectorStringHasSubstrMatcher::from_initializer_list_initializer_list_2(initializer_list::<
                    pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
                >::of(
                    t_5.live()
                ));
                t_6.live()
            });
        }
    }
}

pub static TORQUE_SPECIALIZATION_REQUESTERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_specialization_requesters_test_test_info() {
    *TORQUE_SPECIALIZATION_REQUESTERS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SpecializationRequesters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                602,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                602,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                602,
            ),
            UniquePtrTorqueSpecializationRequestersTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueSpecializationRequestersTest>,
                    UniquePtrTorqueSpecializationRequestersTest,
                >(
                    TestFactoryImpl::<TorqueSpecializationRequestersTest>::new_torque_specialization_requesters_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueSpecializationRequestersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_SPECIALIZATION_REQUESTERS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueSpecializationRequestersTestVtable {
    pub destroy: unsafe fn(*mut TorqueSpecializationRequestersTest),
    pub delete: unsafe fn(*mut TorqueSpecializationRequestersTest),
    pub set_up: unsafe fn(*mut TorqueSpecializationRequestersTest),
    pub tear_down: unsafe fn(*mut TorqueSpecializationRequestersTest),
    pub test_body: unsafe fn(*mut TorqueSpecializationRequestersTest),
    pub setup: unsafe fn(*mut TorqueSpecializationRequestersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_SPECIALIZATION_REQUESTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueSpecializationRequestersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueSpecializationRequestersTestVtable {
        destroy: TorqueSpecializationRequestersTest::destroy,
        delete: |p0| unsafe {
            TorqueSpecializationRequestersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueSpecializationRequestersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueEnumsTest {
    pub base: Test,
}

impl TorqueEnumsTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n    extern enum MyEnum {\n      kValue0,\n      kValue1,\n      @sameEnumValueAs(kValue0) kValue2,\n      kValue3\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    extern enum MyEmptyEnum {\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<21>(t_2.p(), rt::literal(b"unexpected token \"}\"\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_ENUMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_enums_test_test_info() {
    *TORQUE_ENUMS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Enums".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                684,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                684,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                684,
            ),
            UniquePtrTorqueEnumsTest::release(
                &mut rt::scoped(make_unique::<TestFactoryImpl<TorqueEnumsTest>, UniquePtrTorqueEnumsTest>(
                    TestFactoryImpl::<TorqueEnumsTest>::new_torque_enums_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueEnumsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_ENUMS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueEnumsTestVtable {
    pub destroy: unsafe fn(*mut TorqueEnumsTest),
    pub delete: unsafe fn(*mut TorqueEnumsTest),
    pub set_up: unsafe fn(*mut TorqueEnumsTest),
    pub tear_down: unsafe fn(*mut TorqueEnumsTest),
    pub test_body: unsafe fn(*mut TorqueEnumsTest),
    pub setup: unsafe fn(*mut TorqueEnumsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_ENUMS_TEST_VTABLE: rt::Const<(rt::VTable<TorqueEnumsTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueEnumsTestVtable {
        destroy: TorqueEnumsTest::destroy,
        delete: |p0| unsafe {
            TorqueEnumsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueEnumsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueEnumInTypeswitchTest {
    pub base: Test,
}

impl TorqueEnumInTypeswitchTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n    extern enum MyEnum extends Smi {\n      kA,\n      kB,\n      kC\n    }\n\n    @export\n    macro Test(implicit context: Context)(v : MyEnum): Smi {\n      typeswitch(v) {\n        case (MyEnum::kA | MyEnum::kB): {\n          return 1;\n        }\n        case (MyEnum::kC): {\n          return 2;\n        }\n      }\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n    extern enum MyEnum extends Smi {\n      kA,\n      kB,\n      kC,\n      ...\n    }\n\n    @export\n    macro Test(implicit context: Context)(v : MyEnum): Smi {\n      typeswitch(v) {\n         case (MyEnum::kC): {\n          return 2;\n        }\n        case (MyEnum::kA | MyEnum::kB): {\n          return 1;\n        }\n       case (MyEnum): {\n          return 0;\n        }\n      }\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n  extern enum MyEnum extends Smi {\n    kA,\n    kB,\n    kC,\n    ...\n  }\n\n  @export\n  macro Test(implicit context: Context)(b: bool): Smi {\n    return b ? MyEnum::kB : MyEnum::kA;\n  }\n".as_ptr(), rt::zeroed!(allocator<i8>))).0);
    }
}

pub static TORQUE_ENUM_IN_TYPESWITCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_enum_in_typeswitch_test_test_info() {
    *TORQUE_ENUM_IN_TYPESWITCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"EnumInTypeswitch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                701,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                701,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                701,
            ),
            UniquePtrTorqueEnumInTypeswitchTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueEnumInTypeswitchTest>,
                    UniquePtrTorqueEnumInTypeswitchTest,
                >(
                    TestFactoryImpl::<TorqueEnumInTypeswitchTest>::new_torque_enum_in_typeswitch_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueEnumInTypeswitchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_ENUM_IN_TYPESWITCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueEnumInTypeswitchTestVtable {
    pub destroy: unsafe fn(*mut TorqueEnumInTypeswitchTest),
    pub delete: unsafe fn(*mut TorqueEnumInTypeswitchTest),
    pub set_up: unsafe fn(*mut TorqueEnumInTypeswitchTest),
    pub tear_down: unsafe fn(*mut TorqueEnumInTypeswitchTest),
    pub test_body: unsafe fn(*mut TorqueEnumInTypeswitchTest),
    pub setup: unsafe fn(*mut TorqueEnumInTypeswitchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_ENUM_IN_TYPESWITCH_TEST_VTABLE: rt::Const<(rt::VTable<TorqueEnumInTypeswitchTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorqueEnumInTypeswitchTestVtable {
            destroy: TorqueEnumInTypeswitchTest::destroy,
            delete: |p0| unsafe {
                TorqueEnumInTypeswitchTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TorqueEnumInTypeswitchTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueEnumTypeAnnotationsTest {
    pub base: Test,
}

impl TorqueEnumTypeAnnotationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n    type Type1 extends intptr;\n    type Type2 extends intptr;\n    extern enum MyEnum extends intptr {\n      kValue1: Type1,\n      kValue2: Type2,\n      kValue3\n    }\n    @export macro Foo(): void {\n      const _a: Type1 = MyEnum::kValue1;\n      const _b: Type2 = MyEnum::kValue2;\n      const _c: intptr = MyEnum::kValue3;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>))).0);
    }
}

pub static TORQUE_ENUM_TYPE_ANNOTATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_enum_type_annotations_test_test_info() {
    *TORQUE_ENUM_TYPE_ANNOTATIONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"EnumTypeAnnotations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                761,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                761,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                761,
            ),
            UniquePtrTorqueEnumTypeAnnotationsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueEnumTypeAnnotationsTest>,
                    UniquePtrTorqueEnumTypeAnnotationsTest,
                >(
                    TestFactoryImpl::<TorqueEnumTypeAnnotationsTest>::new_torque_enum_type_annotations_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueEnumTypeAnnotationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_ENUM_TYPE_ANNOTATIONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueEnumTypeAnnotationsTestVtable {
    pub destroy: unsafe fn(*mut TorqueEnumTypeAnnotationsTest),
    pub delete: unsafe fn(*mut TorqueEnumTypeAnnotationsTest),
    pub set_up: unsafe fn(*mut TorqueEnumTypeAnnotationsTest),
    pub tear_down: unsafe fn(*mut TorqueEnumTypeAnnotationsTest),
    pub test_body: unsafe fn(*mut TorqueEnumTypeAnnotationsTest),
    pub setup: unsafe fn(*mut TorqueEnumTypeAnnotationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_ENUM_TYPE_ANNOTATIONS_TEST_VTABLE: rt::Const<(rt::VTable<TorqueEnumTypeAnnotationsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorqueEnumTypeAnnotationsTestVtable {
            destroy: TorqueEnumTypeAnnotationsTest::destroy,
            delete: |p0| unsafe {
                TorqueEnumTypeAnnotationsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TorqueEnumTypeAnnotationsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueConstClassFieldsTest {
    pub base: Test,
}

impl TorqueConstClassFieldsTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n    class Foo extends HeapObject {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      const _x: int32 = o.x;\n      o.y = n;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    class Foo extends HeapObject {\n      const x: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      o.x = n;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<29>(t_2.p(), rt::literal(b"cannot assign to const value\0"));
                t_2.live()
            });
        }
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n    class Foo extends HeapObject {\n      s: Bar;\n    }\n    struct Bar {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      const _x: int32 = o.s.x;\n      // Assigning a struct as a value is OK, even when the struct contains\n      // const fields.\n      o.s = Bar{x: n, y: n};\n      o.s.y = n;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    class Foo extends HeapObject {\n      const s: Bar;\n    }\n    struct Bar {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      o.s.y = n;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<29>(t_2.p(), rt::literal(b"cannot assign to const value\0"));
                t_2.live()
            });
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    class Foo extends HeapObject {\n      s: Bar;\n    }\n    struct Bar {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      o.s.x = n;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<29>(t_2.p(), rt::literal(b"cannot assign to const value\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_CONST_CLASS_FIELDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_const_class_fields_test_test_info() {
    *TORQUE_CONST_CLASS_FIELDS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ConstClassFields".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                778,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                778,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                778,
            ),
            UniquePtrTorqueConstClassFieldsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueConstClassFieldsTest>,
                    UniquePtrTorqueConstClassFieldsTest,
                >(
                    TestFactoryImpl::<TorqueConstClassFieldsTest>::new_torque_const_class_fields_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueConstClassFieldsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_CONST_CLASS_FIELDS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueConstClassFieldsTestVtable {
    pub destroy: unsafe fn(*mut TorqueConstClassFieldsTest),
    pub delete: unsafe fn(*mut TorqueConstClassFieldsTest),
    pub set_up: unsafe fn(*mut TorqueConstClassFieldsTest),
    pub tear_down: unsafe fn(*mut TorqueConstClassFieldsTest),
    pub test_body: unsafe fn(*mut TorqueConstClassFieldsTest),
    pub setup: unsafe fn(*mut TorqueConstClassFieldsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_CONST_CLASS_FIELDS_TEST_VTABLE: rt::Const<(rt::VTable<TorqueConstClassFieldsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorqueConstClassFieldsTestVtable {
            destroy: TorqueConstClassFieldsTest::destroy,
            delete: |p0| unsafe {
                TorqueConstClassFieldsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TorqueConstClassFieldsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueReferencesTest {
    pub base: Test,
}

impl TorqueReferencesTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n    class Foo extends HeapObject {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      const constRefX: const &int32 = &o.x;\n      const refY: &int32 = &o.y;\n      const constRefY: const &int32 = refY;\n      const _x: int32 = *constRefX;\n      const _y1: int32 = *refY;\n      const _y2: int32 = *constRefY;\n      *refY = n;\n      let r: const &int32 = constRefX;\n      r = constRefY;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    class Foo extends HeapObject {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo): void {\n      const _refX: &int32 = &o.x;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<69>(
                    t_2.p(),
                    rt::literal(b"cannot use expression of type const &int32 as a value of type &int32\0"),
                );
                t_2.live()
            });
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    class Foo extends HeapObject {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      const constRefX: const &int32 = &o.x;\n      *constRefX = n;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<29>(t_2.p(), rt::literal(b"cannot assign to const value\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_REFERENCES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_references_test_test_info() {
    *TORQUE_REFERENCES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"References".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                856,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                856,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                856,
            ),
            UniquePtrTorqueReferencesTest::release(
                &mut rt::scoped(make_unique::<TestFactoryImpl<TorqueReferencesTest>, UniquePtrTorqueReferencesTest>(
                    TestFactoryImpl::<TorqueReferencesTest>::new_torque_references_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueReferencesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_REFERENCES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueReferencesTestVtable {
    pub destroy: unsafe fn(*mut TorqueReferencesTest),
    pub delete: unsafe fn(*mut TorqueReferencesTest),
    pub set_up: unsafe fn(*mut TorqueReferencesTest),
    pub tear_down: unsafe fn(*mut TorqueReferencesTest),
    pub test_body: unsafe fn(*mut TorqueReferencesTest),
    pub setup: unsafe fn(*mut TorqueReferencesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_REFERENCES_TEST_VTABLE: rt::Const<(rt::VTable<TorqueReferencesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorqueReferencesTestVtable {
            destroy: TorqueReferencesTest::destroy,
            delete: |p0| unsafe {
                TorqueReferencesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TorqueReferencesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCatchFirstHandlerTest {
    pub base: Test,
}

impl TorqueCatchFirstHandlerTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    @export\n    macro Test(): void {\n      try {\n      } label Foo {\n      } catch (_e, _m) {}\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<63>(
                    t_2.p(),
                    rt::literal(b"catch handler always has to be first, before any label handler\0"),
                );
                t_2.live()
            });
        }
    }
}

pub static TORQUE_CATCH_FIRST_HANDLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_catch_first_handler_test_test_info() {
    *TORQUE_CATCH_FIRST_HANDLER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CatchFirstHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                906,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                906,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                906,
            ),
            UniquePtrTorqueCatchFirstHandlerTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueCatchFirstHandlerTest>,
                    UniquePtrTorqueCatchFirstHandlerTest,
                >(
                    TestFactoryImpl::<TorqueCatchFirstHandlerTest>::new_torque_catch_first_handler_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueCatchFirstHandlerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_CATCH_FIRST_HANDLER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCatchFirstHandlerTestVtable {
    pub destroy: unsafe fn(*mut TorqueCatchFirstHandlerTest),
    pub delete: unsafe fn(*mut TorqueCatchFirstHandlerTest),
    pub set_up: unsafe fn(*mut TorqueCatchFirstHandlerTest),
    pub tear_down: unsafe fn(*mut TorqueCatchFirstHandlerTest),
    pub test_body: unsafe fn(*mut TorqueCatchFirstHandlerTest),
    pub setup: unsafe fn(*mut TorqueCatchFirstHandlerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_CATCH_FIRST_HANDLER_TEST_VTABLE: rt::Const<(rt::VTable<TorqueCatchFirstHandlerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorqueCatchFirstHandlerTestVtable {
            destroy: TorqueCatchFirstHandlerTest::destroy,
            delete: |p0| unsafe {
                TorqueCatchFirstHandlerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TorqueCatchFirstHandlerTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueOverlappingBitFieldInitializersTest {
    pub base: Test,
}

impl TorqueOverlappingBitFieldInitializersTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(string, source = string::with_s(c"\n    extern macro Unsigned(int32): uint32;\n    bitfield struct S extends uint32 {\n      a: uint32: 3 bit;\n      b: uint32: 3 bit at 2;\n    }\n    @export\n    macro Test(a: uint32, b: uint32): S {\n      return S{a: a, b: b};\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>)));
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::new_copy(&raw const source);
            expect_failing_compilation_string(t.live(), {
                has_substr::<36>(t_2.p(), rt::literal(b"Overlapping bitfield initializer: b\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_OVERLAPPING_BIT_FIELD_INITIALIZERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_overlapping_bit_field_initializers_test_test_info() {
    *TORQUE_OVERLAPPING_BIT_FIELD_INITIALIZERS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"OverlappingBitFieldInitializers".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 920)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 920), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 920), UniquePtrTorqueOverlappingBitFieldInitializersTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueOverlappingBitFieldInitializersTest>, UniquePtrTorqueOverlappingBitFieldInitializersTest>(TestFactoryImpl::<TorqueOverlappingBitFieldInitializersTest>::new_torque_overlapping_bit_field_initializers_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueOverlappingBitFieldInitializersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_OVERLAPPING_BIT_FIELD_INITIALIZERS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueOverlappingBitFieldInitializersTestVtable {
    pub destroy: unsafe fn(*mut TorqueOverlappingBitFieldInitializersTest),
    pub delete: unsafe fn(*mut TorqueOverlappingBitFieldInitializersTest),
    pub set_up: unsafe fn(*mut TorqueOverlappingBitFieldInitializersTest),
    pub tear_down: unsafe fn(*mut TorqueOverlappingBitFieldInitializersTest),
    pub test_body: unsafe fn(*mut TorqueOverlappingBitFieldInitializersTest),
    pub setup: unsafe fn(*mut TorqueOverlappingBitFieldInitializersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_OVERLAPPING_BIT_FIELD_INITIALIZERS_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueOverlappingBitFieldInitializersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueOverlappingBitFieldInitializersTestVtable {
        destroy: TorqueOverlappingBitFieldInitializersTest::destroy,
        delete: |p0| unsafe {
            TorqueOverlappingBitFieldInitializersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueOverlappingBitFieldInitializersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueBitFieldLogicalAndTest {
    pub base: Test,
}

impl TorqueBitFieldLogicalAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(string, prelude = string::with_s(c"\n    bitfield struct S extends uint32 {\n      a: bool: 1 bit;\n      b: bool: 1 bit;\n      c: int32: 5 bit;\n    }\n    macro Test(s: S): bool { return\n  ".as_ptr(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, postlude = string::with_s(c";}".as_ptr(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, message = string::with_s(c"use & rather than &&".as_ptr(), rt::zeroed!(allocator<i8>)));
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, PolymorphicMatcher<HasSubstrMatcher>);
            add_copy(
                t_2.p(),
                {
                    add_copy_copy_str(t.p(), &raw const prelude, c"s.a && s.b".as_ptr());
                    t.live()
                },
                &raw const postlude,
            );
            expect_failing_compilation_string(t_2.live(), {
                has_substr_string(t_3.p(), &raw const message);
                t_3.live()
            });
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, PolymorphicMatcher<HasSubstrMatcher>);
            add_copy(
                t_2.p(),
                {
                    add_copy_copy_str(t.p(), &raw const prelude, c"s.a && !s.b".as_ptr());
                    t.live()
                },
                &raw const postlude,
            );
            expect_failing_compilation_string(t_2.live(), {
                has_substr_string(t_3.p(), &raw const message);
                t_3.live()
            });
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, PolymorphicMatcher<HasSubstrMatcher>);
            add_copy(
                t_2.p(),
                {
                    add_copy_copy_str(t.p(), &raw const prelude, c"!s.b && s.c == 34".as_ptr());
                    t.live()
                },
                &raw const postlude,
            );
            expect_failing_compilation_string(t_2.live(), {
                has_substr_string(t_3.p(), &raw const message);
                t_3.live()
            });
        }
    }
}

pub static TORQUE_BIT_FIELD_LOGICAL_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_bit_field_logical_and_test_test_info() {
    *TORQUE_BIT_FIELD_LOGICAL_AND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BitFieldLogicalAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                936,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                936,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                936,
            ),
            UniquePtrTorqueBitFieldLogicalAndTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueBitFieldLogicalAndTest>,
                    UniquePtrTorqueBitFieldLogicalAndTest,
                >(
                    TestFactoryImpl::<TorqueBitFieldLogicalAndTest>::new_torque_bit_field_logical_and_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueBitFieldLogicalAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_BIT_FIELD_LOGICAL_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueBitFieldLogicalAndTestVtable {
    pub destroy: unsafe fn(*mut TorqueBitFieldLogicalAndTest),
    pub delete: unsafe fn(*mut TorqueBitFieldLogicalAndTest),
    pub set_up: unsafe fn(*mut TorqueBitFieldLogicalAndTest),
    pub tear_down: unsafe fn(*mut TorqueBitFieldLogicalAndTest),
    pub test_body: unsafe fn(*mut TorqueBitFieldLogicalAndTest),
    pub setup: unsafe fn(*mut TorqueBitFieldLogicalAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_BIT_FIELD_LOGICAL_AND_TEST_VTABLE: rt::Const<(rt::VTable<TorqueBitFieldLogicalAndTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorqueBitFieldLogicalAndTestVtable {
            destroy: TorqueBitFieldLogicalAndTest::destroy,
            delete: |p0| unsafe {
                TorqueBitFieldLogicalAndTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TorqueBitFieldLogicalAndTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueFieldAccessOnNonClassTypeTest {
    pub base: Test,
}

impl TorqueFieldAccessOnNonClassTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(
                c"\n    @export\n    macro Test(x: Number): Map {\n      return x.map;\n    }\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            expect_failing_compilation_string(t.live(), {
                has_substr::<4>(t_2.p(), rt::literal(b"map\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_FIELD_ACCESS_ON_NON_CLASS_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_field_access_on_non_class_type_test_test_info() {
    *TORQUE_FIELD_ACCESS_ON_NON_CLASS_TYPE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FieldAccessOnNonClassType".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 955)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 955), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 955), UniquePtrTorqueFieldAccessOnNonClassTypeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueFieldAccessOnNonClassTypeTest>, UniquePtrTorqueFieldAccessOnNonClassTypeTest>(TestFactoryImpl::<TorqueFieldAccessOnNonClassTypeTest>::new_torque_field_access_on_non_class_type_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueFieldAccessOnNonClassTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_FIELD_ACCESS_ON_NON_CLASS_TYPE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueFieldAccessOnNonClassTypeTestVtable {
    pub destroy: unsafe fn(*mut TorqueFieldAccessOnNonClassTypeTest),
    pub delete: unsafe fn(*mut TorqueFieldAccessOnNonClassTypeTest),
    pub set_up: unsafe fn(*mut TorqueFieldAccessOnNonClassTypeTest),
    pub tear_down: unsafe fn(*mut TorqueFieldAccessOnNonClassTypeTest),
    pub test_body: unsafe fn(*mut TorqueFieldAccessOnNonClassTypeTest),
    pub setup: unsafe fn(*mut TorqueFieldAccessOnNonClassTypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_FIELD_ACCESS_ON_NON_CLASS_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueFieldAccessOnNonClassTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueFieldAccessOnNonClassTypeTestVtable {
        destroy: TorqueFieldAccessOnNonClassTypeTest::destroy,
        delete: |p0| unsafe {
            TorqueFieldAccessOnNonClassTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueFieldAccessOnNonClassTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUnusedImplicitTest {
    pub base: Test,
}

impl TorqueUnusedImplicitTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n    @export\n    macro Test1(implicit c: Smi)(a: Object): Object { return a; }\n    @export\n    macro Test2(b: Object): void { Test1(b);  }\n  ".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    macro Test1(implicit c: Smi)(_a: Object): Smi { return c; }\n    @export\n    macro Test2(b: Smi): void { Test1(b);  }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<99>(t_2.p(), rt::literal(b"undefined expression of type Smi: the implicit parameter 'c' is not defined when invoking Test1 at\0"));
                t_2.live()
            });
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    extern macro Test3(implicit c: Smi)(Object): Smi;\n    @export\n    macro Test4(b: Smi): void { Test3(b);  }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<141>(t_2.p(), rt::literal(b"unititialized implicit parameters can only be passed to Torque-defined macros: the implicit parameter 'c' is not defined when invoking Test3\0"));
                t_2.live()
            });
        }
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n    macro Test7<T: type>(implicit c: Smi)(o: T): Smi;\n    Test7<Smi>(implicit c: Smi)(o: Smi): Smi { return o; }\n    @export\n    macro Test8(b: Smi): void { Test7(b); }\n  ".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    macro Test6<T: type>(_o: T): T;\n    macro Test6<T: type>(implicit c: T)(_o: T): T {\n      return c;\n    }\n    macro Test7<T: type>(o: T): Smi;\n    Test7<Smi>(o: Smi): Smi { return Test6<Smi>(o); }\n    @export\n    macro Test8(b: Smi): void { Test7(b); }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<102>(t_2.p(), rt::literal(b"\nambiguous callable : \n  Test6(Smi)\ncandidates are:\n  Test6(Smi): Smi\n  Test6(implicit Smi)(Smi): Smi\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_UNUSED_IMPLICIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_unused_implicit_test_test_info() {
    *TORQUE_UNUSED_IMPLICIT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"UnusedImplicit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                966,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                966,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                966,
            ),
            UniquePtrTorqueUnusedImplicitTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueUnusedImplicitTest>,
                    UniquePtrTorqueUnusedImplicitTest,
                >(
                    TestFactoryImpl::<TorqueUnusedImplicitTest>::new_torque_unused_implicit_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueUnusedImplicitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_UNUSED_IMPLICIT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUnusedImplicitTestVtable {
    pub destroy: unsafe fn(*mut TorqueUnusedImplicitTest),
    pub delete: unsafe fn(*mut TorqueUnusedImplicitTest),
    pub set_up: unsafe fn(*mut TorqueUnusedImplicitTest),
    pub tear_down: unsafe fn(*mut TorqueUnusedImplicitTest),
    pub test_body: unsafe fn(*mut TorqueUnusedImplicitTest),
    pub setup: unsafe fn(*mut TorqueUnusedImplicitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_UNUSED_IMPLICIT_TEST_VTABLE: rt::Const<(rt::VTable<TorqueUnusedImplicitTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorqueUnusedImplicitTestVtable {
            destroy: TorqueUnusedImplicitTest::destroy,
            delete: |p0| unsafe {
                TorqueUnusedImplicitTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TorqueUnusedImplicitTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueImplicitTemplateParameterInferenceTest {
    pub base: Test,
}

impl TorqueImplicitTemplateParameterInferenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n    macro Foo(_x: Map): void {}\n    macro Foo(_x: Smi): void {}\n    macro GenericMacro<T: type>(implicit x: T)(): void {\n      Foo(x);\n    }\n    @export\n    macro Test1(implicit x: Smi)(): void { GenericMacro(); }\n    @export\n    macro Test2(implicit x: Map)(): void { GenericMacro();  }\n  ".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    // Wrap in namespace to avoid redeclaration error.\n    namespace foo {\n    macro Foo(implicit x: Map)(): void {}\n    }\n    macro Foo(implicit x: Smi)(): void {}\n    namespace foo{\n    @export\n    macro Test(implicit x: Smi)(): void { Foo(); }\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<19>(t_2.p(), rt::literal(b"ambiguous callable\0"));
                t_2.live()
            });
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    // Wrap in namespace to avoid redeclaration error.\n    namespace foo {\n    macro Foo(implicit x: Map)(): void {}\n    }\n    macro Foo(implicit x: Smi)(): void {}\n    namespace foo{\n    @export\n    macro Test(implicit x: Map)(): void { Foo(); }\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<19>(t_2.p(), rt::literal(b"ambiguous callable\0"));
                t_2.live()
            });
        }
    }
}

pub static TORQUE_IMPLICIT_TEMPLATE_PARAMETER_INFERENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_implicit_template_parameter_inference_test_test_info() {
    *TORQUE_IMPLICIT_TEMPLATE_PARAMETER_INFERENCE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImplicitTemplateParameterInference".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1015)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1015), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1015), UniquePtrTorqueImplicitTemplateParameterInferenceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueImplicitTemplateParameterInferenceTest>, UniquePtrTorqueImplicitTemplateParameterInferenceTest>(TestFactoryImpl::<TorqueImplicitTemplateParameterInferenceTest>::new_torque_implicit_template_parameter_inference_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueImplicitTemplateParameterInferenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_IMPLICIT_TEMPLATE_PARAMETER_INFERENCE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueImplicitTemplateParameterInferenceTestVtable {
    pub destroy: unsafe fn(*mut TorqueImplicitTemplateParameterInferenceTest),
    pub delete: unsafe fn(*mut TorqueImplicitTemplateParameterInferenceTest),
    pub set_up: unsafe fn(*mut TorqueImplicitTemplateParameterInferenceTest),
    pub tear_down: unsafe fn(*mut TorqueImplicitTemplateParameterInferenceTest),
    pub test_body: unsafe fn(*mut TorqueImplicitTemplateParameterInferenceTest),
    pub setup: unsafe fn(*mut TorqueImplicitTemplateParameterInferenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_IMPLICIT_TEMPLATE_PARAMETER_INFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueImplicitTemplateParameterInferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueImplicitTemplateParameterInferenceTestVtable {
        destroy: TorqueImplicitTemplateParameterInferenceTest::destroy,
        delete: |p0| unsafe {
            TorqueImplicitTemplateParameterInferenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueImplicitTemplateParameterInferenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueBuiltinReturnsNeverTest {
    pub base: Test,
}

impl TorqueBuiltinReturnsNeverTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"builtin Never(): never {}".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<59>(t_2.p(), rt::literal(b"control reaches end of builtin, expected return of a value\0"));
                t_2.live()
            });
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"builtin Never(): never { return 1; }".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<53>(t_2.p(), rt::literal(b"cannot return from a function with return type never\0"));
                t_2.live()
            });
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher>);
            *t.p() = string::with_s(c"\n    extern macro Throw(): never;\n    builtin Never(): never {\n      Throw();\n    }\n    builtin CallsNever(): Smi {\n      Never();\n      return 1;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_failing_compilation_string(t.live(), {
                has_substr::<40>(t_2.p(), rt::literal(b"statement after non-returning statement\0"));
                t_2.live()
            });
        }
        expect_successful_compilation(
            &mut rt::scoped(string::with_s(
                c"extern macro Throw(): never;builtin Never(): never { Throw(); }".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
        expect_successful_compilation(&mut rt::scoped(string::with_s(c"\n    extern macro Throw(): never;\n    builtin Never(implicit c: Context, a: int32)(): never {\n      if(a == 1) {\n        Throw();\n      } else {\n        Throw();\n      }\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>))).0);
    }
}

pub static TORQUE_BUILTIN_RETURNS_NEVER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_builtin_returns_never_test_test_info() {
    *TORQUE_BUILTIN_RETURNS_NEVER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Torque".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BuiltinReturnsNever".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1057,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1057,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1057,
            ),
            UniquePtrTorqueBuiltinReturnsNeverTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueBuiltinReturnsNeverTest>,
                    UniquePtrTorqueBuiltinReturnsNeverTest,
                >(
                    TestFactoryImpl::<TorqueBuiltinReturnsNeverTest>::new_torque_builtin_returns_never_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueBuiltinReturnsNeverTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_BUILTIN_RETURNS_NEVER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueBuiltinReturnsNeverTestVtable {
    pub destroy: unsafe fn(*mut TorqueBuiltinReturnsNeverTest),
    pub delete: unsafe fn(*mut TorqueBuiltinReturnsNeverTest),
    pub set_up: unsafe fn(*mut TorqueBuiltinReturnsNeverTest),
    pub tear_down: unsafe fn(*mut TorqueBuiltinReturnsNeverTest),
    pub test_body: unsafe fn(*mut TorqueBuiltinReturnsNeverTest),
    pub setup: unsafe fn(*mut TorqueBuiltinReturnsNeverTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_BUILTIN_RETURNS_NEVER_TEST_VTABLE: rt::Const<(rt::VTable<TorqueBuiltinReturnsNeverTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorqueBuiltinReturnsNeverTestVtable {
            destroy: TorqueBuiltinReturnsNeverTest::destroy,
            delete: |p0| unsafe {
                TorqueBuiltinReturnsNeverTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TorqueBuiltinReturnsNeverTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// The build configuration every layout JSON carries. The loader checks it
/// against TargetArchitecture, which under the test options resolves to
/// the host build's sizes.
pub unsafe fn test_config(ret: *mut string) {
    rt::object!(s = stringstream::construct());
    print_str(
        ostream::shl_i32(
            print_str(
                ostream::shl_i32(
                    print_str(
                        ostream::shl_i32(
                            print_str(
                                ostream::shl_i32(
                                    print_str(
                                        ostream::shl_i32(
                                            print_str(
                                                (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                                c"\"config\": {\"tagged_size\": ".as_ptr(),
                                            ),
                                            TAGGED_SIZE,
                                        ),
                                        c", \"pointer_size\": ".as_ptr(),
                                    ),
                                    SYSTEM_POINTER_SIZE,
                                ),
                                c", \"external_pointer_size\": ".as_ptr(),
                            ),
                            EXTERNAL_POINTER_SLOT_SIZE,
                        ),
                        c", \"cpp_heap_pointer_size\": ".as_ptr(),
                    ),
                    CPP_HEAP_POINTER_SLOT_SIZE,
                ),
                c", \"trusted_pointer_size\": ".as_ptr(),
            ),
            TRUSTED_POINTER_SIZE,
        ),
        c"}, ".as_ptr(),
    );
    stringstream::str(ret, s);
}

/// A class with its layout defined in C++, as the layout JSON and the
/// loader see it: two tagged fields a and b on top of the prelude's
/// HeapObject.
pub static TEST_LAYOUT_CLASS: rt::Const<*const i8> = rt::Const::new(
    c"\n  @cppObjectLayoutDefinition\n  extern class TestLayout extends HeapObject {\n    a: Smi;\n    b: Map;\n  }\n"
        .as_ptr(),
);

pub static TEST_LAYOUT_BODY_LESS_CLASS: rt::Const<*const i8> =
    rt::Const::new(c"\n  @cppObjectLayoutDefinition\n  extern class TestLayout extends HeapObject;\n".as_ptr());

/// The layout JSON record matching TEST_LAYOUT_CLASS, with the variations
/// the failure tests need.
pub unsafe fn test_layout_json(
    ret: *mut string,
    schema_version: i32,
    offset_b_delta: usize,
    type_b: *const i8,
    type_a: *const i8,
    type_override_a: *const i8,
) {
    // What TargetArchitecture::tagged_size() resolves to under the
    // force_32bit_output=false options every test here compiles with.
    let t = TAGGED_SIZE as usize;
    rt::object!(s = stringstream::construct());
    {
        rt::temp!(t_2, string);
        print_str(print_str(print_str(print_str(ostream::shl_usize(print_str(ostream::shl_usize(print_str(print_str(ostream::shl_usize(print_str(ostream::shl_usize(print_str(ostream::shl_usize(print_str(print_str(print_str(print_str(print_string(print_str(ostream::shl_i32(print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"{\"schema_version\": ".as_ptr()), schema_version), c", ".as_ptr()), {
            test_config(t_2.p());
            t_2.live()
        }), c"\"classes\": [{".as_ptr()), c"\"cpp_name\": \"v8::internal::TestLayout\", ".as_ptr()), c"\"base\": \"v8::internal::HeapObject\", ".as_ptr()), c"\"base_size\": ".as_ptr()), t), c", \"size\": ".as_ptr()), 3 * t), c", \"alignment\": ".as_ptr()), t), c", \"fields\": [".as_ptr()), c"{\"cpp_name\": \"a_\", \"cpp_type\": \"TaggedMember<Object>\", \"offset\": ".as_ptr()), t), c", \"size\": ".as_ptr()), t), c", \"storage\": {\"kind\": \"tagged\", \"arg\": ".as_ptr()), c"{\"kind\": \"name\", \"name\": \"".as_ptr()), type_a), c"\"}}".as_ptr());
    }
    if !type_override_a.is_null() {
        print_str(
            print_str(
                print_str(
                    (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c", \"annotations\": [{\"name\": \"V8_TQ_TYPE\", \"arg\": \"".as_ptr(),
                ),
                type_override_a,
            ),
            c"\"}]".as_ptr(),
        );
    }
    print_str(
        print_str(
            print_str(
                print_str(
                    print_str(
                        ostream::shl_usize(
                            print_str(
                                ostream::shl_usize(
                                    print_str(
                                        print_str(
                                            (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                            c"}, ".as_ptr(),
                                        ),
                                        c"{\"cpp_name\": \"b_\", \"cpp_type\": \"TaggedMember<Object>\", \"offset\": "
                                            .as_ptr(),
                                    ),
                                    (2 * t).wrapping_add(offset_b_delta),
                                ),
                                c", \"size\": ".as_ptr(),
                            ),
                            t,
                        ),
                        c", \"storage\": {\"kind\": \"tagged\", \"arg\": ".as_ptr(),
                    ),
                    c"{\"kind\": \"name\", \"name\": \"".as_ptr(),
                ),
                type_b,
            ),
            c"\"}}}".as_ptr(),
        ),
        c"]}]}".as_ptr(),
    );
    stringstream::str(ret, s);
}

pub unsafe fn test_compile_torque_with_layout(
    ret: *mut TorqueCompilerResult,
    source: *mut string,
    layout_json: *const string,
    use_cpp_layouts: bool,
    positions: *const i8,
) {
    // Parallel test runners share TempDir; the test name keys the file.
    let mut path = rt::room!(string);
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        add_str_string(
            t_3.p(),
            {
                add_str_string(
                    t_2.p(),
                    {
                        temp_dir(t.p());
                        t.live()
                    },
                    c"/torque-unittest-layout-".as_ptr(),
                );
                t_2.live()
            },
            TestInfo::name(UnitTest::current_test_info(UnitTest::get_instance())),
        );
        add_str_string(&raw mut path, t_3.live(), c".json".as_ptr());
    }
    let _path = rt::guard(&raw mut path);
    {
        rt::object!(out = ofstream::construct_with_s_string(&raw const path, ios_base::OUT));
        print_string(out as *mut ostream, layout_json);
    }
    rt::object!(options = TorqueCompilerOptions::construct());
    string::assign_str_2(&raw mut (*options).output_directory, rt::EMPTY.as_ptr());
    (*options).collect_language_server_data = false;
    (*options).force_assert_statements = false;
    string::assign_str_2(&raw mut (*options).v8_root, c".".as_ptr());
    string::assign_str_str_2(&raw mut (*options).layout_json_path, &raw const path);
    (*options).use_cpp_layouts = use_cpp_layouts;
    if !positions.is_null() {
        let mut positions_path = rt::room!(string);
        add_copy_copy_str(&raw mut positions_path, &raw const path, c"-positions.json".as_ptr());
        let _positions_path = rt::guard(&raw mut positions_path);
        rt::object!(out = ofstream::construct_with_s_string(&raw const positions_path, ios_base::OUT));
        print_str(out as *mut ostream, positions);
        string::assign_str_str_2(&raw mut (*options).layout_positions_path, &raw const positions_path);
    }
    {
        rt::temp!(t, string);
        add_str_copy(t.p(), *TEST_TORQUE_PRELUDE.p(), source);
        string::assign_move(source, t.live());
    }
    {
        rt::temp!(t, TorqueCompilerOptions);
        TorqueCompilerOptions::construct_copy(t.p(), options);
        compile_torque(ret, source, t.live());
    }
}

pub unsafe fn expect_successful_layout_compilation(
    source: *const string,
    layout_json: *const string,
    use_cpp_layouts: bool,
) {
    rt::object!(
        TorqueCompilerResult,
        result = test_compile_torque_with_layout(
            &mut rt::scoped(string::new_copy(source)).0,
            layout_json,
            use_cpp_layouts,
            std::ptr::null::<i8>()
        )
    );
    rt::scoped!(vector<string, allocator<string>>, messages = vector::<string, allocator<string>>::new());
    for message in rt::each(
        vector::<TorqueMessage, allocator<TorqueMessage>>::begin_mut(&raw mut (*result).messages).__i,
        vector::<TorqueMessage, allocator<TorqueMessage>>::end_mut(&raw mut (*result).messages).__i,
    ) {
        vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
            &raw mut messages,
            &raw const (*message).message,
        );
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_string(
            &raw mut gtest_ar,
            c"messages".as_ptr(),
            c"std::vector<std::string>{}".as_ptr(),
            &raw const messages,
            &rt::scoped(vector::<string, allocator<string>>::new()).0,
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
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    1194,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub unsafe fn expect_failing_layout_compilation(
    source: *const string,
    layout_json: *const string,
    use_cpp_layouts: bool,
    expected_substring: *const string,
) {
    rt::object!(
        TorqueCompilerResult,
        result = test_compile_torque_with_layout(
            &mut rt::scoped(string::new_copy(source)).0,
            layout_json,
            use_cpp_layouts,
            std::ptr::null::<i8>()
        )
    );
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(vector::<TorqueMessage, allocator<TorqueMessage>>::empty(
                    &raw const (*result).messages
                )),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::FatalFailure,
                    string_view::of(c"../../test/unittests/torque/torque-unittest.cc"),
                    1203,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"result.messages.empty()".as_ptr(),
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
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
            rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
            make_predicate_formatter_from_matcher::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                has_substr_string(t.p(), expected_substring);
                t.live()
            });
            PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                &raw mut gtest_ar,
                t_2.live(),
                c"result.messages.front().message".as_ptr(),
                &raw const (*vector::<TorqueMessage, allocator<TorqueMessage>>::front_mut(&raw mut (*result).messages))
                    .message,
            );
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
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    1204,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest {
    pub base: Test,
}

impl TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            *t.p() = string::with_s(*TEST_LAYOUT_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_successful_layout_compilation(
                t.live(),
                {
                    test_layout_json(t_2.p(), 1, 0, c"Map".as_ptr(), c"Smi".as_ptr(), std::ptr::null::<i8>());
                    t_2.live()
                },
                /* use_cpp_layouts= */ false,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_RECORD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_accepts_matching_record_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_RECORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"VerifierAcceptsMatchingRecord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1209,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1209,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1209,
            ),
            UniquePtrTorqueLayoutLoaderVerifierAcceptsMatchingRecordTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest>,
                    UniquePtrTorqueLayoutLoaderVerifierAcceptsMatchingRecordTest,
                >(TestFactoryImpl::<
                    TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest,
                >::new_torque_layout_loader_verifier_accepts_matching_record_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_RECORD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierAcceptsMatchingRecordTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest),
    pub setup:
        unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_RECORD_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderVerifierAcceptsMatchingRecordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderVerifierAcceptsMatchingRecordTestVtable {
        destroy: TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest {
    pub base: Test,
}

impl TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            *t.p() = string::with_s(*TEST_LAYOUT_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_failing_layout_compilation(
                t.live(),
                {
                    test_layout_json(
                        t_2.p(),
                        1,
                        /* offset_b_delta= */ 4,
                        c"Map".as_ptr(),
                        c"Smi".as_ptr(),
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    *t_3.p() = string::with_s(c"offset is".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_OFFSET_MISMATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_offset_mismatch_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_OFFSET_MISMATCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"VerifierRejectsOffsetMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1214,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1214,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1214,
            ),
            UniquePtrTorqueLayoutLoaderVerifierRejectsOffsetMismatchTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest>,
                    UniquePtrTorqueLayoutLoaderVerifierRejectsOffsetMismatchTest,
                >(TestFactoryImpl::<
                    TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest,
                >::new_torque_layout_loader_verifier_rejects_offset_mismatch_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_OFFSET_MISMATCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsOffsetMismatchTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest),
    pub setup:
        unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_OFFSET_MISMATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderVerifierRejectsOffsetMismatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsOffsetMismatchTestVtable {
        destroy: TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderSchemaVersionMismatchAbortsTest {
    pub base: Test,
}

impl TorqueLayoutLoaderSchemaVersionMismatchAbortsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            *t.p() = string::with_s(*TEST_LAYOUT_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_failing_layout_compilation(
                t.live(),
                {
                    test_layout_json(t_2.p(), 99, 0, c"Map".as_ptr(), c"Smi".as_ptr(), std::ptr::null::<i8>());
                    t_2.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    *t_3.p() = string::with_s(c"unsupported schema version".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_SCHEMA_VERSION_MISMATCH_ABORTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_schema_version_mismatch_aborts_test_test_info() {
    *TORQUE_LAYOUT_LOADER_SCHEMA_VERSION_MISMATCH_ABORTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SchemaVersionMismatchAborts".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1220)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1220), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1220), UniquePtrTorqueLayoutLoaderSchemaVersionMismatchAbortsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderSchemaVersionMismatchAbortsTest>, UniquePtrTorqueLayoutLoaderSchemaVersionMismatchAbortsTest>(TestFactoryImpl::<TorqueLayoutLoaderSchemaVersionMismatchAbortsTest>::new_torque_layout_loader_schema_version_mismatch_aborts_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderSchemaVersionMismatchAbortsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_SCHEMA_VERSION_MISMATCH_ABORTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderSchemaVersionMismatchAbortsTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderSchemaVersionMismatchAbortsTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderSchemaVersionMismatchAbortsTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderSchemaVersionMismatchAbortsTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderSchemaVersionMismatchAbortsTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderSchemaVersionMismatchAbortsTest),
    pub setup: unsafe fn(*mut TorqueLayoutLoaderSchemaVersionMismatchAbortsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_SCHEMA_VERSION_MISMATCH_ABORTS_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderSchemaVersionMismatchAbortsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderSchemaVersionMismatchAbortsTestVtable {
        destroy: TorqueLayoutLoaderSchemaVersionMismatchAbortsTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderSchemaVersionMismatchAbortsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderSchemaVersionMismatchAbortsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest {
    pub base: Test,
}

impl TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest {
    pub unsafe fn test_body(this: *mut Self) {
        // A layout JSON generated for another configuration describes offsets
        // this Torque run does not target. While the .tq field blocks exist a
        // mismatch also shows up as a field mismatch; once they are gone this
        // check is all that catches a stale layout JSON.
        rt::object!(
            string,
            layout_json = test_layout_json(1, 0, c"Map".as_ptr(), c"Smi".as_ptr(), std::ptr::null::<i8>())
        );
        let mut tagged = rt::room!(string);
        {
            rt::temp!(t, string);
            add_str(&raw mut tagged, c"\"tagged_size\": ".as_ptr(), {
                to_string(t.p(), TAGGED_SIZE);
                t.live()
            });
        }
        let _tagged = rt::guard(&raw mut tagged);
        let pos = string::find(layout_json, &raw const tagged, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"pos".as_ptr(),
                c"std::string::npos".as_ptr(),
                &raw const pos,
                NPOS_STATIC.p(),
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
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            string::replace(layout_json, pos, string::size(&raw const tagged), {
                add_str(t_2.p(), c"\"tagged_size\": ".as_ptr(), {
                    to_string(t.p(), TAGGED_SIZE * 2);
                    t.live()
                });
                t_2.live()
            });
        }
        expect_failing_layout_compilation(
            &rt::scoped(string::with_s(*TEST_LAYOUT_CLASS.p(), rt::zeroed!(allocator<i8>))).0,
            layout_json,
            /* use_cpp_layouts= */ false,
            &rt::scoped(string::with_s(
                c"does not match this build configuration".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_A_MISMATCHED_BUILD_CONFIGURATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_a_mismatched_build_configuration_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_A_MISMATCHED_BUILD_CONFIGURATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RejectsAMismatchedBuildConfiguration".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1226)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1226), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1226), UniquePtrTorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest>, UniquePtrTorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest>::new_torque_layout_loader_rejects_a_mismatched_build_configuration_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_A_MISMATCHED_BUILD_CONFIGURATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_A_MISMATCHED_BUILD_CONFIGURATION_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTestVtable {
        destroy: TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest {
    pub base: Test,
}

impl TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            string,
            layout_json = test_layout_json(1, 0, c"Map".as_ptr(), c"Smi".as_ptr(), std::ptr::null::<i8>())
        );
        let start = string::find_str(layout_json, c"\"config\": {".as_ptr(), 0);
        let end = string::find_str(layout_json, c"\"classes\"".as_ptr(), 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"std::string::npos".as_ptr(),
                &raw const start,
                NPOS_STATIC.p(),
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
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_usize_usize(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"end".as_ptr(),
                &raw const start,
                &raw const end,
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
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1247,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        string::erase_usize(layout_json, start, end.wrapping_sub(start));
        expect_failing_layout_compilation(
            &rt::scoped(string::with_s(*TEST_LAYOUT_CLASS.p(), rt::zeroed!(allocator<i8>))).0,
            layout_json,
            /* use_cpp_layouts= */ false,
            &rt::scoped(string::with_s(c"missing key \"config\"".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_A_LAYOUT_JSON_WITHOUT_A_CONFIG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_a_layout_json_without_a_config_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_A_LAYOUT_JSON_WITHOUT_A_CONFIG_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RejectsALayoutJsonWithoutAConfig".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1242)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1242), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1242), UniquePtrTorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest>, UniquePtrTorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest>::new_torque_layout_loader_rejects_a_layout_json_without_a_config_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_A_LAYOUT_JSON_WITHOUT_A_CONFIG_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest),
    pub setup:
        unsafe fn(*mut TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_A_LAYOUT_JSON_WITHOUT_A_CONFIG_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTestVtable {
        destroy: TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest {
    pub base: Test,
}

impl TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // No TestLayout class in the source at all; the record is unconsumed.
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            expect_successful_layout_compilation(
                t.live(),
                {
                    test_layout_json(t_2.p(), 1, 0, c"Map".as_ptr(), c"Smi".as_ptr(), std::ptr::null::<i8>());
                    t_2.live()
                },
                /* use_cpp_layouts= */ false,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_RECORDS_WITHOUT_CONSUMER_ARE_SKIPPED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_records_without_consumer_are_skipped_test_test_info() {
    *TORQUE_LAYOUT_LOADER_RECORDS_WITHOUT_CONSUMER_ARE_SKIPPED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RecordsWithoutConsumerAreSkipped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1254,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1254,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1254,
            ),
            UniquePtrTorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest>,
                    UniquePtrTorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest,
                >(TestFactoryImpl::<
                    TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest,
                >::new_torque_layout_loader_records_without_consumer_are_skipped_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_RECORDS_WITHOUT_CONSUMER_ARE_SKIPPED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest),
    pub setup:
        unsafe fn(*mut TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_RECORDS_WITHOUT_CONSUMER_ARE_SKIPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTestVtable {
        destroy: TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterImportsBodyLessClassTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterImportsBodyLessClassTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Import builds the fields from the record; the verifier then
        // cross-checks the computed layout against the same record.
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            *t.p() = string::with_s(*TEST_LAYOUT_BODY_LESS_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_successful_layout_compilation(
                t.live(),
                {
                    test_layout_json(t_2.p(), 1, 0, c"Map".as_ptr(), c"Smi".as_ptr(), std::ptr::null::<i8>());
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_IMPORTS_BODY_LESS_CLASS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_imports_body_less_class_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_IMPORTS_BODY_LESS_CLASS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImporterImportsBodyLessClass".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1260)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1260), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1260), UniquePtrTorqueLayoutLoaderImporterImportsBodyLessClassTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImporterImportsBodyLessClassTest>, UniquePtrTorqueLayoutLoaderImporterImportsBodyLessClassTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterImportsBodyLessClassTest>::new_torque_layout_loader_importer_imports_body_less_class_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImporterImportsBodyLessClassTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_IMPORTS_BODY_LESS_CLASS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterImportsBodyLessClassTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterImportsBodyLessClassTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterImportsBodyLessClassTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterImportsBodyLessClassTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterImportsBodyLessClassTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterImportsBodyLessClassTest),
    pub setup: unsafe fn(*mut TorqueLayoutLoaderImporterImportsBodyLessClassTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_IMPORTS_BODY_LESS_CLASS_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterImportsBodyLessClassTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterImportsBodyLessClassTestVtable {
        destroy: TorqueLayoutLoaderImporterImportsBodyLessClassTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterImportsBodyLessClassTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterImportsBodyLessClassTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            *t.p() = string::with_s(*TEST_LAYOUT_BODY_LESS_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_failing_layout_compilation(
                t.live(),
                {
                    add_str_string(
                        t_4.p(),
                        {
                            add_str(t_2.p(), c"{\"schema_version\": 1, ".as_ptr(), {
                                test_config(t_3.p());
                                t_3.live()
                            });
                            t_2.live()
                        },
                        c"\"classes\": []}".as_ptr(),
                    );
                    t_4.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_5.p() = string::with_s(c"has no layout record".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REQUIRES_RECORD_FOR_BODY_LESS_CLASS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_requires_record_for_body_less_class_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REQUIRES_RECORD_FOR_BODY_LESS_CLASS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ImporterRequiresRecordForBodyLessClass".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1267,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1267,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1267,
            ),
            UniquePtrTorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest>,
                        UniquePtrTorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest,
                    >(TestFactoryImpl::<
                        TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest,
                    >::new_torque_layout_loader_importer_requires_record_for_body_less_class_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REQUIRES_RECORD_FOR_BODY_LESS_CLASS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REQUIRES_RECORD_FOR_BODY_LESS_CLASS_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTestVtable {
        destroy: TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            *t.p() = string::with_s(*TEST_LAYOUT_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_successful_layout_compilation(
                t.live(),
                {
                    test_layout_json(t_2.p(), 1, 0, c"Map".as_ptr(), c"Smi".as_ptr(), std::ptr::null::<i8>());
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_TQ_FIELD_BLOCK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_replaces_matching_tq_field_block_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_TQ_FIELD_BLOCK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImporterReplacesMatchingTqFieldBlock".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1274)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1274), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1274), UniquePtrTorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest>, UniquePtrTorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest>::new_torque_layout_loader_importer_replaces_matching_tq_field_block_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_TQ_FIELD_BLOCK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_TQ_FIELD_BLOCK_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTestVtable {
        destroy: TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest {
    pub base: Test,
}

impl TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest {
    pub unsafe fn test_body(this: *mut Self) {
        // A class template in the layout JSON maps to the base class of its
        // instantiations, since Torque has no generic class types.
        let source: *const i8 = c"\n    extern class CppGCManagedBase extends HeapObject;\n    @cppObjectLayoutDefinition\n    extern class TestLayout extends HeapObject {\n      a: Smi;\n      b: CppGCManagedBase;\n    }\n  ".as_ptr();
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            *t.p() = string::with_s(source, rt::zeroed!(allocator<i8>));
            expect_successful_layout_compilation(
                t.live(),
                {
                    test_layout_json(
                        t_2.p(),
                        1,
                        0,
                        /* type_b= */ c"CppGCManaged".as_ptr(),
                        c"Smi".as_ptr(),
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_CLASS_TEMPLATE_ARGUMENT_IS_TYPED_BY_ITS_BASE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_class_template_argument_is_typed_by_its_base_test_test_info() {
    *TORQUE_LAYOUT_LOADER_CLASS_TEMPLATE_ARGUMENT_IS_TYPED_BY_ITS_BASE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ClassTemplateArgumentIsTypedByItsBase".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1279)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1279), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1279), UniquePtrTorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest>, UniquePtrTorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest>(TestFactoryImpl::<TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest>::new_torque_layout_loader_class_template_argument_is_typed_by_its_base_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_CLASS_TEMPLATE_ARGUMENT_IS_TYPED_BY_ITS_BASE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_CLASS_TEMPLATE_ARGUMENT_IS_TYPED_BY_ITS_BASE_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTestVtable {
        destroy: TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The record has b: Smi, the .tq field block b: Map. The strict
        // comparison must fail rather than silently replace the block.
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            *t.p() = string::with_s(*TEST_LAYOUT_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_failing_layout_compilation(
                t.live(),
                {
                    test_layout_json(
                        t_2.p(),
                        1,
                        0,
                        /* type_b= */ c"Smi".as_ptr(),
                        c"Smi".as_ptr(),
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_3.p() = string::with_s(c"differs from C++ field".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MISMATCHED_TQ_FIELD_BLOCK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_rejects_mismatched_tq_field_block_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MISMATCHED_TQ_FIELD_BLOCK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImporterRejectsMismatchedTqFieldBlock".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1295)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1295), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1295), UniquePtrTorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest>, UniquePtrTorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest>::new_torque_layout_loader_importer_rejects_mismatched_tq_field_block_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MISMATCHED_TQ_FIELD_BLOCK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MISMATCHED_TQ_FIELD_BLOCK_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTestVtable {
        destroy: TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Both fields differ; the comparison reports each one instead of
        // stopping at the first.
        rt::local!(result, TorqueCompilerResult);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            *t.p() = string::with_s(*TEST_LAYOUT_CLASS.p(), rt::zeroed!(allocator<i8>));
            test_compile_torque_with_layout(
                result,
                t.live(),
                {
                    test_layout_json(
                        t_2.p(),
                        1,
                        /* offset_b_delta= */ 0,
                        /* type_b= */ c"Smi".as_ptr(),
                        /* type_a= */ c"HeapObject".as_ptr(),
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                std::ptr::null::<i8>(),
            );
        }
        let _result = rt::guard(result);
        rt::scoped!(vector<string, allocator<string>>, mismatches = vector::<string, allocator<string>>::new());
        for message in rt::each(
            vector::<TorqueMessage, allocator<TorqueMessage>>::begin_mut(&raw mut (*result).messages).__i,
            vector::<TorqueMessage, allocator<TorqueMessage>>::end_mut(&raw mut (*result).messages).__i,
        ) {
            if string::find_str(&raw const (*message).message, c"differs from C++ field".as_ptr(), 0) != usize::MAX {
                vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                    &raw mut mismatches,
                    &raw const (*message).message,
                );
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"mismatches.size()".as_ptr(),
                c"2u".as_ptr(),
                &vector::<string, allocator<string>>::size(&raw const mismatches),
                &2,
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
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1317,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<7>(t.p(), rt::literal(b"a: Smi\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"mismatches[0]".as_ptr(),
                    vector::<string, allocator<string>>::index_mut(&raw mut mismatches, 0),
                );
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
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<14>(t.p(), rt::literal(b"a: HeapObject\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"mismatches[0]".as_ptr(),
                    vector::<string, allocator<string>>::index_mut(&raw mut mismatches, 0),
                );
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
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1319,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<7>(t.p(), rt::literal(b"b: Map\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"mismatches[1]".as_ptr(),
                    vector::<string, allocator<string>>::index_mut(&raw mut mismatches, 1),
                );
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
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1320,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<7>(t.p(), rt::literal(b"b: Smi\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"mismatches[1]".as_ptr(),
                    vector::<string, allocator<string>>::index_mut(&raw mut mismatches, 1),
                );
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
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REPORTS_EVERY_MISMATCHED_FIELD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_reports_every_mismatched_field_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REPORTS_EVERY_MISMATCHED_FIELD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImporterReportsEveryMismatchedField".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1303)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1303), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1303), UniquePtrTorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest>, UniquePtrTorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest>::new_torque_layout_loader_importer_reports_every_mismatched_field_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REPORTS_EVERY_MISMATCHED_FIELD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest),
    pub setup:
        unsafe fn(*mut TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REPORTS_EVERY_MISMATCHED_FIELD_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTestVtable {
        destroy: TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// The tail exercises the flexible-array path of the verifier and the
/// importer; the length field indexes it.
pub static TEST_LAYOUT_TAIL_CLASS: rt::Const<*const i8> = rt::Const::new(c"\n  @cppObjectLayoutDefinition\n  extern class TestBlob extends HeapObject {\n    const length: Smi;\n    bytes[length]: uint8;\n  }\n".as_ptr());

pub static TEST_LAYOUT_TAIL_BODY_LESS_CLASS: rt::Const<*const i8> =
    rt::Const::new(c"\n  @cppObjectLayoutDefinition\n  extern class TestBlob extends HeapObject;\n".as_ptr());

pub unsafe fn test_tail_json(ret: *mut string, length_field: *const i8, no_tail: bool) {
    let t = TAGGED_SIZE as usize;
    rt::object!(s = stringstream::construct());
    {
        rt::temp!(t_2, string);
        print_str(print_str(print_str(print_str(ostream::shl_usize(print_str(print_str(print_str(print_str(print_str(print_str(ostream::shl_usize(print_str(ostream::shl_usize(print_str(print_str(ostream::shl_usize(print_str(ostream::shl_usize(print_str(ostream::shl_usize(print_str(print_str(print_str(print_str(print_string(print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"{\"schema_version\": 1, ".as_ptr()), {
            test_config(t_2.p());
            t_2.live()
        }), c"\"classes\": [{".as_ptr()), c"\"cpp_name\": \"v8::internal::TestBlob\", ".as_ptr()), c"\"base\": \"v8::internal::HeapObject\", ".as_ptr()), c"\"base_size\": ".as_ptr()), t), c", \"size\": ".as_ptr()), 2 * t), c", \"alignment\": ".as_ptr()), t), c", \"fields\": [".as_ptr()), c"{\"cpp_name\": \"length_\", \"cpp_type\": \"TaggedMember<Smi>\", \"offset\": ".as_ptr()), t), c", \"size\": ".as_ptr()), t), c", \"storage\": {\"kind\": \"tagged\", \"arg\": ".as_ptr()), c"{\"kind\": \"name\", \"name\": \"Smi\"}}, ".as_ptr()), c"\"annotations\": [{\"name\": \"V8_TQ_CONST\"}]}], ".as_ptr()), c"\"tail\": {\"cpp_name\": \"flexible_array_member_data_\", ".as_ptr()), c"\"cpp_element_type\": \"uint8_t\", ".as_ptr()), c"\"offset\": ".as_ptr()), 2 * t), c", \"element_size\": 1, ".as_ptr()), c"\"element_storage\": {\"kind\": \"int\", \"width\": 1, \"signed\": false}, ".as_ptr()), c"\"annotations\": [{\"name\": \"V8_TQ_NAME\", \"arg\": \"bytes\"}]}, ".as_ptr()), c"\"annotations\": [".as_ptr());
    }
    if !length_field.is_null() {
        print_str(
            print_str(
                print_str(
                    (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"{\"name\": \"V8_TQ_TAIL_LENGTH\", \"arg\": \"".as_ptr(),
                ),
                length_field,
            ),
            c"\"}".as_ptr(),
        );
    }
    if no_tail {
        if !length_field.is_null() {
            print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c", ".as_ptr());
        }
        print_str(
            (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"{\"name\": \"V8_TQ_NO_TAIL\"}".as_ptr(),
        );
    }
    print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"]}]}".as_ptr());
    stringstream::str(ret, s);
}

/// A named-constant array extent cannot be folded into a static class
/// size; the record carries both the numeric extent and the Torque
/// constant name.
pub static TEST_LAYOUT_NAMED_EXTENT_CLASS: rt::Const<*const i8> = rt::Const::new(c"\n  const kTestExtent: constexpr int31 generates '2';\n  @cppObjectLayoutDefinition\n  extern class TestExtent extends HeapObject {\n    a[kTestExtent]: Smi;\n  }\n".as_ptr());

pub unsafe fn test_named_extent_json(ret: *mut string) {
    let t = TAGGED_SIZE as usize;
    rt::object!(s = stringstream::construct());
    {
        rt::temp!(t_2, string);
        print_str(print_str(print_str(print_str(ostream::shl_usize(print_str(ostream::shl_usize(print_str(print_str(ostream::shl_usize(print_str(ostream::shl_usize(print_str(ostream::shl_usize(print_str(print_str(print_str(print_str(print_string(print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"{\"schema_version\": 1, ".as_ptr()), {
            test_config(t_2.p());
            t_2.live()
        }), c"\"classes\": [{".as_ptr()), c"\"cpp_name\": \"v8::internal::TestExtent\", ".as_ptr()), c"\"base\": \"v8::internal::HeapObject\", ".as_ptr()), c"\"base_size\": ".as_ptr()), t), c", \"size\": ".as_ptr()), 3 * t), c", \"alignment\": ".as_ptr()), t), c", \"fields\": [".as_ptr()), c"{\"cpp_name\": \"a_\", \"cpp_type\": \"TaggedMember<Object>\", \"offset\": ".as_ptr()), t), c", \"size\": ".as_ptr()), 2 * t), c", \"storage\": {\"kind\": \"tagged\", \"arg\": ".as_ptr()), c"{\"kind\": \"name\", \"name\": \"Smi\"}}, \"array_extent\": 2, ".as_ptr()), c"\"annotations\": [{\"name\": \"V8_TQ_EXTENT_NAME\", ".as_ptr()), c"\"arg\": \"kTestExtent\"}]}]}]}".as_ptr());
    }
    stringstream::str(ret, s);
}

/// TEST_LAYOUT_CLASS with field a declared as the override target.
pub static TEST_LAYOUT_OVERRIDE_CLASS: rt::Const<*const i8> = rt::Const::new(c"\n  @cppObjectLayoutDefinition\n  extern class TestLayout extends HeapObject {\n    a: SmiTagged<uint31>;\n    b: Map;\n  }\n".as_ptr());

/// One scalar field on top of HeapObject. The storage record is the
/// only input the Torque type is derived from, so declaring the class
/// with the expected type turns the strict comparison into an assertion
/// on the derivation.
pub unsafe fn test_scalar_class(ret: *mut string, field: *const string) {
    // "T" names a field called value of type T; "n: T" names it n.
    let mut spelled = rt::room!(string);
    if string::find_2(field, b':' as i8, 0) == usize::MAX {
        add_str_copy(&raw mut spelled, c"value: ".as_ptr(), field);
    } else {
        spelled = string::new_copy(field);
    }
    let _spelled = rt::guard(&raw mut spelled);
    {
        rt::temp!(t, string);
        add_str_copy(
            t.p(),
            c"@cppObjectLayoutDefinition\nextern class TestScalar extends HeapObject {\n  ".as_ptr(),
            &raw const spelled,
        );
        add_str_string(ret, t.live(), c";\n}\n".as_ptr());
    }
}

pub unsafe fn test_scalar_json(ret: *mut string, storage: *const string, size: usize, annotations: *const i8) {
    let t = TAGGED_SIZE as usize;
    rt::object!(s = stringstream::construct());
    {
        rt::temp!(t_2, string);
        print_string(
            print_str(
                ostream::shl_usize(
                    print_str(
                        ostream::shl_usize(
                            print_str(
                                print_str(
                                    ostream::shl_usize(
                                        print_str(
                                            ostream::shl_usize(
                                                print_str(
                                                    ostream::shl_usize(
                                                        print_str(
                                                            print_str(
                                                                print_str(
                                                                    print_str(
                                                                        print_string(
                                                                            print_str(
                                                                                (s as *mut u8).add(offset_of!(
                                                                                    stringstream,
                                                                                    vptr_16
                                                                                ))
                                                                                    as *mut ostream,
                                                                                c"{\"schema_version\": 1, ".as_ptr(),
                                                                            ),
                                                                            {
                                                                                test_config(t_2.p());
                                                                                t_2.live()
                                                                            },
                                                                        ),
                                                                        c"\"classes\": [{".as_ptr(),
                                                                    ),
                                                                    c"\"cpp_name\": \"v8::internal::TestScalar\", "
                                                                        .as_ptr(),
                                                                ),
                                                                c"\"base\": \"v8::internal::HeapObject\", ".as_ptr(),
                                                            ),
                                                            c"\"base_size\": ".as_ptr(),
                                                        ),
                                                        t,
                                                    ),
                                                    c", \"size\": ".as_ptr(),
                                                ),
                                                t.wrapping_add(size),
                                            ),
                                            c", \"alignment\": ".as_ptr(),
                                        ),
                                        t,
                                    ),
                                    c", \"fields\": [".as_ptr(),
                                ),
                                c"{\"cpp_name\": \"value_\", \"offset\": ".as_ptr(),
                            ),
                            t,
                        ),
                        c", \"size\": ".as_ptr(),
                    ),
                    size,
                ),
                c", \"storage\": ".as_ptr(),
            ),
            storage,
        );
    }
    if !annotations.is_null() {
        print_str(
            print_str(
                (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c", \"annotations\": ".as_ptr(),
            ),
            annotations,
        );
    }
    print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"}]}]}".as_ptr());
    stringstream::str(ret, s);
}

/// A "bitfield" storage named Test::BitFields; by default one bit followed by a
/// three-bit field.
pub unsafe fn test_bit_field_storage(ret: *mut string, bits: *const string) {
    {
        rt::temp!(t, string);
        add_str_copy(
            t.p(),
            c"{\"kind\": \"bitfield\", \"name\": \"Test::BitFields\", \"width\": 1, \"bits\": [".as_ptr(),
            bits,
        );
        add_str_string(ret, t.live(), c"]}".as_ptr());
    }
}

/// The positions JSON for TEST_LAYOUT_CLASS and its variants.
pub static TEST_LAYOUT_POSITIONS: rt::Const<*const i8> = rt::Const::new(c"{\"schema_version\": 1,\n  \"classes\": [{\"cpp_name\": \"v8::internal::TestLayout\",\n    \"position\": \"src/objects/test-layout.h:10:1\",\n    \"members\": {\"a_\": \"src/objects/test-layout.h:11:3\",\n                \"b_\": \"src/objects/test-layout.h:12:3\"}}]}".as_ptr());

/// The same layout, with the class omitting its tail (V8_TQ_NO_TAIL)
/// instead of indexing it: only the fixed header becomes Torque fields.
pub unsafe fn test_no_tail_json(ret: *mut string, also_index_the_tail: bool) {
    test_tail_json(
        ret,
        if also_index_the_tail { c"length".as_ptr() } else { std::ptr::null::<i8>() },
        /* no_tail= */ true,
    );
}

pub static TEST_LAYOUT_NO_TAIL_CLASS: rt::Const<*const i8> = rt::Const::new(
    c"\n  @cppObjectLayoutDefinition\n  extern class TestBlob extends HeapObject {\n    const length: Smi;\n  }\n"
        .as_ptr(),
);

/// Tail lengths can be expressions over preceding fields.
pub static TEST_LAYOUT_EXPRESSION_TAIL_CLASS: rt::Const<*const i8> = rt::Const::new(c"\n  @cppObjectLayoutDefinition\n  extern class TestBlob extends HeapObject {\n    const length: Smi;\n    bytes[Convert<intptr>(length) * 2]: uint8;\n  }\n".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            *t.p() = string::with_s(*TEST_LAYOUT_EXPRESSION_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_successful_layout_compilation(
                t.live(),
                {
                    test_tail_json(t_2.p(), c"Convert<intptr>(length) * 2".as_ptr(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTS_A_TAIL_WITH_AN_EXPRESSION_LENGTH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_imports_a_tail_with_an_expression_length_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTS_A_TAIL_WITH_AN_EXPRESSION_LENGTH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImportsATailWithAnExpressionLength".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1481)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1481), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1481), UniquePtrTorqueLayoutLoaderImportsATailWithAnExpressionLengthTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest>, UniquePtrTorqueLayoutLoaderImportsATailWithAnExpressionLengthTest>(TestFactoryImpl::<TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest>::new_torque_layout_loader_imports_a_tail_with_an_expression_length_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_IMPORTS_A_TAIL_WITH_AN_EXPRESSION_LENGTH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImportsATailWithAnExpressionLengthTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest),
    pub setup:
        unsafe fn(*mut TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTS_A_TAIL_WITH_AN_EXPRESSION_LENGTH_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImportsATailWithAnExpressionLengthTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImportsATailWithAnExpressionLengthTestVtable {
        destroy: TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            *t.p() = string::with_s(*TEST_LAYOUT_TAIL_BODY_LESS_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_successful_layout_compilation(
                t.live(),
                {
                    test_tail_json(t_2.p(), c"Convert<intptr>(length) * 2".as_ptr(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTS_A_BODY_LESS_TAIL_WITH_AN_EXPRESSION_LENGTH_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_imports_a_body_less_tail_with_an_expression_length_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTS_A_BODY_LESS_TAIL_WITH_AN_EXPRESSION_LENGTH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImportsABodyLessTailWithAnExpressionLength".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1487)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1487), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1487), UniquePtrTorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest>, UniquePtrTorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest>(TestFactoryImpl::<TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest>::new_torque_layout_loader_imports_a_body_less_tail_with_an_expression_length_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(TORQUE_LAYOUT_LOADER_IMPORTS_A_BODY_LESS_TAIL_WITH_AN_EXPRESSION_LENGTH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTS_A_BODY_LESS_TAIL_WITH_AN_EXPRESSION_LENGTH_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTestVtable {
        destroy: TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest {
    pub base: Test,
}

impl TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest {
    pub unsafe fn test_body(this: *mut Self) {
        // A compound extent must compare on its structure. Mapping every
        // unsupported expression to one placeholder would let these two match.
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            *t.p() = string::with_s(*TEST_LAYOUT_EXPRESSION_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_failing_layout_compilation(
                t.live(),
                {
                    test_tail_json(t_2.p(), c"Convert<intptr>(length) * 4".as_ptr(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_3.p() = string::with_s(c"(Convert<intptr>(length) * 4)".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_A_COMPLEX_EXTENT_THAT_DIFFERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_a_complex_extent_that_differs_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_A_COMPLEX_EXTENT_THAT_DIFFERS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RejectsAComplexExtentThatDiffers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1493,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1493,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1493,
            ),
            UniquePtrTorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest>,
                    UniquePtrTorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest,
                >(TestFactoryImpl::<
                    TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest,
                >::new_torque_layout_loader_rejects_a_complex_extent_that_differs_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_A_COMPLEX_EXTENT_THAT_DIFFERS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest),
    pub setup:
        unsafe fn(*mut TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_A_COMPLEX_EXTENT_THAT_DIFFERS_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTestVtable {
        destroy: TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest {
    pub base: Test,
}

impl TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            *t.p() = string::with_s(*TEST_LAYOUT_EXPRESSION_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_failing_layout_compilation(
                t.live(),
                {
                    test_tail_json(t_2.p(), c"Convert<intptr>(length) * 4".as_ptr(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    *t_3.p() = string::with_s(
                        c"Torque uses a different index expression".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_A_COMPLEX_EXTENT_THAT_DIFFERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_a_complex_extent_that_differs_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_A_COMPLEX_EXTENT_THAT_DIFFERS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"VerifierRejectsAComplexExtentThatDiffers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1502,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1502,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1502,
            ),
            UniquePtrTorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest>,
                        UniquePtrTorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest,
                    >(TestFactoryImpl::<
                        TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest,
                    >::new_torque_layout_loader_verifier_rejects_a_complex_extent_that_differs_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_A_COMPLEX_EXTENT_THAT_DIFFERS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_A_COMPLEX_EXTENT_THAT_DIFFERS_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTestVtable {
        destroy: TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsAMalformedTailLengthTest {
    pub base: Test,
}

impl TorqueLayoutLoaderRejectsAMalformedTailLengthTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            *t.p() = string::with_s(*TEST_LAYOUT_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_failing_layout_compilation(
                t.live(),
                {
                    test_tail_json(t_2.p(), c"length +".as_ptr(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_3.p() = string::with_s(c"unexpected end of input".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_A_MALFORMED_TAIL_LENGTH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_a_malformed_tail_length_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_A_MALFORMED_TAIL_LENGTH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RejectsAMalformedTailLength".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1509)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1509), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1509), UniquePtrTorqueLayoutLoaderRejectsAMalformedTailLengthTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderRejectsAMalformedTailLengthTest>, UniquePtrTorqueLayoutLoaderRejectsAMalformedTailLengthTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsAMalformedTailLengthTest>::new_torque_layout_loader_rejects_a_malformed_tail_length_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderRejectsAMalformedTailLengthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_A_MALFORMED_TAIL_LENGTH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsAMalformedTailLengthTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderRejectsAMalformedTailLengthTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderRejectsAMalformedTailLengthTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderRejectsAMalformedTailLengthTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderRejectsAMalformedTailLengthTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderRejectsAMalformedTailLengthTest),
    pub setup: unsafe fn(*mut TorqueLayoutLoaderRejectsAMalformedTailLengthTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_A_MALFORMED_TAIL_LENGTH_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderRejectsAMalformedTailLengthTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderRejectsAMalformedTailLengthTestVtable {
        destroy: TorqueLayoutLoaderRejectsAMalformedTailLengthTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderRejectsAMalformedTailLengthTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderRejectsAMalformedTailLengthTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest {
    pub unsafe fn test_body(this: *mut Self) {
        // V8_TQ_NO_TAIL: the C++ class has a flexible array member Torque
        // does not model, so the fields stop at the fixed header.
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            *t.p() = string::with_s(*TEST_LAYOUT_NO_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_successful_layout_compilation(
                t.live(),
                {
                    test_no_tail_json(t_2.p(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTS_FIXED_HEADER_WITH_NO_TAIL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_imports_fixed_header_with_no_tail_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTS_FIXED_HEADER_WITH_NO_TAIL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImportsFixedHeaderWithNoTail".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1515)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1515), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1515), UniquePtrTorqueLayoutLoaderImportsFixedHeaderWithNoTailTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest>, UniquePtrTorqueLayoutLoaderImportsFixedHeaderWithNoTailTest>(TestFactoryImpl::<TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest>::new_torque_layout_loader_imports_fixed_header_with_no_tail_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_IMPORTS_FIXED_HEADER_WITH_NO_TAIL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImportsFixedHeaderWithNoTailTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest),
    pub setup: unsafe fn(*mut TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTS_FIXED_HEADER_WITH_NO_TAIL_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImportsFixedHeaderWithNoTailTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImportsFixedHeaderWithNoTailTestVtable {
        destroy: TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest {
    pub base: Test,
}

impl TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            *t.p() = string::with_s(*TEST_LAYOUT_NO_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_failing_layout_compilation(
                t.live(),
                {
                    test_no_tail_json(t_2.p(), /* also_index_the_tail= */ true);
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_3.p() = string::with_s(
                        c"V8_TQ_TAIL_LENGTH and V8_TQ_NO_TAIL are exclusive".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_A_TAIL_THAT_IS_BOTH_INDEXED_AND_OMITTED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_a_tail_that_is_both_indexed_and_omitted_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_A_TAIL_THAT_IS_BOTH_INDEXED_AND_OMITTED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RejectsATailThatIsBothIndexedAndOmitted".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1522)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1522), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1522), UniquePtrTorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest>, UniquePtrTorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest>::new_torque_layout_loader_rejects_a_tail_that_is_both_indexed_and_omitted_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_A_TAIL_THAT_IS_BOTH_INDEXED_AND_OMITTED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_A_TAIL_THAT_IS_BOTH_INDEXED_AND_OMITTED_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTestVtable {
        destroy: TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest {
    pub base: Test,
}

impl TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The tail contributes no field, so a Torque class that does declare
        // one no longer matches the record.
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            *t.p() = string::with_s(*TEST_LAYOUT_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_failing_layout_compilation(
                t.live(),
                {
                    test_no_tail_json(t_2.p(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_3.p() = string::with_s(c".tq declares 2 field(s), C++ 1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_OMITTED_TAIL_STILL_REJECTS_AN_INDEXED_FIELD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_omitted_tail_still_rejects_an_indexed_field_test_test_info() {
    *TORQUE_LAYOUT_LOADER_OMITTED_TAIL_STILL_REJECTS_AN_INDEXED_FIELD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"OmittedTailStillRejectsAnIndexedField".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1529)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1529), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1529), UniquePtrTorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest>, UniquePtrTorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest>(TestFactoryImpl::<TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest>::new_torque_layout_loader_omitted_tail_still_rejects_an_indexed_field_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_OMITTED_TAIL_STILL_REJECTS_AN_INDEXED_FIELD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_OMITTED_TAIL_STILL_REJECTS_AN_INDEXED_FIELD_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTestVtable {
        destroy: TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierAcceptsTailedRecordTest {
    pub base: Test,
}

impl TorqueLayoutLoaderVerifierAcceptsTailedRecordTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            *t.p() = string::with_s(*TEST_LAYOUT_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_successful_layout_compilation(
                t.live(),
                {
                    test_tail_json(t_2.p(), c"length".as_ptr(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ false,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_TAILED_RECORD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_accepts_tailed_record_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_TAILED_RECORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VerifierAcceptsTailedRecord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1537)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1537), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1537), UniquePtrTorqueLayoutLoaderVerifierAcceptsTailedRecordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderVerifierAcceptsTailedRecordTest>, UniquePtrTorqueLayoutLoaderVerifierAcceptsTailedRecordTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierAcceptsTailedRecordTest>::new_torque_layout_loader_verifier_accepts_tailed_record_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderVerifierAcceptsTailedRecordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_TAILED_RECORD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierAcceptsTailedRecordTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsTailedRecordTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsTailedRecordTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsTailedRecordTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsTailedRecordTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsTailedRecordTest),
    pub setup: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsTailedRecordTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_TAILED_RECORD_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderVerifierAcceptsTailedRecordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderVerifierAcceptsTailedRecordTestVtable {
        destroy: TorqueLayoutLoaderVerifierAcceptsTailedRecordTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderVerifierAcceptsTailedRecordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderVerifierAcceptsTailedRecordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest {
    pub base: Test,
}

impl TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            *t.p() = string::with_s(*TEST_LAYOUT_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_failing_layout_compilation(
                t.live(),
                {
                    test_tail_json(t_2.p(), c"other".as_ptr(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    *t_3.p() = string::with_s(c"indexed by".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_TAIL_INDEX_MISMATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_tail_index_mismatch_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_TAIL_INDEX_MISMATCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"VerifierRejectsTailIndexMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1542,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1542,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1542,
            ),
            UniquePtrTorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest>,
                    UniquePtrTorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest,
                >(TestFactoryImpl::<
                    TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest,
                >::new_torque_layout_loader_verifier_rejects_tail_index_mismatch_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_TAIL_INDEX_MISMATCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest),
    pub setup:
        unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_TAIL_INDEX_MISMATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTestVtable {
        destroy: TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Import builds the indexed field from the tail record; the
        // verifier then cross-checks element size, index, and header size.
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            *t.p() = string::with_s(*TEST_LAYOUT_TAIL_BODY_LESS_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_successful_layout_compilation(
                t.live(),
                {
                    test_tail_json(t_2.p(), c"length".as_ptr(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_IMPORTS_TAILED_BODY_LESS_CLASS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_imports_tailed_body_less_class_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_IMPORTS_TAILED_BODY_LESS_CLASS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImporterImportsTailedBodyLessClass".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1547)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1547), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1547), UniquePtrTorqueLayoutLoaderImporterImportsTailedBodyLessClassTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest>, UniquePtrTorqueLayoutLoaderImporterImportsTailedBodyLessClassTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest>::new_torque_layout_loader_importer_imports_tailed_body_less_class_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_IMPORTS_TAILED_BODY_LESS_CLASS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterImportsTailedBodyLessClassTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest),
    pub setup:
        unsafe fn(*mut TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_IMPORTS_TAILED_BODY_LESS_CLASS_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterImportsTailedBodyLessClassTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterImportsTailedBodyLessClassTestVtable {
        destroy: TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterAppliesTypeOverrideTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterAppliesTypeOverrideTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The type derived from the record's storage is Smi; only the
        // V8_TQ_TYPE override makes the strict comparison pass.
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            *t.p() = string::with_s(*TEST_LAYOUT_OVERRIDE_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_successful_layout_compilation(
                t.live(),
                {
                    test_layout_json(
                        t_2.p(),
                        1,
                        0,
                        c"Map".as_ptr(),
                        c"Smi".as_ptr(),
                        /* type_override_a= */ c"SmiTagged<uint31>".as_ptr(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_APPLIES_TYPE_OVERRIDE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_applies_type_override_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_APPLIES_TYPE_OVERRIDE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImporterAppliesTypeOverride".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1555)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1555), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1555), UniquePtrTorqueLayoutLoaderImporterAppliesTypeOverrideTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImporterAppliesTypeOverrideTest>, UniquePtrTorqueLayoutLoaderImporterAppliesTypeOverrideTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterAppliesTypeOverrideTest>::new_torque_layout_loader_importer_applies_type_override_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImporterAppliesTypeOverrideTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_APPLIES_TYPE_OVERRIDE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterAppliesTypeOverrideTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterAppliesTypeOverrideTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterAppliesTypeOverrideTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterAppliesTypeOverrideTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterAppliesTypeOverrideTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterAppliesTypeOverrideTest),
    pub setup: unsafe fn(*mut TorqueLayoutLoaderImporterAppliesTypeOverrideTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_APPLIES_TYPE_OVERRIDE_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterAppliesTypeOverrideTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterAppliesTypeOverrideTestVtable {
        destroy: TorqueLayoutLoaderImporterAppliesTypeOverrideTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterAppliesTypeOverrideTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterAppliesTypeOverrideTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The grammar reports the parse failure itself; with the positions
        // JSON the error points at the annotation's C++ header.
        rt::local!(result, TorqueCompilerResult);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            *t.p() = string::with_s(*TEST_LAYOUT_OVERRIDE_CLASS.p(), rt::zeroed!(allocator<i8>));
            test_compile_torque_with_layout(
                result,
                t.live(),
                {
                    test_layout_json(
                        t_2.p(),
                        1,
                        0,
                        c"Map".as_ptr(),
                        c"Smi".as_ptr(),
                        /* type_override_a= */ c"Smi |".as_ptr(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                *TEST_LAYOUT_POSITIONS.p(),
            );
        }
        let _result = rt::guard(result);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        vector::<TorqueMessage, allocator<TorqueMessage>>::empty(&raw const (*result).messages)
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/torque/torque-unittest.cc"),
                        1572,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.messages.empty()".as_ptr(),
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
        let message = vector::<TorqueMessage, allocator<TorqueMessage>>::front_mut(&raw mut (*result).messages)
            as *const TorqueMessage;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<24>(t.p(), rt::literal(b"unexpected end of input\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"message.message".as_ptr(),
                    &raw const (*message).message,
                );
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
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1574,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(__optional_storage_base::<
                        SourcePosition,
                        OptionalDestructBaseTrue<SourcePosition>,
                    >::has_value_2(
                        &raw const (*message).position.base.base.base.base.base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/torque/torque-unittest.cc"),
                        1575,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"message.position.has_value()".as_ptr(),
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
        rt::object!(
            source_map_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct_from_source_file_map(
                OptionalSourceFileMap::deref_mut(&raw mut (*result).source_file_map)
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<string, [i8; 26]>(
                &raw mut gtest_ar,
                c"SourceFileMap::PathFromV8Root(message.position->source)".as_ptr(),
                c"\"src/objects/test-layout.h\"".as_ptr(),
                SourceFileMap::path_from_v8_root(
                    (*optional::<SourcePosition>::arrow(&raw const (*message).position)).source,
                ),
                rt::literal(b"src/objects/test-layout.h\0"),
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
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1578,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MALFORMED_TYPE_OVERRIDE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_rejects_malformed_type_override_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MALFORMED_TYPE_OVERRIDE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImporterRejectsMalformedTypeOverride".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1565)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1565), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1565), UniquePtrTorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest>, UniquePtrTorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest>::new_torque_layout_loader_importer_rejects_malformed_type_override_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MALFORMED_TYPE_OVERRIDE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MALFORMED_TYPE_OVERRIDE_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTestVtable {
        destroy: TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterFallsBackToClassPositionTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterFallsBackToClassPositionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Without the positions JSON the same error points at the .tq class
        // declaration.
        rt::local!(result, TorqueCompilerResult);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            *t.p() = string::with_s(*TEST_LAYOUT_OVERRIDE_CLASS.p(), rt::zeroed!(allocator<i8>));
            test_compile_torque_with_layout(
                result,
                t.live(),
                {
                    test_layout_json(
                        t_2.p(),
                        1,
                        0,
                        c"Map".as_ptr(),
                        c"Smi".as_ptr(),
                        /* type_override_a= */ c"Smi |".as_ptr(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                std::ptr::null::<i8>(),
            );
        }
        let _result = rt::guard(result);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        vector::<TorqueMessage, allocator<TorqueMessage>>::empty(&raw const (*result).messages)
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/torque/torque-unittest.cc"),
                        1588,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.messages.empty()".as_ptr(),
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
        let message = vector::<TorqueMessage, allocator<TorqueMessage>>::front_mut(&raw mut (*result).messages)
            as *const TorqueMessage;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<24>(t.p(), rt::literal(b"unexpected end of input\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"message.message".as_ptr(),
                    &raw const (*message).message,
                );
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
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1590,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(__optional_storage_base::<
                        SourcePosition,
                        OptionalDestructBaseTrue<SourcePosition>,
                    >::has_value_2(
                        &raw const (*message).position.base.base.base.base.base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/torque/torque-unittest.cc"),
                        1591,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"message.position.has_value()".as_ptr(),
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
        rt::object!(
            source_map_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct_from_source_file_map(
                OptionalSourceFileMap::deref_mut(&raw mut (*result).source_file_map)
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<EndsWithMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<EndsWithMatcher>>);
                make_predicate_formatter_from_matcher::<PolymorphicMatcher<EndsWithMatcher>>(t_2.p(), {
                    ends_with::<4>(t.p(), rt::literal(b".tq\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<EndsWithMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"SourceFileMap::PathFromV8Root(message.position->source)".as_ptr(),
                    SourceFileMap::path_from_v8_root(
                        (*optional::<SourcePosition>::arrow(&raw const (*message).position)).source,
                    ),
                );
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
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1594,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_FALLS_BACK_TO_CLASS_POSITION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_falls_back_to_class_position_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_FALLS_BACK_TO_CLASS_POSITION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ImporterFallsBackToClassPosition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1581,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1581,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1581,
            ),
            UniquePtrTorqueLayoutLoaderImporterFallsBackToClassPositionTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueLayoutLoaderImporterFallsBackToClassPositionTest>,
                    UniquePtrTorqueLayoutLoaderImporterFallsBackToClassPositionTest,
                >(TestFactoryImpl::<
                    TorqueLayoutLoaderImporterFallsBackToClassPositionTest,
                >::new_torque_layout_loader_importer_falls_back_to_class_position_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderImporterFallsBackToClassPositionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_FALLS_BACK_TO_CLASS_POSITION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterFallsBackToClassPositionTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterFallsBackToClassPositionTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterFallsBackToClassPositionTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterFallsBackToClassPositionTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterFallsBackToClassPositionTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterFallsBackToClassPositionTest),
    pub setup:
        unsafe fn(*mut TorqueLayoutLoaderImporterFallsBackToClassPositionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_FALLS_BACK_TO_CLASS_POSITION_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterFallsBackToClassPositionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterFallsBackToClassPositionTestVtable {
        destroy: TorqueLayoutLoaderImporterFallsBackToClassPositionTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterFallsBackToClassPositionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterFallsBackToClassPositionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest {
    pub base: Test,
}

impl TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_2, string);
            test_scalar_class(t_3.p(), {
                *t.p() = string::with_s(c"uint32".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_successful_layout_compilation(
                t_3.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            *t_4.p() = string::with_s(
                                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        4,
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            test_scalar_class(t_2.p(), {
                *t.p() = string::with_s(c"int32".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_successful_layout_compilation(
                t_2.live(),
                {
                    test_scalar_json(
                        t_4.p(),
                        {
                            *t_3.p() = string::with_s(
                                c"{\"kind\": \"int\", \"width\": 4, \"signed\": true}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        4,
                        std::ptr::null::<i8>(),
                    );
                    t_4.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_DERIVES_INT_TYPE_FROM_WIDTH_AND_SIGN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_derives_int_type_from_width_and_sign_test_test_info() {
    *TORQUE_LAYOUT_LOADER_DERIVES_INT_TYPE_FROM_WIDTH_AND_SIGN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DerivesIntTypeFromWidthAndSign".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1597,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1597,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1597,
            ),
            UniquePtrTorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest>,
                    UniquePtrTorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest,
                >(TestFactoryImpl::<
                    TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest,
                >::new_torque_layout_loader_derives_int_type_from_width_and_sign_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_DERIVES_INT_TYPE_FROM_WIDTH_AND_SIGN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest),
    pub setup:
        unsafe fn(*mut TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_DERIVES_INT_TYPE_FROM_WIDTH_AND_SIGN_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTestVtable {
        destroy: TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest {
    pub base: Test,
}

impl TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest {
    pub unsafe fn test_body(this: *mut Self) {
        // A member written through uintptr_t: the layout JSON names the C++
        // alias, and the loader maps it to a Torque type. The width alone
        // would give uint64 here and uint32 on a 32-bit target.
        {
            rt::temp!(t, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            test_scalar_class(t_6.p(), {
                *t.p() = string::with_s(c"uintptr".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_successful_layout_compilation(
                t_6.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str(t_4.p(), c"{\"kind\": \"int\", \"width\": ".as_ptr(), {
                                        to_string(t_5.p(), SYSTEM_POINTER_SIZE);
                                        t_5.live()
                                    });
                                    t_4.live()
                                },
                                c", \"signed\": false, \"pointer_width_alias\": \"uintptr_t\"}".as_ptr(),
                            );
                            t_3.live()
                        },
                        SYSTEM_POINTER_SIZE as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_DERIVES_POINTER_WIDTH_ALIAS_AS_UINTPTR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_derives_pointer_width_alias_as_uintptr_test_test_info() {
    *TORQUE_LAYOUT_LOADER_DERIVES_POINTER_WIDTH_ALIAS_AS_UINTPTR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DerivesPointerWidthAliasAsUintptr".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1608)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1608), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1608), UniquePtrTorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest>, UniquePtrTorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest>(TestFactoryImpl::<TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest>::new_torque_layout_loader_derives_pointer_width_alias_as_uintptr_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_DERIVES_POINTER_WIDTH_ALIAS_AS_UINTPTR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest),
    pub setup:
        unsafe fn(*mut TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_DERIVES_POINTER_WIDTH_ALIAS_AS_UINTPTR_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTestVtable {
        destroy: TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest {
    pub base: Test,
}

impl TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The same storage without the alias would derive uint64, so
        // declaring uint64 must be rejected.
        {
            rt::temp!(t, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_7, string);
            test_scalar_class(t_6.p(), {
                *t.p() = string::with_s(c"uint64".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_failing_layout_compilation(
                t_6.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str(t_4.p(), c"{\"kind\": \"int\", \"width\": ".as_ptr(), {
                                        to_string(t_5.p(), SYSTEM_POINTER_SIZE);
                                        t_5.live()
                                    });
                                    t_4.live()
                                },
                                c", \"signed\": false, \"pointer_width_alias\": \"uintptr_t\"}".as_ptr(),
                            );
                            t_3.live()
                        },
                        SYSTEM_POINTER_SIZE as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_7.p() = string::with_s(c"differs from C++ field".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_7.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_POINTER_SIZED_INT_IS_NOT_ITS_FIXED_WIDTH_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_pointer_sized_int_is_not_its_fixed_width_type_test_test_info() {
    *TORQUE_LAYOUT_LOADER_POINTER_SIZED_INT_IS_NOT_ITS_FIXED_WIDTH_TYPE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PointerSizedIntIsNotItsFixedWidthType".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1621)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1621), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1621), UniquePtrTorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest>, UniquePtrTorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest>(TestFactoryImpl::<TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest>::new_torque_layout_loader_pointer_sized_int_is_not_its_fixed_width_type_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_POINTER_SIZED_INT_IS_NOT_ITS_FIXED_WIDTH_TYPE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_POINTER_SIZED_INT_IS_NOT_ITS_FIXED_WIDTH_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTestVtable {
        destroy: TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest {
    pub base: Test,
}

impl TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The zero-length-array padding idiom.
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_2, string);
            test_scalar_class(t_3.p(), {
                *t.p() = string::with_s(c"void".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_successful_layout_compilation(
                t_3.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            *t_4.p() = string::with_s(
                                c"{\"kind\": \"int\", \"width\": 1, \"signed\": true}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        0,
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_DERIVES_VOID_FOR_ZERO_SIZED_FIELD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_derives_void_for_zero_sized_field_test_test_info() {
    *TORQUE_LAYOUT_LOADER_DERIVES_VOID_FOR_ZERO_SIZED_FIELD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DerivesVoidForZeroSizedField".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1633)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1633), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1633), UniquePtrTorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest>, UniquePtrTorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest>(TestFactoryImpl::<TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest>::new_torque_layout_loader_derives_void_for_zero_sized_field_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_DERIVES_VOID_FOR_ZERO_SIZED_FIELD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest),
    pub setup: unsafe fn(*mut TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_DERIVES_VOID_FOR_ZERO_SIZED_FIELD_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTestVtable {
        destroy: TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest {
    pub base: Test,
}

impl TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_2, string);
            test_scalar_class(t_3.p(), {
                *t.p() = string::with_s(c"uint8".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_successful_layout_compilation(
                t_3.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            *t_4.p() = string::with_s(
                                c"{\"kind\": \"enum\", \"name\": \"uint8\", \"width\": 1, \"signed\": false}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_DERIVES_NAMED_TYPE_FOR_ENUM_STORAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_derives_named_type_for_enum_storage_test_test_info() {
    *TORQUE_LAYOUT_LOADER_DERIVES_NAMED_TYPE_FOR_ENUM_STORAGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DerivesNamedTypeForEnumStorage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1641,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1641,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1641,
            ),
            UniquePtrTorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest>,
                    UniquePtrTorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest,
                >(TestFactoryImpl::<
                    TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest,
                >::new_torque_layout_loader_derives_named_type_for_enum_storage_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_DERIVES_NAMED_TYPE_FOR_ENUM_STORAGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest),
    pub setup:
        unsafe fn(*mut TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_DERIVES_NAMED_TYPE_FOR_ENUM_STORAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTestVtable {
        destroy: TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// A .tq declaration matching test_bit_field_storage(), with a configurable
/// second field.
pub unsafe fn test_bit_field_struct(ret: *mut string, bar: *const string) {
    {
        rt::temp!(t, string);
        add_str_copy(t.p(), c"\n  @cppScope('TestScalar::Bits')\n  bitfield struct TestBitFields extends uint8 {\n    is_foo: bool: 1 bit;\n    ".as_ptr(), bar);
        add_str_string(ret, t.live(), c"\n  }\n".as_ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            test_scalar_class(t_4.p(), {
                *t.p() = string::with_s(c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_successful_layout_compilation(
                t_4.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            test_bit_field_storage(t_3.p(), {
                                *t_5.p() = string::with_s(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_5.live()
                            });
                            t_3.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_BIT_FIELD_STRUCT_FROM_RECORD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_declares_bit_field_struct_from_record_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_BIT_FIELD_STRUCT_FROM_RECORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ImporterDeclaresBitFieldStructFromRecord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1663,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1663,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1663,
            ),
            UniquePtrTorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest>,
                        UniquePtrTorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest,
                    >(TestFactoryImpl::<
                        TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest,
                    >::new_torque_layout_loader_importer_declares_bit_field_struct_from_record_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_BIT_FIELD_STRUCT_FROM_RECORD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_BIT_FIELD_STRUCT_FROM_RECORD_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTestVtable {
        destroy: TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            rt::temp!(t_3, string);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            add(
                t_7.p(),
                {
                    test_bit_field_struct(t_2.p(), {
                        *t.p() = string::with_s(c"bar: uint8: 3 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    test_scalar_class(t_3.p(), {
                        *t_6.p() = string::with_s(c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    });
                    t_3.live()
                },
            );
            expect_successful_layout_compilation(
                t_7.live(),
                {
                    test_scalar_json(
                        t_4.p(),
                        {
                            test_bit_field_storage(t_5.p(), {
                                *t_8.p() = string::with_s(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_8.live()
                            });
                            t_5.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_4.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_BIT_FIELD_STRUCT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_replaces_matching_bit_field_struct_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_BIT_FIELD_STRUCT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ImporterReplacesMatchingBitFieldStruct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1669,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1669,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1669,
            ),
            UniquePtrTorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest>,
                        UniquePtrTorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest,
                    >(TestFactoryImpl::<
                        TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest,
                    >::new_torque_layout_loader_importer_replaces_matching_bit_field_struct_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_BIT_FIELD_STRUCT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_BIT_FIELD_STRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTestVtable {
        destroy: TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            rt::temp!(t_3, string);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_9, string);
            add(
                t_7.p(),
                {
                    test_bit_field_struct(t_2.p(), {
                        *t.p() = string::with_s(c"bar: uint8: 2 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    test_scalar_class(t_3.p(), {
                        *t_6.p() = string::with_s(c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    });
                    t_3.live()
                },
            );
            expect_failing_layout_compilation(
                t_7.live(),
                {
                    test_scalar_json(
                        t_4.p(),
                        {
                            test_bit_field_storage(t_5.p(), {
                                *t_8.p() = string::with_s(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_8.live()
                            });
                            t_5.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_4.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_9.p() = string::with_s(
                        c".tq field \"bar: uint8: 2 bit at 1\" differs from C++ field \"bar: uint8: 3 bit at 1\""
                            .as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_9.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MISMATCHED_BIT_FIELD_STRUCT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_rejects_mismatched_bit_field_struct_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MISMATCHED_BIT_FIELD_STRUCT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ImporterRejectsMismatchedBitFieldStruct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1676,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1676,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1676,
            ),
            UniquePtrTorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest>,
                        UniquePtrTorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest,
                    >(TestFactoryImpl::<
                        TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest,
                    >::new_torque_layout_loader_importer_rejects_mismatched_bit_field_struct_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MISMATCHED_BIT_FIELD_STRUCT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MISMATCHED_BIT_FIELD_STRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTestVtable {
        destroy: TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest {
    pub base: Test,
}

impl TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            rt::temp!(t_3, string);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            add(
                t_7.p(),
                {
                    test_bit_field_struct(t_2.p(), {
                        *t.p() = string::with_s(c"bar: uint8: 3 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    test_scalar_class(t_3.p(), {
                        *t_6.p() = string::with_s(c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    });
                    t_3.live()
                },
            );
            expect_successful_layout_compilation(
                t_7.live(),
                {
                    test_scalar_json(
                        t_4.p(),
                        {
                            test_bit_field_storage(t_5.p(), {
                                *t_8.p() = string::with_s(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_8.live()
                            });
                            t_5.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_4.live()
                },
                /* use_cpp_layouts= */ false,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_BIT_FIELD_STRUCT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_accepts_matching_bit_field_struct_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_BIT_FIELD_STRUCT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VerifierAcceptsMatchingBitFieldStruct".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1686)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1686), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1686), UniquePtrTorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest>, UniquePtrTorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest>::new_torque_layout_loader_verifier_accepts_matching_bit_field_struct_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_BIT_FIELD_STRUCT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_BIT_FIELD_STRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTestVtable {
        destroy: TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest {
    pub base: Test,
}

impl TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            rt::temp!(t_3, string);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_9, string);
            add(
                t_7.p(),
                {
                    test_bit_field_struct(t_2.p(), {
                        *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    test_scalar_class(t_3.p(), {
                        *t_6.p() = string::with_s(c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    });
                    t_3.live()
                },
            );
            expect_failing_layout_compilation(
                t_7.live(),
                {
                    test_scalar_json(
                        t_4.p(),
                        {
                            test_bit_field_storage(t_5.p(), {
                                *t_8.p() = string::with_s(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_8.live()
                            });
                            t_5.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_4.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    *t_9.p() = string::with_s(
                        c"C++ declares 2 bit field(s), Torque has 1".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_9.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_COUNT_MISMATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_bit_field_count_mismatch_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_COUNT_MISMATCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VerifierRejectsBitFieldCountMismatch".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1693)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1693), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1693), UniquePtrTorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest>, UniquePtrTorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest>::new_torque_layout_loader_verifier_rejects_bit_field_count_mismatch_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_COUNT_MISMATCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_COUNT_MISMATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTestVtable {
        destroy: TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest {
    pub base: Test,
}

impl TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            rt::temp!(t_3, string);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_9, string);
            add(
                t_7.p(),
                {
                    test_bit_field_struct(t_2.p(), {
                        *t.p() = string::with_s(c"baz: uint8: 3 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    test_scalar_class(t_3.p(), {
                        *t_6.p() = string::with_s(c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    });
                    t_3.live()
                },
            );
            expect_failing_layout_compilation(
                t_7.live(),
                {
                    test_scalar_json(
                        t_4.p(),
                        {
                            test_bit_field_storage(t_5.p(), {
                                *t_8.p() = string::with_s(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_8.live()
                            });
                            t_5.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_4.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    *t_9.p() = string::with_s(
                        c"C++ bit field 1 is bar, Torque declares baz".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_9.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_NAME_MISMATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_bit_field_name_mismatch_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_NAME_MISMATCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VerifierRejectsBitFieldNameMismatch".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1700)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1700), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1700), UniquePtrTorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest>, UniquePtrTorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest>::new_torque_layout_loader_verifier_rejects_bit_field_name_mismatch_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_NAME_MISMATCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest),
    pub setup:
        unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_NAME_MISMATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTestVtable {
        destroy: TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest {
    pub base: Test,
}

impl TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            rt::temp!(t_3, string);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_9, string);
            add(
                t_7.p(),
                {
                    test_bit_field_struct(t_2.p(), {
                        *t.p() = string::with_s(c"bar: uint8: 2 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    test_scalar_class(t_3.p(), {
                        *t_6.p() = string::with_s(c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    });
                    t_3.live()
                },
            );
            expect_failing_layout_compilation(
                t_7.live(),
                {
                    test_scalar_json(
                        t_4.p(),
                        {
                            test_bit_field_storage(t_5.p(), {
                                *t_8.p() = string::with_s(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_8.live()
                            });
                            t_5.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_4.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    *t_9.p() =
                        string::with_s(c"3 bit(s) at 1 in C++, 2 at 1 in Torque".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_9.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_WIDTH_MISMATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_bit_field_width_mismatch_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_WIDTH_MISMATCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VerifierRejectsBitFieldWidthMismatch".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1708)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1708), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1708), UniquePtrTorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest>, UniquePtrTorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest>::new_torque_layout_loader_verifier_rejects_bit_field_width_mismatch_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_WIDTH_MISMATCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_WIDTH_MISMATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTestVtable {
        destroy: TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest {
    pub base: Test,
}

impl TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Same size and category, but the Torque field is a plain integer.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            test_scalar_class(t_4.p(), {
                *t.p() = string::with_s(c"uint8".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_failing_layout_compilation(
                t_4.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            test_bit_field_storage(t_3.p(), {
                                *t_5.p() = string::with_s(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_5.live()
                            });
                            t_3.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    *t_6.p() = string::with_s(
                        c"a bit field group in C++, uint8 in Torque".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_6.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_NON_BIT_FIELD_TORQUE_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_non_bit_field_torque_type_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_NON_BIT_FIELD_TORQUE_TYPE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VerifierRejectsNonBitFieldTorqueType".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1716)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1716), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1716), UniquePtrTorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest>, UniquePtrTorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest>::new_torque_layout_loader_verifier_rejects_non_bit_field_torque_type_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_NON_BIT_FIELD_TORQUE_TYPE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_NON_BIT_FIELD_TORQUE_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTestVtable {
        destroy: TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest {
    pub base: Test,
}

impl TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The Torque struct is not named after the C++ group (MapBits1 for
        // Map::Bits1).
        let mut source = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_2, string);
            test_bit_field_struct(t_3.p(), {
                *t.p() = string::with_s(c"bar: uint8: 3 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            add(&raw mut source, t_3.live(), {
                test_scalar_class(t_2.p(), {
                    *t_4.p() = string::with_s(c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
                t_2.live()
            });
        }
        let _source = rt::guard(&raw mut source);
        let mut pos: usize = 0;
        while {
            pos = string::find_str(&raw const source, c"TestBitFields".as_ptr(), 0);
            pos
        } != usize::MAX
        {
            string::replace_s(
                &raw mut source,
                pos,
                string::size(&rt::scoped(string::with_s(c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>))).0),
                c"OtherBits".as_ptr(),
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            test_scalar_json(
                t_3.p(),
                {
                    test_bit_field_storage(t_2.p(), {
                        *t.p() = string::with_s(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                },
                1,
                std::ptr::null::<i8>(),
            );
            expect_failing_layout_compilation(&raw const source, t_3.live(), /* use_cpp_layouts= */ false, {
                *t_4.p() = string::with_s(
                    c"the C++ bit field group is Test::BitFields, Torque uses OtherBits".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_4.live()
            });
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_STRUCT_NAME_MISMATCH_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_bit_field_struct_name_mismatch_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_STRUCT_NAME_MISMATCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VerifierRejectsBitFieldStructNameMismatch".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1723)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1723), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1723), UniquePtrTorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest>, UniquePtrTorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest>::new_torque_layout_loader_verifier_rejects_bit_field_struct_name_mismatch_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_STRUCT_NAME_MISMATCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_STRUCT_NAME_MISMATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTestVtable {
        destroy: TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// The class-scoped enum TestScalar::Mode, named in Torque by dropping the
/// "::".
pub unsafe fn test_mode_enum(ret: *mut string, name: *const string) {
    {
        rt::temp!(t, string);
        add_str_copy(t.p(), c"extern enum ".as_ptr(), name);
        add_str_string(ret, t.live(), c" extends uint8 constexpr 'TestScalar::Mode' { kA, kB }\n".as_ptr());
    }
}

/// test_bit_field_storage() with a bit of type TestScalar::Mode in place of bar.
pub unsafe fn test_mode_bit_field_storage(ret: *mut string) {
    test_bit_field_storage(ret, &rt::scoped(string::with_s(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"ModeBit\", \"type\": \"TestScalar::Mode\", \"offset\": 1, \"num_bits\": 1}".as_ptr(), rt::zeroed!(allocator<i8>))).0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            rt::temp!(t_3, string);
            rt::temp!(t_7, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            add(
                t_7.p(),
                {
                    test_mode_enum(t_2.p(), {
                        *t.p() = string::with_s(c"TestScalarMode".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    test_scalar_class(t_3.p(), {
                        *t_6.p() = string::with_s(c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    });
                    t_3.live()
                },
            );
            expect_successful_layout_compilation(
                t_7.live(),
                {
                    test_scalar_json(
                        t_4.p(),
                        {
                            test_mode_bit_field_storage(t_5.p());
                            t_5.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_4.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_DERIVES_CLASS_SCOPED_ENUM_BIT_FIELD_TYPE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_derives_class_scoped_enum_bit_field_type_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_DERIVES_CLASS_SCOPED_ENUM_BIT_FIELD_TYPE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImporterDerivesClassScopedEnumBitFieldType".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1753)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1753), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1753), UniquePtrTorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest>, UniquePtrTorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest>::new_torque_layout_loader_importer_derives_class_scoped_enum_bit_field_type_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_DERIVES_CLASS_SCOPED_ENUM_BIT_FIELD_TYPE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_DERIVES_CLASS_SCOPED_ENUM_BIT_FIELD_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTestVtable {
        destroy: TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_8, string);
            rt::temp!(t_4, string);
            rt::temp!(t_2, string);
            rt::temp!(t_9, string);
            rt::temp!(t_5, string);
            rt::temp!(t_10, string);
            rt::temp!(t_7, string);
            rt::temp!(t_6, string);
            add(
                t_10.p(),
                {
                    add(
                        t_2.p(),
                        {
                            test_mode_enum(t_3.p(), {
                                *t.p() = string::with_s(c"TestScalarMode".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            });
                            t_3.live()
                        },
                        {
                            test_bit_field_struct(t_4.p(), {
                                *t_8.p() = string::with_s(
                                    c"mode: TestScalarMode: 1 bit;".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_8.live()
                            });
                            t_4.live()
                        },
                    );
                    t_2.live()
                },
                {
                    test_scalar_class(t_5.p(), {
                        *t_9.p() = string::with_s(c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_9.live()
                    });
                    t_5.live()
                },
            );
            expect_successful_layout_compilation(
                t_10.live(),
                {
                    test_scalar_json(
                        t_6.p(),
                        {
                            test_mode_bit_field_storage(t_7.p());
                            t_7.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_6.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_BIT_FIELD_STRUCT_WITH_CLASS_SCOPED_ENUM_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_replaces_bit_field_struct_with_class_scoped_enum_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_BIT_FIELD_STRUCT_WITH_CLASS_SCOPED_ENUM_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImporterReplacesBitFieldStructWithClassScopedEnum".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1760)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1760), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1760), UniquePtrTorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest>, UniquePtrTorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest>::new_torque_layout_loader_importer_replaces_bit_field_struct_with_class_scoped_enum_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_BIT_FIELD_STRUCT_WITH_CLASS_SCOPED_ENUM_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_BIT_FIELD_STRUCT_WITH_CLASS_SCOPED_ENUM_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTestVtable {
        destroy: TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            rt::temp!(t_3, string);
            rt::temp!(t_7, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_8, string);
            add(
                t_7.p(),
                {
                    test_mode_enum(t_2.p(), {
                        *t.p() = string::with_s(c"TestMode".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    test_scalar_class(t_3.p(), {
                        *t_6.p() = string::with_s(c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    });
                    t_3.live()
                },
            );
            expect_failing_layout_compilation(
                t_7.live(),
                {
                    test_scalar_json(
                        t_4.p(),
                        {
                            test_mode_bit_field_storage(t_5.p());
                            t_5.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_4.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_8.p() = string::with_s(c"cannot find \"TestScalarMode\"".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_8.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_ENUM_NOT_NAMED_AFTER_CPP_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_rejects_enum_not_named_after_cpp_type_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_ENUM_NOT_NAMED_AFTER_CPP_TYPE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ImporterRejectsEnumNotNamedAfterCppType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1768,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1768,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1768,
            ),
            UniquePtrTorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest>,
                        UniquePtrTorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest,
                    >(TestFactoryImpl::<
                        TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest,
                    >::new_torque_layout_loader_importer_rejects_enum_not_named_after_cpp_type_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_ENUM_NOT_NAMED_AFTER_CPP_TYPE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_ENUM_NOT_NAMED_AFTER_CPP_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTestVtable {
        destroy: TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest {
    pub base: Test,
}

impl TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([bool; 2]);
            *(&raw mut t as *mut bool) = true;
            *(&raw mut t as *mut bool).add(1) = false;
            let range = initializer_list::<bool>::of(&raw mut t);
            for use_cpp_layouts in rt::values(range.begin(), range.end()) {
                {
                    rt::temp!(t_7, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_8, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_9, string);
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, string);
                    add(
                        t_2.p(),
                        {
                            test_bit_field_struct(t_3.p(), {
                                *t_7.p() = string::with_s(c"type: uint8: 3 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_7.live()
                            });
                            t_3.live()
                        },
                        {
                            test_scalar_class(t_4.p(), {
                                *t_8.p() = string::with_s(c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_8.live()
                            });
                            t_4.live()
                        },
                    );
                    expect_successful_layout_compilation(
                        t_2.live(),
                        {
                            test_scalar_json(
                                t_5.p(),
                                {
                                    test_bit_field_storage(t_6.p(), {
                                        *t_9.p() = string::with_s(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"TypeBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t_9.live()
                                    });
                                    t_6.live()
                                },
                                1,
                                std::ptr::null::<i8>(),
                            );
                            t_5.live()
                        },
                        use_cpp_layouts,
                    );
                }
            }
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_ACCEPTS_BIT_FIELD_NAMED_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_accepts_bit_field_named_type_test_test_info() {
    *TORQUE_LAYOUT_LOADER_ACCEPTS_BIT_FIELD_NAMED_TYPE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AcceptsBitFieldNamedType".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1775)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1775), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1775), UniquePtrTorqueLayoutLoaderAcceptsBitFieldNamedTypeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest>, UniquePtrTorqueLayoutLoaderAcceptsBitFieldNamedTypeTest>(TestFactoryImpl::<TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest>::new_torque_layout_loader_accepts_bit_field_named_type_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_ACCEPTS_BIT_FIELD_NAMED_TYPE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderAcceptsBitFieldNamedTypeTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest),
    pub setup: unsafe fn(*mut TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_ACCEPTS_BIT_FIELD_NAMED_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderAcceptsBitFieldNamedTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderAcceptsBitFieldNamedTypeTestVtable {
        destroy: TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest {
    pub unsafe fn test_body(this: *mut Self) {
        // TestBase has no Torque declaration. Import its fields into TestScalar,
        // including the bitfield struct used by value.
        let t = TAGGED_SIZE as usize;
        rt::object!(json = stringstream::construct());
        {
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            print_str(print_str(ostream::shl_usize(print_str(ostream::shl_usize(print_str(ostream::shl_usize(print_str(ostream::shl_usize(print_str(print_str(print_str(print_string(print_str(ostream::shl_usize(print_str(ostream::shl_usize(print_str(ostream::shl_usize(print_str(ostream::shl_usize(print_str(print_str(print_str(print_string(print_str((json as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"{\"schema_version\": 1, ".as_ptr()), {
                test_config(t_4.p());
                t_4.live()
            }), c"\"classes\": [".as_ptr()), c"{\"cpp_name\": \"v8::internal::TestBase\", ".as_ptr()), c"\"base\": \"v8::internal::HeapObject\", \"base_size\": ".as_ptr()), t), c", \"size\": ".as_ptr()), t + 1), c", \"alignment\": ".as_ptr()), t), c", \"fields\": [{\"cpp_name\": \"value_\", \"offset\": ".as_ptr()), t), c", \"size\": 1, \"storage\": ".as_ptr()), {
                test_bit_field_storage(t_2.p(), {
                    *t_3.p() = string::with_s(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                });
                t_2.live()
            }), c"}]}, ".as_ptr()), c"{\"cpp_name\": \"v8::internal::TestScalar\", ".as_ptr()), c"\"base\": \"v8::internal::TestBase\", \"base_size\": ".as_ptr()), t + 1), c", \"size\": ".as_ptr()), t + 2), c", \"alignment\": ".as_ptr()), t), c", \"fields\": [{\"cpp_name\": \"other_\", \"offset\": ".as_ptr()), t + 1), c", \"size\": 1, \"storage\": {\"kind\": \"int\", \"width\": 1, ".as_ptr()), c"\"signed\": false}}]}]}".as_ptr());
        }
        {
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            *t_2.p() = string::with_s(c"\n  @cppObjectLayoutDefinition\n  extern class TestScalar extends HeapObject {\n    value: TestBitFields;\n    other: uint8;\n  }\n".as_ptr(), rt::zeroed!(allocator<i8>));
            expect_successful_layout_compilation(
                t_2.live(),
                {
                    stringstream::str(t_4.p(), json);
                    t_4.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_BIT_FIELD_STRUCT_FROM_CPP_ONLY_BASE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_declares_bit_field_struct_from_cpp_only_base_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_BIT_FIELD_STRUCT_FROM_CPP_ONLY_BASE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImporterDeclaresBitFieldStructFromCppOnlyBase".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1791)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1791), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1791), UniquePtrTorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest>, UniquePtrTorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest>::new_torque_layout_loader_importer_declares_bit_field_struct_from_cpp_only_base_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_BIT_FIELD_STRUCT_FROM_CPP_ONLY_BASE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_BIT_FIELD_STRUCT_FROM_CPP_ONLY_BASE_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTestVtable {
        destroy: TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_smi_bit_field_storage(ret: *mut string) {
    *ret = string::with_s(c"{\"kind\": \"smi_bitfield\", \"name\": \"TestFlags\", \"bits\": [{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"CountBits\", \"type\": \"uint32_t\", \"offset\": 1, \"num_bits\": 30}]}".as_ptr(), rt::zeroed!(allocator<i8>));
}

pub unsafe fn test_smi_bit_field_struct(ret: *mut string, count: *const string) {
    {
        rt::temp!(t, string);
        add_str_copy(t.p(), c"\n  @cppScope('TestScalar::Flags')\n  bitfield struct TestFlags extends uint31 {\n    is_foo: bool: 1 bit;\n    ".as_ptr(), count);
        add_str_string(ret, t.live(), c"\n  }\n".as_ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            test_scalar_class(t_4.p(), {
                *t.p() = string::with_s(c"SmiTagged<TestFlags>".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_successful_layout_compilation(
                t_4.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            test_smi_bit_field_storage(t_3.p());
                            t_3.live()
                        },
                        TAGGED_SIZE as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_SMI_BIT_FIELD_STRUCT_FROM_RECORD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_declares_smi_bit_field_struct_from_record_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_SMI_BIT_FIELD_STRUCT_FROM_RECORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImporterDeclaresSmiBitFieldStructFromRecord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1839)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1839), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1839), UniquePtrTorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest>, UniquePtrTorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest>::new_torque_layout_loader_importer_declares_smi_bit_field_struct_from_record_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_SMI_BIT_FIELD_STRUCT_FROM_RECORD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_SMI_BIT_FIELD_STRUCT_FROM_RECORD_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTestVtable {
        destroy: TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            rt::temp!(t_3, string);
            rt::temp!(t_7, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            add(
                t_7.p(),
                {
                    test_smi_bit_field_struct(t_2.p(), {
                        *t.p() = string::with_s(c"count: uint32: 30 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    test_scalar_class(t_3.p(), {
                        *t_6.p() = string::with_s(c"SmiTagged<TestFlags>".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    });
                    t_3.live()
                },
            );
            expect_successful_layout_compilation(
                t_7.live(),
                {
                    test_scalar_json(
                        t_4.p(),
                        {
                            test_smi_bit_field_storage(t_5.p());
                            t_5.live()
                        },
                        TAGGED_SIZE as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_4.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_SMI_BIT_FIELD_STRUCT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_replaces_matching_smi_bit_field_struct_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_SMI_BIT_FIELD_STRUCT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImporterReplacesMatchingSmiBitFieldStruct".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1846)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1846), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1846), UniquePtrTorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest>, UniquePtrTorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest>::new_torque_layout_loader_importer_replaces_matching_smi_bit_field_struct_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_SMI_BIT_FIELD_STRUCT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_SMI_BIT_FIELD_STRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTestVtable {
        destroy: TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            string,
            source = test_smi_bit_field_struct(
                &rt::scoped(string::with_s(c"count: uint32: 30 bit;".as_ptr(), rt::zeroed!(allocator<i8>))).0
            )
        );
        let pos = string::find_str(source, c"uint31".as_ptr(), 0);
        check_ne!(pos, c"pos != std::string::npos");
        string::replace_s(source, pos, 6, c"uint32".as_ptr());
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_6, string);
            add_string_copy_string(t_5.p(), source, {
                test_scalar_class(t_2.p(), {
                    *t.p() = string::with_s(c"SmiTagged<TestFlags>".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
                t_2.live()
            });
            expect_failing_layout_compilation(
                t_5.live(),
                {
                    test_scalar_json(
                        t_3.p(),
                        {
                            test_smi_bit_field_storage(t_4.p());
                            t_4.live()
                        },
                        TAGGED_SIZE as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_6.p() = string::with_s(c".tq extends uint32, C++ uint31".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_SMI_BIT_FIELD_STRUCT_WITH_WRONG_PARENT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_rejects_smi_bit_field_struct_with_wrong_parent_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_SMI_BIT_FIELD_STRUCT_WITH_WRONG_PARENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImporterRejectsSmiBitFieldStructWithWrongParent".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1853)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1853), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1853), UniquePtrTorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest>, UniquePtrTorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest>::new_torque_layout_loader_importer_rejects_smi_bit_field_struct_with_wrong_parent_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_SMI_BIT_FIELD_STRUCT_WITH_WRONG_PARENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_SMI_BIT_FIELD_STRUCT_WITH_WRONG_PARENT_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTestVtable {
        destroy: TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest {
    pub base: Test,
}

impl TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            rt::temp!(t_3, string);
            rt::temp!(t_7, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            add(
                t_7.p(),
                {
                    test_smi_bit_field_struct(t_2.p(), {
                        *t.p() = string::with_s(c"count: uint32: 30 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    test_scalar_class(t_3.p(), {
                        *t_6.p() = string::with_s(c"SmiTagged<TestFlags>".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    });
                    t_3.live()
                },
            );
            expect_successful_layout_compilation(
                t_7.live(),
                {
                    test_scalar_json(
                        t_4.p(),
                        {
                            test_smi_bit_field_storage(t_5.p());
                            t_5.live()
                        },
                        TAGGED_SIZE as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_4.live()
                },
                /* use_cpp_layouts= */ false,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_SMI_BIT_FIELD_STRUCT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_accepts_matching_smi_bit_field_struct_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_SMI_BIT_FIELD_STRUCT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"VerifierAcceptsMatchingSmiBitFieldStruct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1864,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1864,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1864,
            ),
            UniquePtrTorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest>,
                        UniquePtrTorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest,
                    >(TestFactoryImpl::<
                        TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest,
                    >::new_torque_layout_loader_verifier_accepts_matching_smi_bit_field_struct_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_SMI_BIT_FIELD_STRUCT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_SMI_BIT_FIELD_STRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTestVtable {
        destroy: TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest {
    pub base: Test,
}

impl TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            rt::temp!(t_3, string);
            rt::temp!(t_7, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_8, string);
            add(
                t_7.p(),
                {
                    test_smi_bit_field_struct(t_2.p(), {
                        *t.p() = string::with_s(c"count: uint32: 29 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    test_scalar_class(t_3.p(), {
                        *t_6.p() = string::with_s(c"SmiTagged<TestFlags>".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    });
                    t_3.live()
                },
            );
            expect_failing_layout_compilation(
                t_7.live(),
                {
                    test_scalar_json(
                        t_4.p(),
                        {
                            test_smi_bit_field_storage(t_5.p());
                            t_5.live()
                        },
                        TAGGED_SIZE as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_4.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    *t_8.p() = string::with_s(
                        c"30 bit(s) at 1 in C++, 29 at 1 in Torque".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_8.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_SMI_BIT_FIELD_WIDTH_MISMATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_smi_bit_field_width_mismatch_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_SMI_BIT_FIELD_WIDTH_MISMATCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"VerifierRejectsSmiBitFieldWidthMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1871,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1871,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1871,
            ),
            UniquePtrTorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest>,
                        UniquePtrTorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest,
                    >(TestFactoryImpl::<
                        TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest,
                    >::new_torque_layout_loader_verifier_rejects_smi_bit_field_width_mismatch_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_SMI_BIT_FIELD_WIDTH_MISMATCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_SMI_BIT_FIELD_WIDTH_MISMATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTestVtable {
        destroy: TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest {
    pub base: Test,
}

impl TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            rt::temp!(t_3, string);
            rt::temp!(t_7, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_8, string);
            add(
                t_7.p(),
                {
                    test_smi_bit_field_struct(t_2.p(), {
                        *t.p() = string::with_s(c"count: uint32: 30 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    test_scalar_class(t_3.p(), {
                        *t_6.p() = string::with_s(c"Smi".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    });
                    t_3.live()
                },
            );
            expect_failing_layout_compilation(
                t_7.live(),
                {
                    test_scalar_json(
                        t_4.p(),
                        {
                            test_smi_bit_field_storage(t_5.p());
                            t_5.live()
                        },
                        TAGGED_SIZE as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_4.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    *t_8.p() = string::with_s(
                        c"a bit field group in a Smi in C++, Smi in Torque".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_8.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_SMI_BIT_FIELD_WITHOUT_SMI_TAGGED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_smi_bit_field_without_smi_tagged_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_SMI_BIT_FIELD_WITHOUT_SMI_TAGGED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VerifierRejectsSmiBitFieldWithoutSmiTagged".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1879)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1879), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1879), UniquePtrTorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest>, UniquePtrTorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest>::new_torque_layout_loader_verifier_rejects_smi_bit_field_without_smi_tagged_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_SMI_BIT_FIELD_WITHOUT_SMI_TAGGED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_SMI_BIT_FIELD_WITHOUT_SMI_TAGGED_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTestVtable {
        destroy: TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderAcceptsBitFieldGapTest {
    pub base: Test,
}

impl TorqueLayoutLoaderAcceptsBitFieldGapTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            test_scalar_class(t_4.p(), {
                *t.p() = string::with_s(c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_successful_layout_compilation(
                t_4.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            test_bit_field_storage(t_3.p(), {
                                *t_5.p() = string::with_s(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 2, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_5.live()
                            });
                            t_3.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_ACCEPTS_BIT_FIELD_GAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_accepts_bit_field_gap_test_test_info() {
    *TORQUE_LAYOUT_LOADER_ACCEPTS_BIT_FIELD_GAP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AcceptsBitFieldGap".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1887)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1887), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1887), UniquePtrTorqueLayoutLoaderAcceptsBitFieldGapTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderAcceptsBitFieldGapTest>, UniquePtrTorqueLayoutLoaderAcceptsBitFieldGapTest>(TestFactoryImpl::<TorqueLayoutLoaderAcceptsBitFieldGapTest>::new_torque_layout_loader_accepts_bit_field_gap_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderAcceptsBitFieldGapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_ACCEPTS_BIT_FIELD_GAP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderAcceptsBitFieldGapTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderAcceptsBitFieldGapTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderAcceptsBitFieldGapTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderAcceptsBitFieldGapTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderAcceptsBitFieldGapTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderAcceptsBitFieldGapTest),
    pub setup: unsafe fn(*mut TorqueLayoutLoaderAcceptsBitFieldGapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_ACCEPTS_BIT_FIELD_GAP_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderAcceptsBitFieldGapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderAcceptsBitFieldGapTestVtable {
        destroy: TorqueLayoutLoaderAcceptsBitFieldGapTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderAcceptsBitFieldGapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderAcceptsBitFieldGapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest {
    pub base: Test,
}

impl TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The C++ alias name must be one Torque's naming rule can produce.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            test_scalar_class(t_4.p(), {
                *t.p() = string::with_s(c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_failing_layout_compilation(
                t_4.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            test_bit_field_storage(t_3.p(), {
                                *t_5.p() = string::with_s(
                                    c"{\"cpp_name\": \"isFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}"
                                        .as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_5.live()
                            });
                            t_3.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_6.p() = string::with_s(
                        c"cannot be derived from a Torque field name".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_6.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_BIT_FIELD_NAME_THAT_DOES_NOT_ROUND_TRIP_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_bit_field_name_that_does_not_round_trip_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_BIT_FIELD_NAME_THAT_DOES_NOT_ROUND_TRIP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RejectsBitFieldNameThatDoesNotRoundTrip".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1899)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1899), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1899), UniquePtrTorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest>, UniquePtrTorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest>::new_torque_layout_loader_rejects_bit_field_name_that_does_not_round_trip_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_BIT_FIELD_NAME_THAT_DOES_NOT_ROUND_TRIP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_BIT_FIELD_NAME_THAT_DOES_NOT_ROUND_TRIP_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTestVtable {
        destroy: TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest {
    pub base: Test,
}

impl TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest {
    pub unsafe fn test_body(this: *mut Self) {
        // "Bits" suffix on a single bit.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            test_scalar_class(t_4.p(), {
                *t.p() = string::with_s(c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_failing_layout_compilation(
                t_4.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            test_bit_field_storage(t_3.p(), {
                                *t_5.p() = string::with_s(c"{\"cpp_name\": \"IsFooBits\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_5.live()
                            });
                            t_3.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_6.p() = string::with_s(c"does not end in \"Bit\"".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_BIT_FIELD_NAME_WITHOUT_THE_EXPECTED_SUFFIX_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_bit_field_name_without_the_expected_suffix_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_BIT_FIELD_NAME_WITHOUT_THE_EXPECTED_SUFFIX_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RejectsBitFieldNameWithoutTheExpectedSuffix".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1910)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1910), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1910), UniquePtrTorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest>, UniquePtrTorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest>::new_torque_layout_loader_rejects_bit_field_name_without_the_expected_suffix_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_BIT_FIELD_NAME_WITHOUT_THE_EXPECTED_SUFFIX_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_BIT_FIELD_NAME_WITHOUT_THE_EXPECTED_SUFFIX_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTestVtable {
        destroy: TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderDerivesWrappedPointerTypesTest {
    pub base: Test,
}

impl TorqueLayoutLoaderDerivesWrappedPointerTypesTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_2, string);
            test_scalar_class(t_3.p(), {
                *t.p() = string::with_s(c"ExternalPointer".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_successful_layout_compilation(
                t_3.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            *t_4.p() = string::with_s(
                                c"{\"kind\": \"external_pointer\", \"tag\": \"kTestTag\"}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        EXTERNAL_POINTER_SLOT_SIZE as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_DERIVES_WRAPPED_POINTER_TYPES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_derives_wrapped_pointer_types_test_test_info() {
    *TORQUE_LAYOUT_LOADER_DERIVES_WRAPPED_POINTER_TYPES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DerivesWrappedPointerTypes".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1921)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1921), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1921), UniquePtrTorqueLayoutLoaderDerivesWrappedPointerTypesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderDerivesWrappedPointerTypesTest>, UniquePtrTorqueLayoutLoaderDerivesWrappedPointerTypesTest>(TestFactoryImpl::<TorqueLayoutLoaderDerivesWrappedPointerTypesTest>::new_torque_layout_loader_derives_wrapped_pointer_types_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderDerivesWrappedPointerTypesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_DERIVES_WRAPPED_POINTER_TYPES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderDerivesWrappedPointerTypesTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderDerivesWrappedPointerTypesTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderDerivesWrappedPointerTypesTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderDerivesWrappedPointerTypesTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderDerivesWrappedPointerTypesTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderDerivesWrappedPointerTypesTest),
    pub setup: unsafe fn(*mut TorqueLayoutLoaderDerivesWrappedPointerTypesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_DERIVES_WRAPPED_POINTER_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderDerivesWrappedPointerTypesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderDerivesWrappedPointerTypesTestVtable {
        destroy: TorqueLayoutLoaderDerivesWrappedPointerTypesTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderDerivesWrappedPointerTypesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderDerivesWrappedPointerTypesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsUnknownStorageKindTest {
    pub base: Test,
}

impl TorqueLayoutLoaderRejectsUnknownStorageKindTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_2, string);
            rt::temp!(t_5, string);
            test_scalar_class(t_3.p(), {
                *t.p() = string::with_s(c"uint32".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_failing_layout_compilation(
                t_3.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            *t_4.p() = string::with_s(c"{\"kind\": \"quantum\"}".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_4.live()
                        },
                        4,
                        std::ptr::null::<i8>(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_5.p() = string::with_s(c"unknown storage kind".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_UNKNOWN_STORAGE_KIND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_unknown_storage_kind_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_UNKNOWN_STORAGE_KIND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RejectsUnknownStorageKind".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1929)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1929), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1929), UniquePtrTorqueLayoutLoaderRejectsUnknownStorageKindTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderRejectsUnknownStorageKindTest>, UniquePtrTorqueLayoutLoaderRejectsUnknownStorageKindTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsUnknownStorageKindTest>::new_torque_layout_loader_rejects_unknown_storage_kind_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderRejectsUnknownStorageKindTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_UNKNOWN_STORAGE_KIND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsUnknownStorageKindTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderRejectsUnknownStorageKindTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderRejectsUnknownStorageKindTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderRejectsUnknownStorageKindTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderRejectsUnknownStorageKindTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderRejectsUnknownStorageKindTest),
    pub setup: unsafe fn(*mut TorqueLayoutLoaderRejectsUnknownStorageKindTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_UNKNOWN_STORAGE_KIND_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderRejectsUnknownStorageKindTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderRejectsUnknownStorageKindTestVtable {
        destroy: TorqueLayoutLoaderRejectsUnknownStorageKindTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderRejectsUnknownStorageKindTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderRejectsUnknownStorageKindTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsUnknownAnnotationTest {
    pub base: Test,
}

impl TorqueLayoutLoaderRejectsUnknownAnnotationTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_2, string);
            rt::temp!(t_5, string);
            test_scalar_class(t_3.p(), {
                *t.p() = string::with_s(c"uint32".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_failing_layout_compilation(
                t_3.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            *t_4.p() = string::with_s(
                                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        4,
                        c"[{\"name\": \"V8_TQ_BOGUS\"}]".as_ptr(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_5.p() = string::with_s(c"unknown annotation V8_TQ_BOGUS".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_UNKNOWN_ANNOTATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_unknown_annotation_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_UNKNOWN_ANNOTATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RejectsUnknownAnnotation".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1935)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1935), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1935), UniquePtrTorqueLayoutLoaderRejectsUnknownAnnotationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderRejectsUnknownAnnotationTest>, UniquePtrTorqueLayoutLoaderRejectsUnknownAnnotationTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsUnknownAnnotationTest>::new_torque_layout_loader_rejects_unknown_annotation_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderRejectsUnknownAnnotationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_UNKNOWN_ANNOTATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsUnknownAnnotationTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderRejectsUnknownAnnotationTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderRejectsUnknownAnnotationTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderRejectsUnknownAnnotationTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderRejectsUnknownAnnotationTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderRejectsUnknownAnnotationTest),
    pub setup: unsafe fn(*mut TorqueLayoutLoaderRejectsUnknownAnnotationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_UNKNOWN_ANNOTATION_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderRejectsUnknownAnnotationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderRejectsUnknownAnnotationTestVtable {
        destroy: TorqueLayoutLoaderRejectsUnknownAnnotationTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderRejectsUnknownAnnotationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderRejectsUnknownAnnotationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest {
    pub base: Test,
}

impl TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_2, string);
            rt::temp!(t_5, string);
            test_scalar_class(t_3.p(), {
                *t.p() = string::with_s(c"uint32".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_failing_layout_compilation(
                t_3.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            *t_4.p() = string::with_s(
                                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        4,
                        c"[{\"name\": \"V8_TQ_CONST\", \"arg\": \"x\"}]".as_ptr(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_5.p() = string::with_s(c"V8_TQ_CONST takes no argument".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            test_scalar_class(t_2.p(), {
                *t.p() = string::with_s(c"uint32".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_failing_layout_compilation(
                t_2.live(),
                {
                    test_scalar_json(
                        t_4.p(),
                        {
                            *t_3.p() = string::with_s(
                                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        4,
                        c"[{\"name\": \"V8_TQ_NAME\"}]".as_ptr(),
                    );
                    t_4.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_5.p() = string::with_s(c"V8_TQ_NAME needs an argument".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_ANNOTATION_WITH_WRONG_ARITY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_annotation_with_wrong_arity_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_ANNOTATION_WITH_WRONG_ARITY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RejectsAnnotationWithWrongArity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1943,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1943,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1943,
            ),
            UniquePtrTorqueLayoutLoaderRejectsAnnotationWithWrongArityTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest>,
                    UniquePtrTorqueLayoutLoaderRejectsAnnotationWithWrongArityTest,
                >(TestFactoryImpl::<
                    TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest,
                >::new_torque_layout_loader_rejects_annotation_with_wrong_arity_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_ANNOTATION_WITH_WRONG_ARITY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsAnnotationWithWrongArityTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest),
    pub setup:
        unsafe fn(*mut TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_ANNOTATION_WITH_WRONG_ARITY_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderRejectsAnnotationWithWrongArityTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderRejectsAnnotationWithWrongArityTestVtable {
        destroy: TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest {
    pub base: Test,
}

impl TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Tail length annotations belong on the class, not on a field.
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_2, string);
            rt::temp!(t_5, string);
            test_scalar_class(t_3.p(), {
                *t.p() = string::with_s(c"uint32".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_failing_layout_compilation(
                t_3.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            *t_4.p() = string::with_s(
                                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        4,
                        c"[{\"name\": \"V8_TQ_TAIL_LENGTH\", \"arg\": \"length\"}]".as_ptr(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_5.p() =
                        string::with_s(c"V8_TQ_TAIL_LENGTH is not allowed here".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_ANNOTATION_ON_THE_WRONG_DECLARATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_annotation_on_the_wrong_declaration_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_ANNOTATION_ON_THE_WRONG_DECLARATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RejectsAnnotationOnTheWrongDeclaration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1956,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1956,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1956,
            ),
            UniquePtrTorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest>,
                        UniquePtrTorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest,
                    >(TestFactoryImpl::<
                        TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest,
                    >::new_torque_layout_loader_rejects_annotation_on_the_wrong_declaration_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_ANNOTATION_ON_THE_WRONG_DECLARATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_ANNOTATION_ON_THE_WRONG_DECLARATION_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTestVtable {
        destroy: TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest {
    pub base: Test,
}

impl TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_2, string);
            rt::temp!(t_5, string);
            test_scalar_class(t_3.p(), {
                *t.p() = string::with_s(c"uint32".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_failing_layout_compilation(
                t_3.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            *t_4.p() = string::with_s(
                                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        4,
                        c"[{\"name\": \"V8_TQ_RELAXED\"}, {\"name\": \"V8_TQ_ACQ_REL\"}]".as_ptr(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    *t_5.p() = string::with_s(c"on the same member".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_CONFLICTING_SYNCHRONIZATION_ANNOTATIONS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_conflicting_synchronization_annotations_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_CONFLICTING_SYNCHRONIZATION_ANNOTATIONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RejectsConflictingSynchronizationAnnotations".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1965)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1965), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1965), UniquePtrTorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest>, UniquePtrTorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest>::new_torque_layout_loader_rejects_conflicting_synchronization_annotations_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_CONFLICTING_SYNCHRONIZATION_ANNOTATIONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest),
    pub setup: unsafe fn(
        *mut TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_CONFLICTING_SYNCHRONIZATION_ANNOTATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTestVtable {
        destroy: TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderAppliesFieldNameAnnotationTest {
    pub base: Test,
}

impl TorqueLayoutLoaderAppliesFieldNameAnnotationTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_2, string);
            test_scalar_class(t_3.p(), {
                *t.p() = string::with_s(c"renamed: uint32".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            expect_successful_layout_compilation(
                t_3.live(),
                {
                    test_scalar_json(
                        t_2.p(),
                        {
                            *t_4.p() = string::with_s(
                                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        4,
                        c"[{\"name\": \"V8_TQ_NAME\", \"arg\": \"renamed\"}]".as_ptr(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_APPLIES_FIELD_NAME_ANNOTATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_applies_field_name_annotation_test_test_info() {
    *TORQUE_LAYOUT_LOADER_APPLIES_FIELD_NAME_ANNOTATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AppliesFieldNameAnnotation".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1974)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1974), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1974), UniquePtrTorqueLayoutLoaderAppliesFieldNameAnnotationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderAppliesFieldNameAnnotationTest>, UniquePtrTorqueLayoutLoaderAppliesFieldNameAnnotationTest>(TestFactoryImpl::<TorqueLayoutLoaderAppliesFieldNameAnnotationTest>::new_torque_layout_loader_applies_field_name_annotation_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderAppliesFieldNameAnnotationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_APPLIES_FIELD_NAME_ANNOTATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderAppliesFieldNameAnnotationTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderAppliesFieldNameAnnotationTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderAppliesFieldNameAnnotationTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderAppliesFieldNameAnnotationTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderAppliesFieldNameAnnotationTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderAppliesFieldNameAnnotationTest),
    pub setup: unsafe fn(*mut TorqueLayoutLoaderAppliesFieldNameAnnotationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_APPLIES_FIELD_NAME_ANNOTATION_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderAppliesFieldNameAnnotationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderAppliesFieldNameAnnotationTestVtable {
        destroy: TorqueLayoutLoaderAppliesFieldNameAnnotationTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderAppliesFieldNameAnnotationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderAppliesFieldNameAnnotationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterAppliesNamedExtentTest {
    pub base: Test,
}

impl TorqueLayoutLoaderImporterAppliesNamedExtentTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The extent expression comes from V8_TQ_EXTENT_NAME through the
        // expression parser; the class size stays dynamic in Torque, so the
        // verifier checks that the array spans from the header to sizeof.
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            *t.p() = string::with_s(*TEST_LAYOUT_NAMED_EXTENT_CLASS.p(), rt::zeroed!(allocator<i8>));
            expect_successful_layout_compilation(
                t.live(),
                {
                    test_named_extent_json(t_2.p());
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_APPLIES_NAMED_EXTENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_applies_named_extent_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_APPLIES_NAMED_EXTENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ImporterAppliesNamedExtent".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1982)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1982), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".as_ptr(), 1982), UniquePtrTorqueLayoutLoaderImporterAppliesNamedExtentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TorqueLayoutLoaderImporterAppliesNamedExtentTest>, UniquePtrTorqueLayoutLoaderImporterAppliesNamedExtentTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterAppliesNamedExtentTest>::new_torque_layout_loader_importer_applies_named_extent_test())).0) as *mut TestFactoryBase)
    };
}

impl TorqueLayoutLoaderImporterAppliesNamedExtentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_APPLIES_NAMED_EXTENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterAppliesNamedExtentTestVtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoaderImporterAppliesNamedExtentTest),
    pub delete: unsafe fn(*mut TorqueLayoutLoaderImporterAppliesNamedExtentTest),
    pub set_up: unsafe fn(*mut TorqueLayoutLoaderImporterAppliesNamedExtentTest),
    pub tear_down: unsafe fn(*mut TorqueLayoutLoaderImporterAppliesNamedExtentTest),
    pub test_body: unsafe fn(*mut TorqueLayoutLoaderImporterAppliesNamedExtentTest),
    pub setup: unsafe fn(*mut TorqueLayoutLoaderImporterAppliesNamedExtentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_APPLIES_NAMED_EXTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoaderImporterAppliesNamedExtentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoaderImporterAppliesNamedExtentTestVtable {
        destroy: TorqueLayoutLoaderImporterAppliesNamedExtentTest::destroy,
        delete: |p0| unsafe {
            TorqueLayoutLoaderImporterAppliesNamedExtentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueLayoutLoaderImporterAppliesNamedExtentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
