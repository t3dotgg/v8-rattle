// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/torque-unittest.cc

use std::ptr;
use crate::lib::algorithm::count;
use crate::lib::fstream::ofstream;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::ios_base;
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
use crate::lib::ostream::{print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    add_str, add_str_copy, add_string, add_string_copy, add_string_string, add_string_string_copy, string,
};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringHasSubstrMatcher, vector};
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::base::logging::check_ne;
use crate::src::common::globals::{
    CPP_HEAP_POINTER_SLOT_SIZE, EXTERNAL_POINTER_SLOT_SIZE, SYSTEM_POINTER_SIZE, TAGGED_SIZE, TRUSTED_POINTER_SIZE,
};
use crate::src::copies::lib::string::add_copy_string;
use crate::src::torque::source_positions::{LineAndColumn, SourceFileMap};
use crate::src::torque::torque_compiler::{TorqueCompilerOptions, TorqueCompilerResult, compile_torque};
use crate::src::torque::utils::{BottomOffset, Stack, StackRange};
use crate::test_::unittests::copies::lib::string::NPOS_STATIC;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    EndsWithMatcher, HasSubstrMatcher, has_substr_string,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_usize_usize;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, ends_with, has_substr, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest, assert_eq, assert_false,
    assert_ne_4, assert_true, assert_true_2, expect_eq_2, expect_ge_3, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info, temp_dir};
use crate::third_party::libc__::src::src::string::to_string;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// This is a simplified version of the basic Torque type definitions.
/// Some class types are replaced by abstact types to keep it self-contained and
/// small.
pub static TEST_TORQUE_PRELUDE: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"\ntype void;\ntype never;\n\ntype IntegerLiteral constexpr 'IntegerLiteral';\n\nnamespace torque_internal {\n  struct Reference<T: type> {\n    const object: HeapObject;\n    const offset: intptr;\n  }\n  type ConstReference<T : type> extends Reference<T>;\n  type MutableReference<T : type> extends ConstReference<T>;\n\n  type UninitializedHeapObject extends HeapObject;\n  macro DownCastForTorqueClass<T : type extends HeapObject>(o: HeapObject):\n      T labels _CastError {\n    return %RawDownCast<T>(o);\n  }\n  macro IsWithContext<T : type extends HeapObject>(o: HeapObject): bool {\n    return false;\n  }\n}\n\nnamespace torque_internal {\n  intrinsic %SizeOf<T: type>(): constexpr int31;\n  macro TimesSizeOf<T: type>(i: intptr): intptr {\n    return i * %SizeOf<T>();\n  }\n  struct Slice<T: type, Reference: type> {\n    macro AtIndex(index: intptr): Reference {\n      return unsafe::NewReference<T>(\n          this.object, this.offset + TimesSizeOf<T>(index));\n    }\n    const object: HeapObject;\n    const offset: intptr;\n    const length: intptr;\n  }\n  namespace unsafe {\n    macro NewReference<T: type>(object: HeapObject, offset: intptr): &T {\n      return %RawDownCast<&T>(Reference<T>{object: object, offset: offset});\n    }\n    macro NewMutableSlice<T: type>(\n        object: HeapObject, offset: intptr, length: intptr): MutableSlice<T> {\n      return %RawDownCast<MutableSlice<T>>(\n          Slice<T, &T>{object: object, offset: offset, length: length});\n    }\n    macro NewConstSlice<T: type>(\n        object: HeapObject, offset: intptr, length: intptr): ConstSlice<T> {\n      return %RawDownCast<ConstSlice<T>>(\n          Slice<T, const &T>{object: object, offset: offset, length: length});\n    }\n  }\n  intrinsic %IndexedFieldLength<T: type>(o: T, f: constexpr string): intptr;\n  intrinsic %FieldSlice<T: type, TSlice: type>(o: T, f: constexpr string):\n      TSlice;\n}\ntype MutableSlice<T : type> extends torque_internal::Slice<T, &T>;\ntype ConstSlice<T : type> extends torque_internal::Slice<T, const &T>;\n\ntype Tagged generates 'TNode<MaybeObject>' constexpr 'MaybeObject';\ntype StrongTagged extends Tagged\n    generates 'TNode<Object>' constexpr 'Object';\ntype Smi extends StrongTagged generates 'TNode<Smi>' constexpr 'Smi';\ntype WeakHeapObject extends Tagged;\ntype Weak<T : type extends HeapObject> extends WeakHeapObject;\ntype TaggedIndex extends StrongTagged;\ntype TaggedZeroPattern extends TaggedIndex;\n\n@abstract\n@doNotGenerateCppClass\nextern class HeapObject extends StrongTagged {\n  map: Map;\n}\ntype Map extends HeapObject generates 'TNode<Map>';\ntype Object = Smi | HeapObject;\ntype Number = Smi|HeapNumber;\ntype JSReceiver extends HeapObject generates 'TNode<JSReceiver>';\ntype JSObject extends JSReceiver generates 'TNode<JSObject>';\ntype int32 generates 'TNode<Int32T>' constexpr 'int32_t';\ntype uint32 generates 'TNode<Uint32T>' constexpr 'uint32_t';\ntype int31 extends int32\n    generates 'TNode<Int32T>' constexpr 'int31_t';\ntype uint31 extends uint32\n    generates 'TNode<Uint32T>' constexpr 'uint31_t';\ntype int16 extends int31\n    generates 'TNode<Int16T>' constexpr 'int16_t';\ntype uint16 extends uint31\n    generates 'TNode<Uint16T>' constexpr 'uint16_t';\ntype int8 extends int16 generates 'TNode<Int8T>' constexpr 'int8_t';\ntype uint8 extends uint16\n    generates 'TNode<Uint8T>' constexpr 'uint8_t';\ntype int64 generates 'TNode<Int64T>' constexpr 'int64_t';\ntype uint64 generates 'TNode<UInt64T>' constexpr 'uint64_t';\ntype intptr generates 'TNode<IntPtrT>' constexpr 'intptr_t';\ntype uintptr generates 'TNode<UintPtrT>' constexpr 'uintptr_t';\ntype float32 generates 'TNode<Float32T>' constexpr 'float';\ntype float64 generates 'TNode<Float64T>' constexpr 'double';\ntype bool generates 'TNode<BoolT>' constexpr 'bool';\ntype bint generates 'TNode<BInt>' constexpr 'BInt';\ntype string constexpr 'const char*';\ntype RawPtr generates 'TNode<RawPtrT>' constexpr 'void*';\ntype ExternalPointer\n    generates 'TNode<ExternalPointerT>' constexpr 'ExternalPointer_t';\ntype CppHeapPointer\n    generates 'TNode<CppHeapPointerT>' constexpr 'CppHeapPointer_t';\ntype TrustedPointer\n    generates 'TNode<TrustedPointerT>' constexpr 'TrustedPointer_t';\ntype ProtectedPointer extends Tagged;\ntype InstructionStream extends HeapObject generates 'TNode<InstructionStream>';\ntype BuiltinPtr extends Smi generates 'TNode<BuiltinPtr>';\ntype Context extends HeapObject generates 'TNode<Context>';\ntype NativeContext extends Context;\ntype SmiTagged<T : type extends uint31> extends Smi;\ntype String extends HeapObject;\ntype HeapNumber extends HeapObject;\ntype FixedArrayBase extends HeapObject;\ntype Lazy<T: type>;\n\nstruct float64_or_undefined_or_hole {\n  is_undefined: bool;\n  is_hole: bool;\n  value: float64;\n}\n\nextern operator '+' macro IntPtrAdd(intptr, intptr): intptr;\nextern operator '*' macro IntPtrMul(intptr, intptr): intptr;\nextern operator '!' macro Word32BinaryNot(bool): bool;\nextern operator '==' macro Word32Equal(int32, int32): bool;\n\nintrinsic %FromConstexpr<To: type, From: type>(b: From): To;\nmacro Convert<To: type, From: type>(i: From): To;\nextern macro SmiUntag(Smi): intptr;\nConvert<intptr, Smi>(s: Smi): intptr {\n  return SmiUntag(s);\n}\nConvert<intptr, intptr>(i: intptr): intptr {\n  return i;\n}\nConvert<intptr, constexpr int31>(i: constexpr int31): intptr {\n  return %FromConstexpr<intptr>(i);\n}\nintrinsic %RawDownCast<To: type, From: type>(x: From): To;\nintrinsic %RawConstexprCast<To: type, From: type>(f: From): To;\nextern macro SmiConstant(constexpr Smi): Smi;\nextern macro TaggedToSmi(Object): Smi\n    labels CastError;\nextern macro TaggedToHeapObject(Object): HeapObject\n    labels CastError;\nextern macro Float64SilenceNaN(float64): float64;\n\nextern macro IntPtrConstant(constexpr int31): intptr;\nextern macro ConstexprIntegerLiteralToInt32(constexpr IntegerLiteral): constexpr int32;\nextern macro SmiFromInt32(int32): Smi;\n\nmacro FromConstexpr<To: type, From: type>(o: From): To;\nFromConstexpr<Smi, constexpr Smi>(s: constexpr Smi): Smi {\n  return SmiConstant(s);\n}\nFromConstexpr<Smi, constexpr int31>(s: constexpr int31): Smi {\n  return %FromConstexpr<Smi>(s);\n}\nFromConstexpr<intptr, constexpr int31>(i: constexpr int31): intptr {\n  return IntPtrConstant(i);\n}\nFromConstexpr<intptr, constexpr intptr>(i: constexpr intptr): intptr {\n  return %FromConstexpr<intptr>(i);\n}\nFromConstexpr<intptr, constexpr IntegerLiteral>(\n    i: constexpr IntegerLiteral): intptr {\n  return %FromConstexpr<intptr>(i);\n}\nextern macro BoolConstant(constexpr bool): bool;\nFromConstexpr<bool, constexpr bool>(b: constexpr bool): bool {\n  return BoolConstant(b);\n}\nFromConstexpr<int32, constexpr int31>(i: constexpr int31): int32 {\n  return %FromConstexpr<int32>(i);\n}\nFromConstexpr<int32, constexpr int32>(i: constexpr int32): int32 {\n  return %FromConstexpr<int32>(i);\n}\nFromConstexpr<int32, constexpr IntegerLiteral>(i: constexpr IntegerLiteral): int32 {\n  return FromConstexpr<int32>(ConstexprIntegerLiteralToInt32(i));\n}\nFromConstexpr<Smi, constexpr IntegerLiteral>(i: constexpr IntegerLiteral): Smi {\n  return SmiFromInt32(FromConstexpr<int32>(i));\n}\n\nmacro Cast<A : type extends Object>(implicit context: Context)(o: Object): A\n    labels CastError {\n  return Cast<A>(TaggedToHeapObject(o) otherwise CastError)\n      otherwise CastError;\n}\nmacro Cast<A : type extends HeapObject>(o: HeapObject): A\n    labels CastError;\nCast<Smi>(o: Object): Smi\n    labels CastError {\n  return TaggedToSmi(o) otherwise CastError;\n}\n".as_ptr()));

pub unsafe fn test_compile_torque(ret: Ptr<TorqueCompilerResult>, source: Ptr<string>) {
    rt::object!(options = TorqueCompilerOptions::construct());
    options.output_directory.assign_str_2(Ptr::new(rt::EMPTY.as_ptr()));
    options.m().collect_language_server_data = false;
    options.m().force_assert_statements = false;
    options.v8_root.assign_str_2(c".".p());
    {
        rt::object!(string, t = add_str_copy(*TEST_TORQUE_PRELUDE.p(), source));
        source.assign_move(t);
    }
    rt::object!(t = TorqueCompilerOptions::construct_copy(options));
    compile_torque(ret, source, t);
}

pub unsafe fn expect_successful_compilation(source: Ptr<string>) {
    rt::object!(
        TorqueCompilerResult,
        result = test_compile_torque(Ptr::to(&mut rt::scoped(string::new_move(source)).0))
    );
    rt::scoped!(vector<string, allocator<string>>, messages = vector::<string, allocator<string>>::new());
    for message in rt::each(result.messages.begin_mut().__i, result.messages.end_mut().__i) {
        messages.push_back_copy_3(message.message.p());
    }
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_vector::<string>(c"messages".p(), c"std::vector<std::string>{}".p(), messages.p(), Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0)));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                243,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub unsafe fn expect_failing_compilation(source: Ptr<string>, message_patterns: Ptr<VectorStringHasSubstrMatcher>) {
    rt::object!(
        TorqueCompilerResult,
        result = test_compile_torque(Ptr::to(&mut rt::scoped(string::new_move(source)).0))
    );
    assert_false!(
        result.messages.empty(),
        c"../../test/unittests/torque/torque-unittest.cc",
        c"result.messages.empty()",
        254
    );
    expect_ge_3!(
        Ptr::to(&mut result.messages.size()),
        Ptr::to(&mut message_patterns.size()),
        c"result.messages.size()",
        c"message_patterns.size()",
        c"../../test/unittests/torque/torque-unittest.cc",
        255
    );
    let mut limit = message_patterns.size();
    if result.messages.size() < limit {
        limit = result.messages.size();
    }
    for i in 0..limit {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::scoped!(
                    PolymorphicMatcher<HasSubstrMatcher>,
                    t = PolymorphicMatcher::new_copy(message_patterns.index_mut(i).first.p())
                );
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t.p())
                );
                t_2.call_string::<false>(
                    gtest_ar.p(),
                    c"result.messages[i].message".p(),
                    result.messages.index_mut(i).message.p(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".p(),
                        261,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if message_patterns.index_mut(i).second.ne(Ptr::to(&mut LineAndColumn::invalid())) {
            let actual = result.messages.index_mut(i).position;
            expect_true!(
                actual.base.has_value_2(),
                c"../../test/unittests/torque/torque-unittest.cc",
                c"actual.has_value()",
                264
            );
            expect_eq_2!(
                actual.arrow_mut_2().start.p(),
                message_patterns.index_mut(i).second.p(),
                LineAndColumn,
                LineAndColumn,
                c"actual->start",
                c"message_patterns[i].second",
                c"../../test/unittests/torque/torque-unittest.cc",
                265
            );
        }
    }
}

pub unsafe fn expect_failing_compilation_string(
    source: Ptr<string>,
    message_pattern: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
) {
    expect_failing_compilation(
        Ptr::to(&mut rt::scoped(string::new_copy(source)).0),
        Ptr::to(
            &mut rt::scoped(VectorStringHasSubstrMatcher::from_initializer_list_initializer_list(initializer_list::<
                pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
            >::of(
                &rt::scoped([
                    pair::<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>::with_u1_string_polymorphic_matcher(
                        message_pattern,
                        Ptr::to(&mut LineAndColumn::invalid()),
                    ),
                ])
                .0,
            )))
            .0,
        ),
    );
}

// TODO(almuthanna): the definition of this function is skipped on Fuchsia
// because it causes an 'unused function' exception upon buidling gn
// Ticket: https://crbug.com/1028617

pub unsafe fn count_prelude_lines() -> i32 {
    if *COUNT_PRELUDE_LINES_RESULT.p() == -1 {
        rt::scoped!(string, prelude = string::with_value(*TEST_TORQUE_PRELUDE.p(), rt::zeroed!(allocator<i8>)));
        *COUNT_PRELUDE_LINES_RESULT.p().m() =
            count::<_, Ptr<i8>>(prelude.begin_mut(), prelude.end_mut(), Ptr::to(&mut (b'\n' as i8))) as i32;
    }
    *COUNT_PRELUDE_LINES_RESULT.p()
}

pub static COUNT_PRELUDE_LINES_RESULT: rt::Global<i32> = rt::Global::new(-1);

// TODO(almuthanna): the definition of this function is skipped on Fuchsia
// because it causes an 'unused function' exception upon buidling gn
// Ticket: https://crbug.com/1028617

pub unsafe fn substr_tester(
    ret: Ptr<pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>>,
    message: Ptr<string>,
    line: i32,
    col: i32,
) {
    // Change line and column from 1-based to 0-based.
    *ret.m() = {
        rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t = has_substr_string(message));
        pair::with_u1_7(
            t,
            Ptr::to(&mut LineAndColumn::with_unknown_offset(
                line.wrapping_add(count_prelude_lines()).wrapping_sub(1),
                col.wrapping_sub(1),
            )),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorquePreludeTest {
    pub base: Test,
}

rt::derives!(TorquePreludeTest, base: Test);

impl TorquePreludeTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(
            &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0,
        ));
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"Prelude".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    312,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                312,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                312,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorquePreludeTest>(
                    TestFactoryImpl::<TorquePreludeTest>::new_torque_prelude_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorquePreludeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_PRELUDE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TorquePreludeTestVtable {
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
pub struct TorqueStackDeleteRangeTest {
    pub base: Test,
}

rt::derives!(TorqueStackDeleteRangeTest, base: Test);

impl TorqueStackDeleteRangeTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(Stack<i32>, stack = Stack::<i32>::from_i32(initializer_list::<i32>::of(&[1, 2, 3, 4, 5, 6, 7])));
        stack.delete_range_i32(StackRange::new(BottomOffset { offset: 2 }, BottomOffset { offset: 4 }));
        rt::scoped!(Stack<i32>, result = Stack::<i32>::from_i32(initializer_list::<i32>::of(&[1, 2, 5, 6, 7])));
        assert_true_2!(
            stack.eq(result.p()),
            c"../../test/unittests/torque/torque-unittest.cc",
            c"stack == result",
            318
        );
    }
}

pub static TORQUE_STACK_DELETE_RANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_stack_delete_range_test_test_info() {
    *TORQUE_STACK_DELETE_RANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"StackDeleteRange".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    314,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                314,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                314,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueStackDeleteRangeTest>(
                    TestFactoryImpl::<TorqueStackDeleteRangeTest>::new_torque_stack_delete_range_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueStackDeleteRangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_STACK_DELETE_RANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TorqueStackDeleteRangeTestVtable {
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
pub struct TorqueTypeNamingConventionLintErrorTest {
    pub base: Test,
}

rt::derives!(TorqueTypeNamingConventionLintErrorTest, base: Test);

impl TorqueTypeNamingConventionLintErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            string,
            t = string::with_value(c"\n    type foo generates 'TNode<Foo>';\n  ".p(), rt::zeroed!(allocator<i8>))
        );
        rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t_2 = has_substr::<6>(Ptr::new(rt::literal(b"\"foo\"\0"))));
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_TYPE_NAMING_CONVENTION_LINT_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_type_naming_convention_lint_error_test_test_info() {
    *TORQUE_TYPE_NAMING_CONVENTION_LINT_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"TypeNamingConventionLintError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 322)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 322), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 322), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueTypeNamingConventionLintErrorTest>(TestFactoryImpl::<TorqueTypeNamingConventionLintErrorTest>::new_torque_type_naming_convention_lint_error_test())).0).release().cast())
    };
}

impl TorqueTypeNamingConventionLintErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_TYPE_NAMING_CONVENTION_LINT_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueTypeNamingConventionLintErrorTestVtable {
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
pub struct TorqueStructNamingConventionLintErrorTest {
    pub base: Test,
}

rt::derives!(TorqueStructNamingConventionLintErrorTest, base: Test);

impl TorqueStructNamingConventionLintErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"\n    struct foo {}\n  ".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t_2 = has_substr::<6>(Ptr::new(rt::literal(b"\"foo\"\0"))));
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_STRUCT_NAMING_CONVENTION_LINT_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_struct_naming_convention_lint_error_test_test_info() {
    *TORQUE_STRUCT_NAMING_CONVENTION_LINT_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"StructNamingConventionLintError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 329)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 329), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 329), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueStructNamingConventionLintErrorTest>(TestFactoryImpl::<TorqueStructNamingConventionLintErrorTest>::new_torque_struct_naming_convention_lint_error_test())).0).release().cast())
    };
}

impl TorqueStructNamingConventionLintErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_STRUCT_NAMING_CONVENTION_LINT_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueStructNamingConventionLintErrorTestVtable {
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
pub struct TorqueClassDefinitionTest {
    pub base: Test,
}

rt::derives!(TorqueClassDefinitionTest, base: Test);

impl TorqueClassDefinitionTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n    extern class TestClassWithAllTypes extends HeapObject {\n      a: int8;\n      b: uint8;\n      b2: uint8;\n      b3: uint8;\n      c: int16;\n      d: uint16;\n      e: int32;\n      f: uint32;\n      g: RawPtr;\n      h: intptr;\n      i: uintptr;\n    }\n\n    @export\n    macro TestClassWithAllTypesLoadsAndStores(\n        t: TestClassWithAllTypes, r: RawPtr, v1: int8, v2: uint8, v3: int16,\n        v4: uint16, v5: int32, v6: uint32, v7: intptr, v8: uintptr): void {\n      t.a = v1;\n      t.b = v2;\n      t.c = v3;\n      t.d = v4;\n      t.e = v5;\n      t.f = v6;\n      t.g = r;\n      t.h = v7;\n      t.i = v8;\n      t.a = t.a;\n      t.b = t.b;\n      t.c = t.c;\n      t.d = t.d;\n      t.e = t.e;\n      t.f = t.f;\n      t.g = t.g;\n      t.h = t.h;\n      t.i = t.i;\n    }\n  ".p(), rt::zeroed!(allocator<i8>))).0));
    }
}

pub static TORQUE_CLASS_DEFINITION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_class_definition_test_test_info() {
    *TORQUE_CLASS_DEFINITION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"ClassDefinition".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    336,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                336,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                336,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueClassDefinitionTest>(TestFactoryImpl::<
                    TorqueClassDefinitionTest,
                >::new_torque_class_definition_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueClassDefinitionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_CLASS_DEFINITION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TorqueClassDefinitionTestVtable {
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
pub struct TorqueTypeDeclarationOrderTest {
    pub base: Test,
}

rt::derives!(TorqueTypeDeclarationOrderTest, base: Test);

impl TorqueTypeDeclarationOrderTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n    type Baztype = Foo | FooType;\n\n    @abstract\n    extern class Foo extends HeapObject {\n      fooField: FooType;\n    }\n\n    extern class Bar extends Foo {\n      barField: Bartype;\n      bazfield: Baztype;\n    }\n\n    type Bartype = FooType;\n\n    type FooType = Smi | Bar;\n  ".p(), rt::zeroed!(allocator<i8>))).0));
    }
}

pub static TORQUE_TYPE_DECLARATION_ORDER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_type_declaration_order_test_test_info() {
    *TORQUE_TYPE_DECLARATION_ORDER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeDeclarationOrder".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    378,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                378,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                378,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueTypeDeclarationOrderTest>(
                    TestFactoryImpl::<TorqueTypeDeclarationOrderTest>::new_torque_type_declaration_order_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueTypeDeclarationOrderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_TYPE_DECLARATION_ORDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TorqueTypeDeclarationOrderTestVtable {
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

// TODO(almuthanna): These tests were skipped because they cause a crash when
// they are ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueConditionalFieldsTest {
    pub base: Test,
}

rt::derives!(TorqueConditionalFieldsTest, base: Test);

impl TorqueConditionalFieldsTest {
    pub unsafe fn test_body(&self) {
        // This class should throw alignment errors if @if decorators aren't
        // working.
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n  extern class PreprocessingTest extends HeapObject {\n    @if(FALSE_FOR_TESTING) a: int8;\n    @if(TRUE_FOR_TESTING) a: int16;\n    b: int16;\n    d: int32;\n    @ifnot(TRUE_FOR_TESTING) e: int8;\n    @ifnot(FALSE_FOR_TESTING) f: int16;\n    g: int16;\n    h: int32;\n  }\n  ".p(), rt::zeroed!(allocator<i8>))).0));
        rt::scoped!(string, t = string::with_value(c"\n  extern class PreprocessingTest extends HeapObject {\n    @if(TRUE_FOR_TESTING) a: int8;\n    @if(FALSE_FOR_TESTING) a: int16;\n    b: int16;\n    d: int32;\n    @ifnot(FALSE_FOR_TESTING) e: int8;\n    @ifnot(TRUE_FOR_TESTING) f: int16;\n    g: int16;\n    h: int32;\n  }\n  ".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t_2 = has_substr::<8>(Ptr::new(rt::literal(b"aligned\0"))));
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_CONDITIONAL_FIELDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_conditional_fields_test_test_info() {
    *TORQUE_CONDITIONAL_FIELDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"ConditionalFields".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    402,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                402,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                402,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueConditionalFieldsTest>(
                    TestFactoryImpl::<TorqueConditionalFieldsTest>::new_torque_conditional_fields_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueConditionalFieldsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_CONDITIONAL_FIELDS_TEST_VTABLE));
        // TODO(almuthanna): These tests were skipped because they cause a crash when
        // they are ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TorqueConditionalFieldsTestVtable {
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
pub struct TorqueConstexprLetBindingDoesNotCrashTest {
    pub base: Test,
}

rt::derives!(TorqueConstexprLetBindingDoesNotCrashTest, base: Test);

impl TorqueConstexprLetBindingDoesNotCrashTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            string,
            t = string::with_value(
                c"@export macro FooBar(): void { let foo = 0; check(foo >= 0); }".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(
            PolymorphicMatcher<HasSubstrMatcher>,
            t_2 = has_substr::<48>(Ptr::new(rt::literal(b"Use 'const' instead of 'let' for variable 'foo'\0")))
        );
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_CONSTEXPR_LET_BINDING_DOES_NOT_CRASH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_constexpr_let_binding_does_not_crash_test_test_info() {
    *TORQUE_CONSTEXPR_LET_BINDING_DOES_NOT_CRASH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"ConstexprLetBindingDoesNotCrash".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 432)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 432), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 432), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueConstexprLetBindingDoesNotCrashTest>(TestFactoryImpl::<TorqueConstexprLetBindingDoesNotCrashTest>::new_torque_constexpr_let_binding_does_not_crash_test())).0).release().cast())
    };
}

impl TorqueConstexprLetBindingDoesNotCrashTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_CONSTEXPR_LET_BINDING_DOES_NOT_CRASH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueConstexprLetBindingDoesNotCrashTestVtable {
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
pub struct TorqueFailedImplicitCastFromConstexprDoesNotCrashTest {
    pub base: Test,
}

rt::derives!(TorqueFailedImplicitCastFromConstexprDoesNotCrashTest, base: Test);

impl TorqueFailedImplicitCastFromConstexprDoesNotCrashTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"\n    extern enum SomeEnum {\n      kValue,\n      ...\n    }\n    macro Foo(): void {\n      Bar(SomeEnum::kValue);\n    }\n    macro Bar<T: type>(value: T): void {}\n  ".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(
            PolymorphicMatcher<HasSubstrMatcher>,
            t_2 = has_substr::<65>(Ptr::new(rt::literal(
                b"Cannot find non-constexpr type corresponding to constexpr kValue\0"
            )))
        );
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_FAILED_IMPLICIT_CAST_FROM_CONSTEXPR_DOES_NOT_CRASH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_failed_implicit_cast_from_constexpr_does_not_crash_test_test_info() {
    *TORQUE_FAILED_IMPLICIT_CAST_FROM_CONSTEXPR_DOES_NOT_CRASH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"FailedImplicitCastFromConstexprDoesNotCrash".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 438)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 438), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 438), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueFailedImplicitCastFromConstexprDoesNotCrashTest>(TestFactoryImpl::<TorqueFailedImplicitCastFromConstexprDoesNotCrashTest>::new_torque_failed_implicit_cast_from_constexpr_does_not_crash_test())).0).release().cast())
    };
}

impl TorqueFailedImplicitCastFromConstexprDoesNotCrashTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_FAILED_IMPLICIT_CAST_FROM_CONSTEXPR_DOES_NOT_CRASH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueFailedImplicitCastFromConstexprDoesNotCrashTestVtable {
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
pub struct TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest {
    pub base: Test,
}

rt::derives!(TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest, base: Test);

impl TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            string,
            t = string::with_value(
                c"\n    @export macro Foo(): void {\n      let __x;\n    }\n  ".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(
            PolymorphicMatcher<HasSubstrMatcher>,
            t_2 = has_substr::<12>(Ptr::new(rt::literal(b"Lexer Error\0")))
        );
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_DOUBLE_UNDER_SCORE_PREFIX_ILLEGAL_FOR_IDENTIFIERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_double_under_score_prefix_illegal_for_identifiers_test_test_info() {
    *TORQUE_DOUBLE_UNDER_SCORE_PREFIX_ILLEGAL_FOR_IDENTIFIERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"DoubleUnderScorePrefixIllegalForIdentifiers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 454)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 454), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 454), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueDoubleUnderScorePrefixIllegalForIdentifiersTest>(TestFactoryImpl::<TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest>::new_torque_double_under_score_prefix_illegal_for_identifiers_test())).0).release().cast())
    };
}

impl TorqueDoubleUnderScorePrefixIllegalForIdentifiersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_DOUBLE_UNDER_SCORE_PREFIX_ILLEGAL_FOR_IDENTIFIERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueDoubleUnderScorePrefixIllegalForIdentifiersTestVtable {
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
pub struct TorqueUnusedLetBindingLintErrorTest {
    pub base: Test,
}

rt::derives!(TorqueUnusedLetBindingLintErrorTest, base: Test);

impl TorqueUnusedLetBindingLintErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            string,
            t = string::with_value(
                c"\n    @export macro Foo(y: Smi): void {\n      let x: Smi = y;\n    }\n  ".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(
            PolymorphicMatcher<HasSubstrMatcher>,
            t_2 = has_substr::<28>(Ptr::new(rt::literal(b"Variable 'x' is never used.\0")))
        );
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_UNUSED_LET_BINDING_LINT_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_unused_let_binding_lint_error_test_test_info() {
    *TORQUE_UNUSED_LET_BINDING_LINT_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"UnusedLetBindingLintError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 464)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 464), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 464), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueUnusedLetBindingLintErrorTest>(TestFactoryImpl::<TorqueUnusedLetBindingLintErrorTest>::new_torque_unused_let_binding_lint_error_test())).0).release().cast())
    };
}

impl TorqueUnusedLetBindingLintErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_UNUSED_LET_BINDING_LINT_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueUnusedLetBindingLintErrorTestVtable {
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
pub struct TorqueUnderscorePrefixSilencesUnusedWarningTest {
    pub base: Test,
}

rt::derives!(TorqueUnderscorePrefixSilencesUnusedWarningTest, base: Test);

impl TorqueUnderscorePrefixSilencesUnusedWarningTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"\n    @export macro Foo(y: Smi): void {\n      let _x: Smi = y;\n    }\n  ".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
    }
}

pub static TORQUE_UNDERSCORE_PREFIX_SILENCES_UNUSED_WARNING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_underscore_prefix_silences_unused_warning_test_test_info() {
    *TORQUE_UNDERSCORE_PREFIX_SILENCES_UNUSED_WARNING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"UnderscorePrefixSilencesUnusedWarning".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 473)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 473), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 473), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueUnderscorePrefixSilencesUnusedWarningTest>(TestFactoryImpl::<TorqueUnderscorePrefixSilencesUnusedWarningTest>::new_torque_underscore_prefix_silences_unused_warning_test())).0).release().cast())
    };
}

impl TorqueUnderscorePrefixSilencesUnusedWarningTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_UNDERSCORE_PREFIX_SILENCES_UNUSED_WARNING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueUnderscorePrefixSilencesUnusedWarningTestVtable {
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

// TODO(almuthanna): This test was skipped because it causes a crash when it is
// ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUsingUnderscorePrefixedIdentifierErrorTest {
    pub base: Test,
}

rt::derives!(TorqueUsingUnderscorePrefixedIdentifierErrorTest, base: Test);

impl TorqueUsingUnderscorePrefixedIdentifierErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            string,
            t = string::with_value(
                c"\n    @export macro Foo(y: Smi): void {\n      let _x: Smi = y;\n      check(_x == y);\n    }\n  "
                    .p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(
            PolymorphicMatcher<HasSubstrMatcher>,
            t_2 = has_substr::<25>(Ptr::new(rt::literal(b"Trying to reference '_x'\0")))
        );
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_USING_UNDERSCORE_PREFIXED_IDENTIFIER_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_using_underscore_prefixed_identifier_error_test_test_info() {
    *TORQUE_USING_UNDERSCORE_PREFIXED_IDENTIFIER_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"UsingUnderscorePrefixedIdentifierError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 485)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 485), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 485), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueUsingUnderscorePrefixedIdentifierErrorTest>(TestFactoryImpl::<TorqueUsingUnderscorePrefixedIdentifierErrorTest>::new_torque_using_underscore_prefixed_identifier_error_test())).0).release().cast())
    };
}

impl TorqueUsingUnderscorePrefixedIdentifierErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_USING_UNDERSCORE_PREFIXED_IDENTIFIER_ERROR_TEST_VTABLE));
        // TODO(almuthanna): This test was skipped because it causes a crash when it is
        // ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueUsingUnderscorePrefixedIdentifierErrorTestVtable {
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
pub struct TorqueUnusedArgumentLintErrorTest {
    pub base: Test,
}

rt::derives!(TorqueUnusedArgumentLintErrorTest, base: Test);

impl TorqueUnusedArgumentLintErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            string,
            t = string::with_value(c"\n    @export macro Foo(x: Smi): void {}\n  ".p(), rt::zeroed!(allocator<i8>))
        );
        rt::object!(
            PolymorphicMatcher<HasSubstrMatcher>,
            t_2 = has_substr::<28>(Ptr::new(rt::literal(b"Variable 'x' is never used.\0")))
        );
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_UNUSED_ARGUMENT_LINT_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_unused_argument_lint_error_test_test_info() {
    *TORQUE_UNUSED_ARGUMENT_LINT_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"UnusedArgumentLintError".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    496,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                496,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                496,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueUnusedArgumentLintErrorTest>(
                    TestFactoryImpl::<TorqueUnusedArgumentLintErrorTest>::new_torque_unused_argument_lint_error_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueUnusedArgumentLintErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_UNUSED_ARGUMENT_LINT_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueUnusedArgumentLintErrorTestVtable {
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
pub struct TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest {
    pub base: Test,
}

rt::derives!(TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest, base: Test);

impl TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"\n    @export macro Foo(_y: Smi): void {}\n  ".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
    }
}

pub static TORQUE_USING_UNDERSCORE_PREFIXED_ARGUMENT_SILENCES_WARNING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_using_underscore_prefixed_argument_silences_warning_test_test_info() {
    *TORQUE_USING_UNDERSCORE_PREFIXED_ARGUMENT_SILENCES_WARNING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"UsingUnderscorePrefixedArgumentSilencesWarning".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 503)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 503), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 503), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueUsingUnderscorePrefixedArgumentSilencesWarningTest>(TestFactoryImpl::<TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest>::new_torque_using_underscore_prefixed_argument_silences_warning_test())).0).release().cast())
    };
}

impl TorqueUsingUnderscorePrefixedArgumentSilencesWarningTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_USING_UNDERSCORE_PREFIXED_ARGUMENT_SILENCES_WARNING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueUsingUnderscorePrefixedArgumentSilencesWarningTestVtable {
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
pub struct TorqueUnusedLabelLintErrorTest {
    pub base: Test,
}

rt::derives!(TorqueUnusedLabelLintErrorTest, base: Test);

impl TorqueUnusedLabelLintErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            string,
            t = string::with_value(
                c"\n    @export macro Foo(): void labels Bar {}\n  ".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(
            PolymorphicMatcher<HasSubstrMatcher>,
            t_2 = has_substr::<27>(Ptr::new(rt::literal(b"Label 'Bar' is never used.\0")))
        );
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_UNUSED_LABEL_LINT_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_unused_label_lint_error_test_test_info() {
    *TORQUE_UNUSED_LABEL_LINT_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"UnusedLabelLintError".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    509,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                509,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                509,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueUnusedLabelLintErrorTest>(
                    TestFactoryImpl::<TorqueUnusedLabelLintErrorTest>::new_torque_unused_label_lint_error_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueUnusedLabelLintErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_UNUSED_LABEL_LINT_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TorqueUnusedLabelLintErrorTestVtable {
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
pub struct TorqueUsingUnderScorePrefixLabelSilencesWarningTest {
    pub base: Test,
}

rt::derives!(TorqueUsingUnderScorePrefixLabelSilencesWarningTest, base: Test);

impl TorqueUsingUnderScorePrefixLabelSilencesWarningTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"\n    @export macro Foo(): void labels _Bar {}\n  ".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
    }
}

pub static TORQUE_USING_UNDER_SCORE_PREFIX_LABEL_SILENCES_WARNING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_using_under_score_prefix_label_silences_warning_test_test_info() {
    *TORQUE_USING_UNDER_SCORE_PREFIX_LABEL_SILENCES_WARNING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"UsingUnderScorePrefixLabelSilencesWarning".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 516)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 516), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 516), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueUsingUnderScorePrefixLabelSilencesWarningTest>(TestFactoryImpl::<TorqueUsingUnderScorePrefixLabelSilencesWarningTest>::new_torque_using_under_score_prefix_label_silences_warning_test())).0).release().cast())
    };
}

impl TorqueUsingUnderScorePrefixLabelSilencesWarningTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_USING_UNDER_SCORE_PREFIX_LABEL_SILENCES_WARNING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueUsingUnderScorePrefixLabelSilencesWarningTestVtable {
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
pub struct TorqueNoUnusedWarningForImplicitArgumentsTest {
    pub base: Test,
}

rt::derives!(TorqueNoUnusedWarningForImplicitArgumentsTest, base: Test);

impl TorqueNoUnusedWarningForImplicitArgumentsTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"\n    @export macro Foo(implicit c: Context, r: JSReceiver)(): void {}\n  ".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
    }
}

pub static TORQUE_NO_UNUSED_WARNING_FOR_IMPLICIT_ARGUMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_no_unused_warning_for_implicit_arguments_test_test_info() {
    *TORQUE_NO_UNUSED_WARNING_FOR_IMPLICIT_ARGUMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"NoUnusedWarningForImplicitArguments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 522)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 522), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 522), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueNoUnusedWarningForImplicitArgumentsTest>(TestFactoryImpl::<TorqueNoUnusedWarningForImplicitArgumentsTest>::new_torque_no_unused_warning_for_implicit_arguments_test())).0).release().cast())
    };
}

impl TorqueNoUnusedWarningForImplicitArgumentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_NO_UNUSED_WARNING_FOR_IMPLICIT_ARGUMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueNoUnusedWarningForImplicitArgumentsTestVtable {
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
pub struct TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest {
    pub base: Test,
}

rt::derives!(TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest, base: Test);

impl TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"\n    @export macro Foo(x: bool): void {\n      dcheck(x);\n    }\n  ".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
    }
}

pub static TORQUE_NO_UNUSED_WARNING_FOR_VARIABLES_ONLY_USED_IN_DCHECKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_no_unused_warning_for_variables_only_used_in_dchecks_test_test_info() {
    *TORQUE_NO_UNUSED_WARNING_FOR_VARIABLES_ONLY_USED_IN_DCHECKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"NoUnusedWarningForVariablesOnlyUsedInDchecks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 528)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 528), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 528), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest>(TestFactoryImpl::<TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest>::new_torque_no_unused_warning_for_variables_only_used_in_dchecks_test())).0).release().cast())
    };
}

impl TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_NO_UNUSED_WARNING_FOR_VARIABLES_ONLY_USED_IN_DCHECKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueNoUnusedWarningForVariablesOnlyUsedInDchecksTestVtable {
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

// TODO(almuthanna): This test was skipped because it causes a crash when it is
// ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueImportNonExistentFileTest {
    pub base: Test,
}

rt::derives!(TorqueImportNonExistentFileTest, base: Test);

impl TorqueImportNonExistentFileTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"import \"foo/bar.tq\"".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(
            PolymorphicMatcher<HasSubstrMatcher>,
            t_2 = has_substr::<29>(Ptr::new(rt::literal(b"File 'foo/bar.tq' not found.\0")))
        );
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_IMPORT_NON_EXISTENT_FILE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_import_non_existent_file_test_test_info() {
    *TORQUE_IMPORT_NON_EXISTENT_FILE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"ImportNonExistentFile".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    540,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                540,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                540,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueImportNonExistentFileTest>(
                    TestFactoryImpl::<TorqueImportNonExistentFileTest>::new_torque_import_non_existent_file_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueImportNonExistentFileTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_IMPORT_NON_EXISTENT_FILE_TEST_VTABLE));
        // TODO(almuthanna): This test was skipped because it causes a crash when it is
        // ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueImportNonExistentFileTestVtable {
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
pub struct TorqueLetShouldBeConstLintErrorTest {
    pub base: Test,
}

rt::derives!(TorqueLetShouldBeConstLintErrorTest, base: Test);

impl TorqueLetShouldBeConstLintErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            string,
            t = string::with_value(
                c"\n    @export macro Foo(y: Smi): Smi {\n      let x: Smi = y;\n      return x;\n    }".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(
            PolymorphicMatcher<HasSubstrMatcher>,
            t_2 = has_substr::<35>(Ptr::new(rt::literal(b"Variable 'x' is never assigned to.\0")))
        );
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_LET_SHOULD_BE_CONST_LINT_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_let_should_be_const_lint_error_test_test_info() {
    *TORQUE_LET_SHOULD_BE_CONST_LINT_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"LetShouldBeConstLintError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 546)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 546), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 546), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLetShouldBeConstLintErrorTest>(TestFactoryImpl::<TorqueLetShouldBeConstLintErrorTest>::new_torque_let_should_be_const_lint_error_test())).0).release().cast())
    };
}

impl TorqueLetShouldBeConstLintErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LET_SHOULD_BE_CONST_LINT_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLetShouldBeConstLintErrorTestVtable {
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
pub struct TorqueLetShouldBeConstIsSkippedForStructsTest {
    pub base: Test,
}

rt::derives!(TorqueLetShouldBeConstIsSkippedForStructsTest, base: Test);

impl TorqueLetShouldBeConstIsSkippedForStructsTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n    struct Foo{ a: Smi; }\n    @export macro Bar(x: Smi): Foo {\n      let foo = Foo{a: x};\n      return foo;\n    }\n  ".p(), rt::zeroed!(allocator<i8>))).0));
    }
}

pub static TORQUE_LET_SHOULD_BE_CONST_IS_SKIPPED_FOR_STRUCTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_let_should_be_const_is_skipped_for_structs_test_test_info() {
    *TORQUE_LET_SHOULD_BE_CONST_IS_SKIPPED_FOR_STRUCTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"LetShouldBeConstIsSkippedForStructs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 555)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 555), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 555), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLetShouldBeConstIsSkippedForStructsTest>(TestFactoryImpl::<TorqueLetShouldBeConstIsSkippedForStructsTest>::new_torque_let_should_be_const_is_skipped_for_structs_test())).0).release().cast())
    };
}

impl TorqueLetShouldBeConstIsSkippedForStructsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LET_SHOULD_BE_CONST_IS_SKIPPED_FOR_STRUCTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLetShouldBeConstIsSkippedForStructsTestVtable {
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

// TODO(almuthanna): These tests were skipped because they cause a crash when
// they are ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueGenericAbstractTypeTest {
    pub base: Test,
}

rt::derives!(TorqueGenericAbstractTypeTest, base: Test);

impl TorqueGenericAbstractTypeTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n    type Foo<T: type> extends HeapObject;\n    extern macro F1(HeapObject): void;\n    macro F2<T: type>(x: Foo<T>): void {\n      F1(x);\n    }\n    @export\n    macro F3(a: Foo<Smi>, b: Foo<HeapObject>): void {\n      F2(a);\n      F2(b);\n    }\n  ".p(), rt::zeroed!(allocator<i8>))).0));
        {
            rt::scoped!(string, t = string::with_value(c"\n    type Foo<T: type> extends HeapObject;\n    macro F1<T: type>(x: Foo<T>): void {}\n    @export\n    macro F2(a: Foo<Smi>): void {\n      F1<HeapObject>(a);\n    }".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(
                PolymorphicMatcher<HasSubstrMatcher>,
                t_2 = has_substr::<30>(Ptr::new(rt::literal(b"cannot find suitable callable\0")))
            );
            expect_failing_compilation_string(t.p(), t_2);
        }
        rt::scoped!(string, t = string::with_value(c"\n    type Foo<T: type> extends HeapObject;\n    extern macro F1(Foo<HeapObject>): void;\n    @export\n    macro F2(a: Foo<Smi>): void {\n      F1(a);\n    }".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(
            PolymorphicMatcher<HasSubstrMatcher>,
            t_2 = has_substr::<30>(Ptr::new(rt::literal(b"cannot find suitable callable\0")))
        );
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_GENERIC_ABSTRACT_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_generic_abstract_type_test_test_info() {
    *TORQUE_GENERIC_ABSTRACT_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"GenericAbstractType".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    569,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                569,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                569,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueGenericAbstractTypeTest>(
                    TestFactoryImpl::<TorqueGenericAbstractTypeTest>::new_torque_generic_abstract_type_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueGenericAbstractTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_GENERIC_ABSTRACT_TYPE_TEST_VTABLE));
        // TODO(almuthanna): These tests were skipped because they cause a crash when
        // they are ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TorqueGenericAbstractTypeTestVtable {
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
pub struct TorqueSpecializationRequestersTest {
    pub base: Test,
}

rt::derives!(TorqueSpecializationRequestersTest, base: Test);

impl TorqueSpecializationRequestersTest {
    pub unsafe fn test_body(&self) {
        {
            rt::scoped!(string, t = string::with_value(c"\n    macro A<T: type extends HeapObject>(): void {}\n    macro B<T: type>(): void {\n      A<T>();\n    }\n    macro C<T: type>(): void {\n      B<T>();\n    }\n    macro D(): void {\n      C<Smi>();\n    }\n  ".p(), rt::zeroed!(allocator<i8>)));
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, [pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>; 3]);
            let a = t_5.p().cast::<pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>>();
            *t_2.p().m() = string::with_value(c"cannot find suitable callable".p(), rt::zeroed!(allocator<i8>));
            substr_tester(a, t_2.live(), 4, 7);
            let a_2 = a.add(1);
            *t_3.p().m() =
                string::with_value(c"Note: in specialization B<Smi> requested here".p(), rt::zeroed!(allocator<i8>));
            substr_tester(a_2, t_3.live(), 7, 7);
            let a_3 = a.add(2);
            *t_4.p().m() =
                string::with_value(c"Note: in specialization C<Smi> requested here".p(), rt::zeroed!(allocator<i8>));
            substr_tester(a_3, t_4.live(), 10, 7);
            rt::scoped!(
                VectorStringHasSubstrMatcher,
                t_6 = VectorStringHasSubstrMatcher::from_initializer_list_initializer_list(initializer_list::<
                    pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
                >::of(
                    t_5.live().raw()
                ))
            );
            expect_failing_compilation(t.p(), t_6.p());
        }
        {
            rt::scoped!(string, t = string::with_value(c"\n    extern macro RetVal(): Object;\n    builtin A<T: type extends HeapObject>(implicit context: Context)(): Object {\n      return RetVal();\n    }\n    builtin B<T: type>(implicit context: Context)(): Object {\n      return A<T>();\n    }\n    builtin C<T: type>(implicit context: Context)(): Object {\n      return B<T>();\n    }\n    builtin D(implicit context: Context)(): Object {\n      return C<Smi>();\n    }\n  ".p(), rt::zeroed!(allocator<i8>)));
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, [pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>; 3]);
            let a = t_5.p().cast::<pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>>();
            *t_2.p().m() = string::with_value(c"cannot find suitable callable".p(), rt::zeroed!(allocator<i8>));
            substr_tester(a, t_2.live(), 7, 14);
            let a_2 = a.add(1);
            *t_3.p().m() =
                string::with_value(c"Note: in specialization B<Smi> requested here".p(), rt::zeroed!(allocator<i8>));
            substr_tester(a_2, t_3.live(), 10, 14);
            let a_3 = a.add(2);
            *t_4.p().m() =
                string::with_value(c"Note: in specialization C<Smi> requested here".p(), rt::zeroed!(allocator<i8>));
            substr_tester(a_3, t_4.live(), 13, 14);
            rt::scoped!(
                VectorStringHasSubstrMatcher,
                t_6 = VectorStringHasSubstrMatcher::from_initializer_list_initializer_list(initializer_list::<
                    pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
                >::of(
                    t_5.live().raw()
                ))
            );
            expect_failing_compilation(t.p(), t_6.p());
        }
        {
            rt::scoped!(string, t = string::with_value(c"\n    struct A<T: type extends HeapObject> {}\n    struct B<T: type> {\n      a: A<T>;\n    }\n    struct C<T: type> {\n      b: B<T>;\n    }\n    struct D {\n      c: C<Smi>;\n    }\n  ".p(), rt::zeroed!(allocator<i8>)));
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, [pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>; 3]);
            let a = t_5.p().cast::<pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>>();
            *t_2.p().m() = string::with_value(c"Could not instantiate generic".p(), rt::zeroed!(allocator<i8>));
            substr_tester(a, t_2.live(), 4, 10);
            let a_2 = a.add(1);
            *t_3.p().m() =
                string::with_value(c"Note: in specialization B<Smi> requested here".p(), rt::zeroed!(allocator<i8>));
            substr_tester(a_2, t_3.live(), 7, 10);
            let a_3 = a.add(2);
            *t_4.p().m() =
                string::with_value(c"Note: in specialization C<Smi> requested here".p(), rt::zeroed!(allocator<i8>));
            substr_tester(a_3, t_4.live(), 10, 10);
            rt::scoped!(
                VectorStringHasSubstrMatcher,
                t_6 = VectorStringHasSubstrMatcher::from_initializer_list_initializer_list(initializer_list::<
                    pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
                >::of(
                    t_5.live().raw()
                ))
            );
            expect_failing_compilation(t.p(), t_6.p());
        }
        rt::scoped!(string, t = string::with_value(c"\n    macro A<T: type extends HeapObject>(): void {}\n    macro B<T: type>(): void {\n      A<T>();\n    }\n    struct C<T: type> {\n      macro Method(): void {\n        B<T>();\n      }\n    }\n    macro D(_b: C<Smi>): void {}\n  ".p(), rt::zeroed!(allocator<i8>)));
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, [pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>; 3]);
        let a = t_5.p().cast::<pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>>();
        *t_2.p().m() = string::with_value(c"cannot find suitable callable".p(), rt::zeroed!(allocator<i8>));
        substr_tester(a, t_2.live(), 4, 7);
        let a_2 = a.add(1);
        *t_3.p().m() =
            string::with_value(c"Note: in specialization B<Smi> requested here".p(), rt::zeroed!(allocator<i8>));
        substr_tester(a_2, t_3.live(), 8, 9);
        let a_3 = a.add(2);
        *t_4.p().m() =
            string::with_value(c"Note: in specialization C<Smi> requested here".p(), rt::zeroed!(allocator<i8>));
        substr_tester(a_3, t_4.live(), 11, 5);
        rt::scoped!(
            VectorStringHasSubstrMatcher,
            t_6 = VectorStringHasSubstrMatcher::from_initializer_list_initializer_list(initializer_list::<
                pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
            >::of(
                t_5.live().raw()
            ))
        );
        expect_failing_compilation(t.p(), t_6.p());
    }
}

pub static TORQUE_SPECIALIZATION_REQUESTERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_specialization_requesters_test_test_info() {
    *TORQUE_SPECIALIZATION_REQUESTERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"SpecializationRequesters".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    602,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                602,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                602,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueSpecializationRequestersTest>(
                    TestFactoryImpl::<TorqueSpecializationRequestersTest>::new_torque_specialization_requesters_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueSpecializationRequestersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_SPECIALIZATION_REQUESTERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueSpecializationRequestersTestVtable {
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
pub struct TorqueEnumsTest {
    pub base: Test,
}

rt::derives!(TorqueEnumsTest, base: Test);

impl TorqueEnumsTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n    extern enum MyEnum {\n      kValue0,\n      kValue1,\n      @sameEnumValueAs(kValue0) kValue2,\n      kValue3\n    }\n  ".p(), rt::zeroed!(allocator<i8>))).0));
        rt::scoped!(
            string,
            t = string::with_value(c"\n    extern enum MyEmptyEnum {\n    }\n  ".p(), rt::zeroed!(allocator<i8>))
        );
        rt::object!(
            PolymorphicMatcher<HasSubstrMatcher>,
            t_2 = has_substr::<21>(Ptr::new(rt::literal(b"unexpected token \"}\"\0")))
        );
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_ENUMS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_enums_test_test_info() {
    *TORQUE_ENUMS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"Enums".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    684,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                684,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                684,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueEnumsTest>(
                    TestFactoryImpl::<TorqueEnumsTest>::new_torque_enums_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueEnumsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_ENUMS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueEnumsTestVtable {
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
pub struct TorqueEnumInTypeswitchTest {
    pub base: Test,
}

rt::derives!(TorqueEnumInTypeswitchTest, base: Test);

impl TorqueEnumInTypeswitchTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n    extern enum MyEnum extends Smi {\n      kA,\n      kB,\n      kC\n    }\n\n    @export\n    macro Test(implicit context: Context)(v : MyEnum): Smi {\n      typeswitch(v) {\n        case (MyEnum::kA | MyEnum::kB): {\n          return 1;\n        }\n        case (MyEnum::kC): {\n          return 2;\n        }\n      }\n    }\n  ".p(), rt::zeroed!(allocator<i8>))).0));
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n    extern enum MyEnum extends Smi {\n      kA,\n      kB,\n      kC,\n      ...\n    }\n\n    @export\n    macro Test(implicit context: Context)(v : MyEnum): Smi {\n      typeswitch(v) {\n         case (MyEnum::kC): {\n          return 2;\n        }\n        case (MyEnum::kA | MyEnum::kB): {\n          return 1;\n        }\n       case (MyEnum): {\n          return 0;\n        }\n      }\n    }\n  ".p(), rt::zeroed!(allocator<i8>))).0));
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n  extern enum MyEnum extends Smi {\n    kA,\n    kB,\n    kC,\n    ...\n  }\n\n  @export\n  macro Test(implicit context: Context)(b: bool): Smi {\n    return b ? MyEnum::kB : MyEnum::kA;\n  }\n".p(), rt::zeroed!(allocator<i8>))).0));
    }
}

pub static TORQUE_ENUM_IN_TYPESWITCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_enum_in_typeswitch_test_test_info() {
    *TORQUE_ENUM_IN_TYPESWITCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"EnumInTypeswitch".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    701,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                701,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                701,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueEnumInTypeswitchTest>(
                    TestFactoryImpl::<TorqueEnumInTypeswitchTest>::new_torque_enum_in_typeswitch_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueEnumInTypeswitchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_ENUM_IN_TYPESWITCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TorqueEnumInTypeswitchTestVtable {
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
pub struct TorqueEnumTypeAnnotationsTest {
    pub base: Test,
}

rt::derives!(TorqueEnumTypeAnnotationsTest, base: Test);

impl TorqueEnumTypeAnnotationsTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n    type Type1 extends intptr;\n    type Type2 extends intptr;\n    extern enum MyEnum extends intptr {\n      kValue1: Type1,\n      kValue2: Type2,\n      kValue3\n    }\n    @export macro Foo(): void {\n      const _a: Type1 = MyEnum::kValue1;\n      const _b: Type2 = MyEnum::kValue2;\n      const _c: intptr = MyEnum::kValue3;\n    }\n  ".p(), rt::zeroed!(allocator<i8>))).0));
    }
}

pub static TORQUE_ENUM_TYPE_ANNOTATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_enum_type_annotations_test_test_info() {
    *TORQUE_ENUM_TYPE_ANNOTATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"EnumTypeAnnotations".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    761,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                761,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                761,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueEnumTypeAnnotationsTest>(
                    TestFactoryImpl::<TorqueEnumTypeAnnotationsTest>::new_torque_enum_type_annotations_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueEnumTypeAnnotationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_ENUM_TYPE_ANNOTATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TorqueEnumTypeAnnotationsTestVtable {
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
pub struct TorqueConstClassFieldsTest {
    pub base: Test,
}

rt::derives!(TorqueConstClassFieldsTest, base: Test);

impl TorqueConstClassFieldsTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n    class Foo extends HeapObject {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      const _x: int32 = o.x;\n      o.y = n;\n    }\n  ".p(), rt::zeroed!(allocator<i8>))).0));
        {
            rt::scoped!(string, t = string::with_value(c"\n    class Foo extends HeapObject {\n      const x: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      o.x = n;\n    }\n  ".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(
                PolymorphicMatcher<HasSubstrMatcher>,
                t_2 = has_substr::<29>(Ptr::new(rt::literal(b"cannot assign to const value\0")))
            );
            expect_failing_compilation_string(t.p(), t_2);
        }
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n    class Foo extends HeapObject {\n      s: Bar;\n    }\n    struct Bar {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      const _x: int32 = o.s.x;\n      // Assigning a struct as a value is OK, even when the struct contains\n      // const fields.\n      o.s = Bar{x: n, y: n};\n      o.s.y = n;\n    }\n  ".p(), rt::zeroed!(allocator<i8>))).0));
        {
            rt::scoped!(string, t = string::with_value(c"\n    class Foo extends HeapObject {\n      const s: Bar;\n    }\n    struct Bar {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      o.s.y = n;\n    }\n  ".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(
                PolymorphicMatcher<HasSubstrMatcher>,
                t_2 = has_substr::<29>(Ptr::new(rt::literal(b"cannot assign to const value\0")))
            );
            expect_failing_compilation_string(t.p(), t_2);
        }
        rt::scoped!(string, t = string::with_value(c"\n    class Foo extends HeapObject {\n      s: Bar;\n    }\n    struct Bar {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      o.s.x = n;\n    }\n  ".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(
            PolymorphicMatcher<HasSubstrMatcher>,
            t_2 = has_substr::<29>(Ptr::new(rt::literal(b"cannot assign to const value\0")))
        );
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_CONST_CLASS_FIELDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_const_class_fields_test_test_info() {
    *TORQUE_CONST_CLASS_FIELDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"ConstClassFields".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    778,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                778,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                778,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueConstClassFieldsTest>(
                    TestFactoryImpl::<TorqueConstClassFieldsTest>::new_torque_const_class_fields_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueConstClassFieldsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_CONST_CLASS_FIELDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TorqueConstClassFieldsTestVtable {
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
pub struct TorqueReferencesTest {
    pub base: Test,
}

rt::derives!(TorqueReferencesTest, base: Test);

impl TorqueReferencesTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n    class Foo extends HeapObject {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      const constRefX: const &int32 = &o.x;\n      const refY: &int32 = &o.y;\n      const constRefY: const &int32 = refY;\n      const _x: int32 = *constRefX;\n      const _y1: int32 = *refY;\n      const _y2: int32 = *constRefY;\n      *refY = n;\n      let r: const &int32 = constRefX;\n      r = constRefY;\n    }\n  ".p(), rt::zeroed!(allocator<i8>))).0));
        {
            rt::scoped!(string, t = string::with_value(c"\n    class Foo extends HeapObject {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo): void {\n      const _refX: &int32 = &o.x;\n    }\n  ".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(
                PolymorphicMatcher<HasSubstrMatcher>,
                t_2 = has_substr::<69>(Ptr::new(rt::literal(
                    b"cannot use expression of type const &int32 as a value of type &int32\0"
                )))
            );
            expect_failing_compilation_string(t.p(), t_2);
        }
        rt::scoped!(string, t = string::with_value(c"\n    class Foo extends HeapObject {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      const constRefX: const &int32 = &o.x;\n      *constRefX = n;\n    }\n  ".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(
            PolymorphicMatcher<HasSubstrMatcher>,
            t_2 = has_substr::<29>(Ptr::new(rt::literal(b"cannot assign to const value\0")))
        );
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_REFERENCES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_references_test_test_info() {
    *TORQUE_REFERENCES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"References".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    856,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                856,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                856,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueReferencesTest>(
                    TestFactoryImpl::<TorqueReferencesTest>::new_torque_references_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueReferencesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_REFERENCES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TorqueReferencesTestVtable {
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
pub struct TorqueCatchFirstHandlerTest {
    pub base: Test,
}

rt::derives!(TorqueCatchFirstHandlerTest, base: Test);

impl TorqueCatchFirstHandlerTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"\n    @export\n    macro Test(): void {\n      try {\n      } label Foo {\n      } catch (_e, _m) {}\n    }\n  ".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(
            PolymorphicMatcher<HasSubstrMatcher>,
            t_2 = has_substr::<63>(Ptr::new(rt::literal(
                b"catch handler always has to be first, before any label handler\0"
            )))
        );
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_CATCH_FIRST_HANDLER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_catch_first_handler_test_test_info() {
    *TORQUE_CATCH_FIRST_HANDLER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"CatchFirstHandler".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    906,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                906,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                906,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueCatchFirstHandlerTest>(
                    TestFactoryImpl::<TorqueCatchFirstHandlerTest>::new_torque_catch_first_handler_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueCatchFirstHandlerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_CATCH_FIRST_HANDLER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TorqueCatchFirstHandlerTestVtable {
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
pub struct TorqueOverlappingBitFieldInitializersTest {
    pub base: Test,
}

rt::derives!(TorqueOverlappingBitFieldInitializersTest, base: Test);

impl TorqueOverlappingBitFieldInitializersTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, source = string::with_value(c"\n    extern macro Unsigned(int32): uint32;\n    bitfield struct S extends uint32 {\n      a: uint32: 3 bit;\n      b: uint32: 3 bit at 2;\n    }\n    @export\n    macro Test(a: uint32, b: uint32): S {\n      return S{a: a, b: b};\n    }\n  ".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, t = string::new_copy(source.p()));
        rt::object!(
            PolymorphicMatcher<HasSubstrMatcher>,
            t_2 = has_substr::<36>(Ptr::new(rt::literal(b"Overlapping bitfield initializer: b\0")))
        );
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_OVERLAPPING_BIT_FIELD_INITIALIZERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_overlapping_bit_field_initializers_test_test_info() {
    *TORQUE_OVERLAPPING_BIT_FIELD_INITIALIZERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"OverlappingBitFieldInitializers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 920)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 920), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 920), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueOverlappingBitFieldInitializersTest>(TestFactoryImpl::<TorqueOverlappingBitFieldInitializersTest>::new_torque_overlapping_bit_field_initializers_test())).0).release().cast())
    };
}

impl TorqueOverlappingBitFieldInitializersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_OVERLAPPING_BIT_FIELD_INITIALIZERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueOverlappingBitFieldInitializersTestVtable {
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
pub struct TorqueBitFieldLogicalAndTest {
    pub base: Test,
}

rt::derives!(TorqueBitFieldLogicalAndTest, base: Test);

impl TorqueBitFieldLogicalAndTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, prelude = string::with_value(c"\n    bitfield struct S extends uint32 {\n      a: bool: 1 bit;\n      b: bool: 1 bit;\n      c: int32: 5 bit;\n    }\n    macro Test(s: S): bool { return\n  ".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, postlude = string::with_value(c";}".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, message = string::with_value(c"use & rather than &&".p(), rt::zeroed!(allocator<i8>)));
        {
            rt::object!(string, t = add_string_copy(prelude.p(), c"s.a && s.b".p()));
            rt::object!(string, t_2 = add_string_string_copy(t, postlude.p()));
            rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t_3 = has_substr_string(message.p()));
            expect_failing_compilation_string(t_2, t_3);
        }
        {
            rt::object!(string, t = add_string_copy(prelude.p(), c"s.a && !s.b".p()));
            rt::object!(string, t_2 = add_string_string_copy(t, postlude.p()));
            rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t_3 = has_substr_string(message.p()));
            expect_failing_compilation_string(t_2, t_3);
        }
        rt::object!(string, t = add_string_copy(prelude.p(), c"!s.b && s.c == 34".p()));
        rt::object!(string, t_2 = add_string_string_copy(t, postlude.p()));
        rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t_3 = has_substr_string(message.p()));
        expect_failing_compilation_string(t_2, t_3);
    }
}

pub static TORQUE_BIT_FIELD_LOGICAL_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_bit_field_logical_and_test_test_info() {
    *TORQUE_BIT_FIELD_LOGICAL_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"BitFieldLogicalAnd".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    936,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                936,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                936,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueBitFieldLogicalAndTest>(
                    TestFactoryImpl::<TorqueBitFieldLogicalAndTest>::new_torque_bit_field_logical_and_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueBitFieldLogicalAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_BIT_FIELD_LOGICAL_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TorqueBitFieldLogicalAndTestVtable {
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
pub struct TorqueFieldAccessOnNonClassTypeTest {
    pub base: Test,
}

rt::derives!(TorqueFieldAccessOnNonClassTypeTest, base: Test);

impl TorqueFieldAccessOnNonClassTypeTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            string,
            t = string::with_value(
                c"\n    @export\n    macro Test(x: Number): Map {\n      return x.map;\n    }\n  ".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t_2 = has_substr::<4>(Ptr::new(rt::literal(b"map\0"))));
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_FIELD_ACCESS_ON_NON_CLASS_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_field_access_on_non_class_type_test_test_info() {
    *TORQUE_FIELD_ACCESS_ON_NON_CLASS_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"FieldAccessOnNonClassType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 955)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 955), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 955), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueFieldAccessOnNonClassTypeTest>(TestFactoryImpl::<TorqueFieldAccessOnNonClassTypeTest>::new_torque_field_access_on_non_class_type_test())).0).release().cast())
    };
}

impl TorqueFieldAccessOnNonClassTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_FIELD_ACCESS_ON_NON_CLASS_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueFieldAccessOnNonClassTypeTestVtable {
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
pub struct TorqueUnusedImplicitTest {
    pub base: Test,
}

rt::derives!(TorqueUnusedImplicitTest, base: Test);

impl TorqueUnusedImplicitTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n    @export\n    macro Test1(implicit c: Smi)(a: Object): Object { return a; }\n    @export\n    macro Test2(b: Object): void { Test1(b);  }\n  ".p(), rt::zeroed!(allocator<i8>))).0));
        {
            rt::scoped!(string, t = string::with_value(c"\n    macro Test1(implicit c: Smi)(_a: Object): Smi { return c; }\n    @export\n    macro Test2(b: Smi): void { Test1(b);  }\n  ".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t_2 = has_substr::<99>(Ptr::new(rt::literal(b"undefined expression of type Smi: the implicit parameter 'c' is not defined when invoking Test1 at\0"))));
            expect_failing_compilation_string(t.p(), t_2);
        }
        {
            rt::scoped!(string, t = string::with_value(c"\n    extern macro Test3(implicit c: Smi)(Object): Smi;\n    @export\n    macro Test4(b: Smi): void { Test3(b);  }\n  ".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t_2 = has_substr::<141>(Ptr::new(rt::literal(b"unititialized implicit parameters can only be passed to Torque-defined macros: the implicit parameter 'c' is not defined when invoking Test3\0"))));
            expect_failing_compilation_string(t.p(), t_2);
        }
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n    macro Test7<T: type>(implicit c: Smi)(o: T): Smi;\n    Test7<Smi>(implicit c: Smi)(o: Smi): Smi { return o; }\n    @export\n    macro Test8(b: Smi): void { Test7(b); }\n  ".p(), rt::zeroed!(allocator<i8>))).0));
        rt::scoped!(string, t = string::with_value(c"\n    macro Test6<T: type>(_o: T): T;\n    macro Test6<T: type>(implicit c: T)(_o: T): T {\n      return c;\n    }\n    macro Test7<T: type>(o: T): Smi;\n    Test7<Smi>(o: Smi): Smi { return Test6<Smi>(o); }\n    @export\n    macro Test8(b: Smi): void { Test7(b); }\n  ".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t_2 = has_substr::<102>(Ptr::new(rt::literal(b"\nambiguous callable : \n  Test6(Smi)\ncandidates are:\n  Test6(Smi): Smi\n  Test6(implicit Smi)(Smi): Smi\0"))));
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_UNUSED_IMPLICIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_unused_implicit_test_test_info() {
    *TORQUE_UNUSED_IMPLICIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"UnusedImplicit".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    966,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                966,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                966,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueUnusedImplicitTest>(TestFactoryImpl::<
                    TorqueUnusedImplicitTest,
                >::new_torque_unused_implicit_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueUnusedImplicitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_UNUSED_IMPLICIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TorqueUnusedImplicitTestVtable {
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
pub struct TorqueImplicitTemplateParameterInferenceTest {
    pub base: Test,
}

rt::derives!(TorqueImplicitTemplateParameterInferenceTest, base: Test);

impl TorqueImplicitTemplateParameterInferenceTest {
    pub unsafe fn test_body(&self) {
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n    macro Foo(_x: Map): void {}\n    macro Foo(_x: Smi): void {}\n    macro GenericMacro<T: type>(implicit x: T)(): void {\n      Foo(x);\n    }\n    @export\n    macro Test1(implicit x: Smi)(): void { GenericMacro(); }\n    @export\n    macro Test2(implicit x: Map)(): void { GenericMacro();  }\n  ".p(), rt::zeroed!(allocator<i8>))).0));
        {
            rt::scoped!(string, t = string::with_value(c"\n    // Wrap in namespace to avoid redeclaration error.\n    namespace foo {\n    macro Foo(implicit x: Map)(): void {}\n    }\n    macro Foo(implicit x: Smi)(): void {}\n    namespace foo{\n    @export\n    macro Test(implicit x: Smi)(): void { Foo(); }\n    }\n  ".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(
                PolymorphicMatcher<HasSubstrMatcher>,
                t_2 = has_substr::<19>(Ptr::new(rt::literal(b"ambiguous callable\0")))
            );
            expect_failing_compilation_string(t.p(), t_2);
        }
        rt::scoped!(string, t = string::with_value(c"\n    // Wrap in namespace to avoid redeclaration error.\n    namespace foo {\n    macro Foo(implicit x: Map)(): void {}\n    }\n    macro Foo(implicit x: Smi)(): void {}\n    namespace foo{\n    @export\n    macro Test(implicit x: Map)(): void { Foo(); }\n    }\n  ".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(
            PolymorphicMatcher<HasSubstrMatcher>,
            t_2 = has_substr::<19>(Ptr::new(rt::literal(b"ambiguous callable\0")))
        );
        expect_failing_compilation_string(t.p(), t_2);
    }
}

pub static TORQUE_IMPLICIT_TEMPLATE_PARAMETER_INFERENCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_implicit_template_parameter_inference_test_test_info() {
    *TORQUE_IMPLICIT_TEMPLATE_PARAMETER_INFERENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0), c"ImplicitTemplateParameterInference".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1015)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1015), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1015), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueImplicitTemplateParameterInferenceTest>(TestFactoryImpl::<TorqueImplicitTemplateParameterInferenceTest>::new_torque_implicit_template_parameter_inference_test())).0).release().cast())
    };
}

impl TorqueImplicitTemplateParameterInferenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_IMPLICIT_TEMPLATE_PARAMETER_INFERENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueImplicitTemplateParameterInferenceTestVtable {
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
pub struct TorqueBuiltinReturnsNeverTest {
    pub base: Test,
}

rt::derives!(TorqueBuiltinReturnsNeverTest, base: Test);

impl TorqueBuiltinReturnsNeverTest {
    pub unsafe fn test_body(&self) {
        {
            rt::scoped!(string, t = string::with_value(c"builtin Never(): never {}".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(
                PolymorphicMatcher<HasSubstrMatcher>,
                t_2 = has_substr::<59>(Ptr::new(rt::literal(
                    b"control reaches end of builtin, expected return of a value\0"
                )))
            );
            expect_failing_compilation_string(t.p(), t_2);
        }
        {
            rt::scoped!(
                string,
                t = string::with_value(c"builtin Never(): never { return 1; }".p(), rt::zeroed!(allocator<i8>))
            );
            rt::object!(
                PolymorphicMatcher<HasSubstrMatcher>,
                t_2 =
                    has_substr::<53>(Ptr::new(rt::literal(b"cannot return from a function with return type never\0")))
            );
            expect_failing_compilation_string(t.p(), t_2);
        }
        {
            rt::scoped!(string, t = string::with_value(c"\n    extern macro Throw(): never;\n    builtin Never(): never {\n      Throw();\n    }\n    builtin CallsNever(): Smi {\n      Never();\n      return 1;\n    }\n  ".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(
                PolymorphicMatcher<HasSubstrMatcher>,
                t_2 = has_substr::<40>(Ptr::new(rt::literal(b"statement after non-returning statement\0")))
            );
            expect_failing_compilation_string(t.p(), t_2);
        }
        expect_successful_compilation(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"extern macro Throw(): never;builtin Never(): never { Throw(); }".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        expect_successful_compilation(Ptr::to(&mut rt::scoped(string::with_value(c"\n    extern macro Throw(): never;\n    builtin Never(implicit c: Context, a: int32)(): never {\n      if(a == 1) {\n        Throw();\n      } else {\n        Throw();\n      }\n    }\n  ".p(), rt::zeroed!(allocator<i8>))).0));
    }
}

pub static TORQUE_BUILTIN_RETURNS_NEVER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_builtin_returns_never_test_test_info() {
    *TORQUE_BUILTIN_RETURNS_NEVER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Torque".p(), rt::zeroed!(allocator<i8>))).0),
            c"BuiltinReturnsNever".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1057,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                1057,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                1057,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueBuiltinReturnsNeverTest>(
                    TestFactoryImpl::<TorqueBuiltinReturnsNeverTest>::new_torque_builtin_returns_never_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueBuiltinReturnsNeverTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_BUILTIN_RETURNS_NEVER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TorqueBuiltinReturnsNeverTestVtable {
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

/// The build configuration every layout JSON carries. The loader checks it
/// against TargetArchitecture, which under the test options resolves to
/// the host build's sizes.
pub unsafe fn test_config(ret: Ptr<string>) {
    rt::object!(s = stringstream::construct());
    print_str(
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                            c"\"config\": {\"tagged_size\": ".p(),
                        )
                        .shl_i32(TAGGED_SIZE),
                        c", \"pointer_size\": ".p(),
                    )
                    .shl_i32(SYSTEM_POINTER_SIZE),
                    c", \"external_pointer_size\": ".p(),
                )
                .shl_i32(EXTERNAL_POINTER_SLOT_SIZE),
                c", \"cpp_heap_pointer_size\": ".p(),
            )
            .shl_i32(CPP_HEAP_POINTER_SLOT_SIZE),
            c", \"trusted_pointer_size\": ".p(),
        )
        .shl_i32(TRUSTED_POINTER_SIZE),
        c"}, ".p(),
    );
    s.str(ret);
}

/// A class with its layout defined in C++, as the layout JSON and the
/// loader see it: two tagged fields a and b on top of the prelude's
/// HeapObject.
pub static TEST_LAYOUT_CLASS: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(
    c"\n  @cppObjectLayoutDefinition\n  extern class TestLayout extends HeapObject {\n    a: Smi;\n    b: Map;\n  }\n"
        .as_ptr(),
));

pub static TEST_LAYOUT_BODY_LESS_CLASS: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(
    c"\n  @cppObjectLayoutDefinition\n  extern class TestLayout extends HeapObject;\n".as_ptr(),
));

/// The layout JSON record matching TEST_LAYOUT_CLASS, with the variations
/// the failure tests need.
pub unsafe fn test_layout_json(
    ret: Ptr<string>,
    schema_version: i32,
    offset_b_delta: usize,
    type_b: Ptr<i8>,
    type_a: Ptr<i8>,
    type_override_a: Ptr<i8>,
) {
    // What TargetArchitecture::tagged_size() resolves to under the
    // force_32bit_output=false options every test here compiles with.
    let t = TAGGED_SIZE as usize;
    rt::object!(s = stringstream::construct());
    {
        rt::temp!(t_2, string);
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
                                                    print_str(
                                                        print_str(
                                                            print_string(
                                                                print_str(
                                                                    print_str(
                                                                        s.cast::<u8>()
                                                                            .add(offset_of!(stringstream, vptr_16))
                                                                            .cast(),
                                                                        c"{\"schema_version\": ".p(),
                                                                    )
                                                                    .shl_i32(schema_version),
                                                                    c", ".p(),
                                                                ),
                                                                {
                                                                    test_config(t_2.p());
                                                                    t_2.live()
                                                                },
                                                            ),
                                                            c"\"classes\": [{".p(),
                                                        ),
                                                        c"\"cpp_name\": \"v8::internal::TestLayout\", ".p(),
                                                    ),
                                                    c"\"base\": \"v8::internal::HeapObject\", ".p(),
                                                ),
                                                c"\"base_size\": ".p(),
                                            )
                                            .shl_usize(t),
                                            c", \"size\": ".p(),
                                        )
                                        .shl_usize(3 * t),
                                        c", \"alignment\": ".p(),
                                    )
                                    .shl_usize(t),
                                    c", \"fields\": [".p(),
                                ),
                                c"{\"cpp_name\": \"a_\", \"cpp_type\": \"TaggedMember<Object>\", \"offset\": ".p(),
                            )
                            .shl_usize(t),
                            c", \"size\": ".p(),
                        )
                        .shl_usize(t),
                        c", \"storage\": {\"kind\": \"tagged\", \"arg\": ".p(),
                    ),
                    c"{\"kind\": \"name\", \"name\": \"".p(),
                ),
                type_a,
            ),
            c"\"}}".p(),
        );
    }
    if !type_override_a.is_null() {
        print_str(
            print_str(
                print_str(
                    s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    c", \"annotations\": [{\"name\": \"V8_TQ_TYPE\", \"arg\": \"".p(),
                ),
                type_override_a,
            ),
            c"\"}]".p(),
        );
    }
    print_str(
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"}, ".p()),
                                c"{\"cpp_name\": \"b_\", \"cpp_type\": \"TaggedMember<Object>\", \"offset\": ".p(),
                            )
                            .shl_usize((2 * t).wrapping_add(offset_b_delta)),
                            c", \"size\": ".p(),
                        )
                        .shl_usize(t),
                        c", \"storage\": {\"kind\": \"tagged\", \"arg\": ".p(),
                    ),
                    c"{\"kind\": \"name\", \"name\": \"".p(),
                ),
                type_b,
            ),
            c"\"}}}".p(),
        ),
        c"]}]}".p(),
    );
    s.str(ret);
}

pub unsafe fn test_compile_torque_with_layout(
    ret: Ptr<TorqueCompilerResult>,
    source: Ptr<string>,
    layout_json: Ptr<string>,
    use_cpp_layouts: bool,
    positions: Ptr<i8>,
) {
    // Parallel test runners share TempDir; the test name keys the file.
    let mut path = rt::room!(string);
    {
        rt::object!(string, t = temp_dir());
        rt::object!(string, t_2 = add_string(t, c"/torque-unittest-layout-".p()));
        rt::object!(string, t_3 = add_string(t_2, UnitTest::get_instance().current_test_info().name()));
        add_string(path.p(), t_3, c".json".p());
    }
    let _path = rt::guard(path.p());
    {
        rt::object!(out = ofstream::construct_with_string(path.p(), ios_base::OUT));
        print_string(out.cast(), layout_json);
    }
    rt::object!(options = TorqueCompilerOptions::construct());
    options.output_directory.assign_str_2(Ptr::new(rt::EMPTY.as_ptr()));
    options.m().collect_language_server_data = false;
    options.m().force_assert_statements = false;
    options.v8_root.assign_str_2(c".".p());
    options.layout_json_path.assign_str_str_2(path.p());
    options.m().use_cpp_layouts = use_cpp_layouts;
    if !positions.is_null() {
        rt::object!(string, mut positions_path = add_string_copy(path.p(), c"-positions.json".p()));
        rt::object!(out = ofstream::construct_with_string(positions_path.p(), ios_base::OUT));
        print_str(out.cast(), positions);
        options.layout_positions_path.assign_str_str_2(positions_path.p());
    }
    {
        rt::object!(string, t = add_str_copy(*TEST_TORQUE_PRELUDE.p(), source));
        source.assign_move(t);
    }
    rt::object!(t = TorqueCompilerOptions::construct_copy(options));
    compile_torque(ret, source, t);
}

pub unsafe fn expect_successful_layout_compilation(
    source: Ptr<string>,
    layout_json: Ptr<string>,
    use_cpp_layouts: bool,
) {
    rt::object!(
        TorqueCompilerResult,
        result = test_compile_torque_with_layout(
            Ptr::to(&mut rt::scoped(string::new_copy(source)).0),
            layout_json,
            use_cpp_layouts,
            Ptr::null()
        )
    );
    rt::scoped!(vector<string, allocator<string>>, messages = vector::<string, allocator<string>>::new());
    for message in rt::each(result.messages.begin_mut().__i, result.messages.end_mut().__i) {
        messages.push_back_copy_3(message.message.p());
    }
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_vector::<string>(c"messages".p(), c"std::vector<std::string>{}".p(), messages.p(), Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0)));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                1194,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub unsafe fn expect_failing_layout_compilation(
    source: Ptr<string>,
    layout_json: Ptr<string>,
    use_cpp_layouts: bool,
    expected_substring: Ptr<string>,
) {
    rt::object!(
        TorqueCompilerResult,
        result = test_compile_torque_with_layout(
            Ptr::to(&mut rt::scoped(string::new_copy(source)).0),
            layout_json,
            use_cpp_layouts,
            Ptr::null()
        )
    );
    assert_false!(
        result.messages.empty(),
        c"../../test/unittests/torque/torque-unittest.cc",
        c"result.messages.empty()",
        1203
    );
    let mut gtest_ar = rt::room!(AssertionResult);
    {
        rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t = has_substr_string(expected_substring));
        rt::object!(
            PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
            t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
        );
        t_2.call_string::<false>(
            gtest_ar.p(),
            c"result.messages.front().message".p(),
            result.messages.front_mut().message.p(),
        );
    }
    let _gtest_ar = rt::guard(gtest_ar.p());
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/torque/torque-unittest.cc".p(),
                1204,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest, base: Test);

impl TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_layout_json(1, 0, c"Map".p(), c"Smi".p(), Ptr::null()));
        expect_successful_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ false);
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_RECORD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_accepts_matching_record_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_RECORD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"VerifierAcceptsMatchingRecord".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1209)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1209), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1209), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderVerifierAcceptsMatchingRecordTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest>::new_torque_layout_loader_verifier_accepts_matching_record_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderVerifierAcceptsMatchingRecordTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_RECORD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderVerifierAcceptsMatchingRecordTestVtable {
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
pub struct TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest, base: Test);

impl TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_layout_json(1, /* offset_b_delta= */ 4, c"Map".p(), c"Smi".p(), Ptr::null()));
        rt::scoped!(string, t_3 = string::with_value(c"offset is".p(), rt::zeroed!(allocator<i8>)));
        expect_failing_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ false, t_3.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_OFFSET_MISMATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_offset_mismatch_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_OFFSET_MISMATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"VerifierRejectsOffsetMismatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1214)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1214), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1214), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderVerifierRejectsOffsetMismatchTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest>::new_torque_layout_loader_verifier_rejects_offset_mismatch_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderVerifierRejectsOffsetMismatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_OFFSET_MISMATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsOffsetMismatchTestVtable {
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
pub struct TorqueLayoutLoaderSchemaVersionMismatchAbortsTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderSchemaVersionMismatchAbortsTest, base: Test);

impl TorqueLayoutLoaderSchemaVersionMismatchAbortsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_layout_json(99, 0, c"Map".p(), c"Smi".p(), Ptr::null()));
        rt::scoped!(string, t_3 = string::with_value(c"unsupported schema version".p(), rt::zeroed!(allocator<i8>)));
        expect_failing_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ false, t_3.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_SCHEMA_VERSION_MISMATCH_ABORTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_schema_version_mismatch_aborts_test_test_info() {
    *TORQUE_LAYOUT_LOADER_SCHEMA_VERSION_MISMATCH_ABORTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"SchemaVersionMismatchAborts".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1220)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1220), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1220), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderSchemaVersionMismatchAbortsTest>(TestFactoryImpl::<TorqueLayoutLoaderSchemaVersionMismatchAbortsTest>::new_torque_layout_loader_schema_version_mismatch_aborts_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderSchemaVersionMismatchAbortsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_SCHEMA_VERSION_MISMATCH_ABORTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderSchemaVersionMismatchAbortsTestVtable {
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
pub struct TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest, base: Test);

impl TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest {
    pub unsafe fn test_body(&self) {
        // A layout JSON generated for another configuration describes offsets
        // this Torque run does not target. While the .tq field blocks exist a
        // mismatch also shows up as a field mismatch; once they are gone this
        // check is all that catches a stale layout JSON.
        rt::object!(string, layout_json = test_layout_json(1, 0, c"Map".p(), c"Smi".p(), Ptr::null()));
        let mut tagged = rt::room!(string);
        {
            rt::temp!(t, string);
            to_string(t.p().raw(), TAGGED_SIZE);
            add_str(tagged.p(), c"\"tagged_size\": ".p(), t.live());
        }
        let _tagged = rt::guard(tagged.p());
        let pos = layout_json.find(tagged.p(), 0);
        assert_ne_4!(
            pos.p(),
            NPOS_STATIC.p(),
            c"pos",
            c"std::string::npos",
            c"../../test/unittests/torque/torque-unittest.cc",
            1234
        );
        {
            let a = tagged.size();
            rt::temp!(t, string);
            to_string(t.p().raw(), TAGGED_SIZE * 2);
            rt::object!(string, t_2 = add_str(c"\"tagged_size\": ".p(), t.live()));
            layout_json.replace(pos, a, t_2);
        }
        expect_failing_layout_compilation(
            Ptr::to(&mut rt::scoped(string::with_value(*TEST_LAYOUT_CLASS.p(), rt::zeroed!(allocator<i8>))).0),
            layout_json,
            /* use_cpp_layouts= */ false,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"does not match this build configuration".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_A_MISMATCHED_BUILD_CONFIGURATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_a_mismatched_build_configuration_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_A_MISMATCHED_BUILD_CONFIGURATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"RejectsAMismatchedBuildConfiguration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1226)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1226), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1226), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest>::new_torque_layout_loader_rejects_a_mismatched_build_configuration_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_A_MISMATCHED_BUILD_CONFIGURATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderRejectsAMismatchedBuildConfigurationTestVtable {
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
pub struct TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest, base: Test);

impl TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest {
    pub unsafe fn test_body(&self) {
        rt::object!(string, layout_json = test_layout_json(1, 0, c"Map".p(), c"Smi".p(), Ptr::null()));
        let start = layout_json.find_str(c"\"config\": {".p(), 0);
        let end = layout_json.find_str(c"\"classes\"".p(), 0);
        assert_ne_4!(
            start.p(),
            NPOS_STATIC.p(),
            c"start",
            c"std::string::npos",
            c"../../test/unittests/torque/torque-unittest.cc",
            1246
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_usize_usize(c"start".p(), c"end".p(), start.p(), end.p()));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/torque/torque-unittest.cc".p(),
                            1247,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        layout_json.erase_usize(start, end.wrapping_sub(start));
        expect_failing_layout_compilation(
            Ptr::to(&mut rt::scoped(string::with_value(*TEST_LAYOUT_CLASS.p(), rt::zeroed!(allocator<i8>))).0),
            layout_json,
            /* use_cpp_layouts= */ false,
            Ptr::to(&mut rt::scoped(string::with_value(c"missing key \"config\"".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_A_LAYOUT_JSON_WITHOUT_A_CONFIG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_a_layout_json_without_a_config_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_A_LAYOUT_JSON_WITHOUT_A_CONFIG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"RejectsALayoutJsonWithoutAConfig".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1242)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1242), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1242), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest>::new_torque_layout_loader_rejects_a_layout_json_without_a_config_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_A_LAYOUT_JSON_WITHOUT_A_CONFIG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderRejectsALayoutJsonWithoutAConfigTestVtable {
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
pub struct TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest, base: Test);

impl TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest {
    pub unsafe fn test_body(&self) {
        // No TestLayout class in the source at all; the record is unconsumed.
        rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_layout_json(1, 0, c"Map".p(), c"Smi".p(), Ptr::null()));
        expect_successful_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ false);
    }
}

pub static TORQUE_LAYOUT_LOADER_RECORDS_WITHOUT_CONSUMER_ARE_SKIPPED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_records_without_consumer_are_skipped_test_test_info() {
    *TORQUE_LAYOUT_LOADER_RECORDS_WITHOUT_CONSUMER_ARE_SKIPPED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"RecordsWithoutConsumerAreSkipped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1254)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1254), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1254), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest>(TestFactoryImpl::<TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest>::new_torque_layout_loader_records_without_consumer_are_skipped_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_RECORDS_WITHOUT_CONSUMER_ARE_SKIPPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderRecordsWithoutConsumerAreSkippedTestVtable {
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
pub struct TorqueLayoutLoaderImporterImportsBodyLessClassTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterImportsBodyLessClassTest, base: Test);

impl TorqueLayoutLoaderImporterImportsBodyLessClassTest {
    pub unsafe fn test_body(&self) {
        // Import builds the fields from the record; the verifier then
        // cross-checks the computed layout against the same record.
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_BODY_LESS_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_layout_json(1, 0, c"Map".p(), c"Smi".p(), Ptr::null()));
        expect_successful_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_IMPORTS_BODY_LESS_CLASS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_imports_body_less_class_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_IMPORTS_BODY_LESS_CLASS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterImportsBodyLessClass".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1260)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1260), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1260), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterImportsBodyLessClassTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterImportsBodyLessClassTest>::new_torque_layout_loader_importer_imports_body_less_class_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterImportsBodyLessClassTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_IMPORTS_BODY_LESS_CLASS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterImportsBodyLessClassTestVtable {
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
pub struct TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest, base: Test);

impl TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_BODY_LESS_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_config());
        rt::object!(string, t_2 = add_str(c"{\"schema_version\": 1, ".p(), t_3));
        rt::object!(string, t_4 = add_string(t_2, c"\"classes\": []}".p()));
        rt::scoped!(string, t_5 = string::with_value(c"has no layout record".p(), rt::zeroed!(allocator<i8>)));
        expect_failing_layout_compilation(t.p(), t_4, /* use_cpp_layouts= */ true, t_5.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REQUIRES_RECORD_FOR_BODY_LESS_CLASS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_requires_record_for_body_less_class_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REQUIRES_RECORD_FOR_BODY_LESS_CLASS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterRequiresRecordForBodyLessClass".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1267)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1267), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1267), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest>::new_torque_layout_loader_importer_requires_record_for_body_less_class_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REQUIRES_RECORD_FOR_BODY_LESS_CLASS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterRequiresRecordForBodyLessClassTestVtable {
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
pub struct TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest, base: Test);

impl TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_layout_json(1, 0, c"Map".p(), c"Smi".p(), Ptr::null()));
        expect_successful_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_TQ_FIELD_BLOCK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_replaces_matching_tq_field_block_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_TQ_FIELD_BLOCK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterReplacesMatchingTqFieldBlock".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1274)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1274), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1274), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest>::new_torque_layout_loader_importer_replaces_matching_tq_field_block_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_TQ_FIELD_BLOCK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterReplacesMatchingTqFieldBlockTestVtable {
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
pub struct TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest, base: Test);

impl TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest {
    pub unsafe fn test_body(&self) {
        // A class template in the layout JSON maps to the base class of its
        // instantiations, since Torque has no generic class types.
        let source = c"\n    extern class CppGCManagedBase extends HeapObject;\n    @cppObjectLayoutDefinition\n    extern class TestLayout extends HeapObject {\n      a: Smi;\n      b: CppGCManagedBase;\n    }\n  ".p();
        rt::scoped!(string, t = string::with_value(source, rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_layout_json(1, 0, /* type_b= */ c"CppGCManaged".p(), c"Smi".p(), Ptr::null()));
        expect_successful_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_CLASS_TEMPLATE_ARGUMENT_IS_TYPED_BY_ITS_BASE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_class_template_argument_is_typed_by_its_base_test_test_info() {
    *TORQUE_LAYOUT_LOADER_CLASS_TEMPLATE_ARGUMENT_IS_TYPED_BY_ITS_BASE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ClassTemplateArgumentIsTypedByItsBase".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1279)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1279), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1279), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest>(TestFactoryImpl::<TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest>::new_torque_layout_loader_class_template_argument_is_typed_by_its_base_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_CLASS_TEMPLATE_ARGUMENT_IS_TYPED_BY_ITS_BASE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderClassTemplateArgumentIsTypedByItsBaseTestVtable {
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
pub struct TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest, base: Test);

impl TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest {
    pub unsafe fn test_body(&self) {
        // The record has b: Smi, the .tq field block b: Map. The strict
        // comparison must fail rather than silently replace the block.
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_layout_json(1, 0, /* type_b= */ c"Smi".p(), c"Smi".p(), Ptr::null()));
        rt::scoped!(string, t_3 = string::with_value(c"differs from C++ field".p(), rt::zeroed!(allocator<i8>)));
        expect_failing_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ true, t_3.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MISMATCHED_TQ_FIELD_BLOCK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_rejects_mismatched_tq_field_block_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MISMATCHED_TQ_FIELD_BLOCK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterRejectsMismatchedTqFieldBlock".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1295)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1295), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1295), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest>::new_torque_layout_loader_importer_rejects_mismatched_tq_field_block_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MISMATCHED_TQ_FIELD_BLOCK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterRejectsMismatchedTqFieldBlockTestVtable {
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
pub struct TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest, base: Test);

impl TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest {
    pub unsafe fn test_body(&self) {
        // Both fields differ; the comparison reports each one instead of
        // stopping at the first.
        rt::local!(result, TorqueCompilerResult);
        {
            rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_CLASS.p(), rt::zeroed!(allocator<i8>)));
            rt::object!(
                string,
                t_2 = test_layout_json(
                    1,
                    /* offset_b_delta= */ 0,
                    /* type_b= */ c"Smi".p(),
                    /* type_a= */ c"HeapObject".p(),
                    Ptr::null()
                )
            );
            test_compile_torque_with_layout(result, t.p(), t_2, /* use_cpp_layouts= */ true, Ptr::null());
        }
        let _result = rt::guard(result);
        rt::scoped!(vector<string, allocator<string>>, mismatches = vector::<string, allocator<string>>::new());
        for message in rt::each(result.messages.begin_mut().__i, result.messages.end_mut().__i) {
            if message.message.find_str(c"differs from C++ field".p(), 0) != usize::MAX {
                mismatches.push_back_copy_3(message.message.p());
            }
        }
        assert_eq!(
            Ptr::to(&mut mismatches.size()),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"mismatches.size()",
            c"2u",
            c"../../test/unittests/torque/torque-unittest.cc",
            1317
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    PolymorphicMatcher<HasSubstrMatcher>,
                    t = has_substr::<7>(Ptr::new(rt::literal(b"a: Smi\0")))
                );
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"mismatches[0]".p(), mismatches.index_mut(0));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".p(),
                        1318,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    PolymorphicMatcher<HasSubstrMatcher>,
                    t = has_substr::<14>(Ptr::new(rt::literal(b"a: HeapObject\0")))
                );
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"mismatches[0]".p(), mismatches.index_mut(0));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".p(),
                        1319,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    PolymorphicMatcher<HasSubstrMatcher>,
                    t = has_substr::<7>(Ptr::new(rt::literal(b"b: Map\0")))
                );
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"mismatches[1]".p(), mismatches.index_mut(1));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".p(),
                        1320,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t = has_substr::<7>(Ptr::new(rt::literal(b"b: Smi\0"))));
            rt::object!(
                PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
            );
            t_2.call_string::<false>(gtest_ar.p(), c"mismatches[1]".p(), mismatches.index_mut(1));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/torque/torque-unittest.cc".p(),
                    1321,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REPORTS_EVERY_MISMATCHED_FIELD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_reports_every_mismatched_field_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REPORTS_EVERY_MISMATCHED_FIELD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterReportsEveryMismatchedField".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1303)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1303), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1303), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest>::new_torque_layout_loader_importer_reports_every_mismatched_field_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REPORTS_EVERY_MISMATCHED_FIELD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterReportsEveryMismatchedFieldTestVtable {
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

/// The tail exercises the flexible-array path of the verifier and the
/// importer; the length field indexes it.
pub static TEST_LAYOUT_TAIL_CLASS: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"\n  @cppObjectLayoutDefinition\n  extern class TestBlob extends HeapObject {\n    const length: Smi;\n    bytes[length]: uint8;\n  }\n".as_ptr()));

pub static TEST_LAYOUT_TAIL_BODY_LESS_CLASS: rt::Const<Ptr<i8>> =
    rt::Const::new(Ptr::new(c"\n  @cppObjectLayoutDefinition\n  extern class TestBlob extends HeapObject;\n".as_ptr()));

pub unsafe fn test_tail_json(ret: Ptr<string>, length_field: Ptr<i8>, no_tail: bool) {
    let t = TAGGED_SIZE as usize;
    rt::object!(s = stringstream::construct());
    {
        rt::temp!(t_2, string);
        print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_string(print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"{\"schema_version\": 1, ".p()), {
            test_config(t_2.p());
            t_2.live()
        }), c"\"classes\": [{".p()), c"\"cpp_name\": \"v8::internal::TestBlob\", ".p()), c"\"base\": \"v8::internal::HeapObject\", ".p()), c"\"base_size\": ".p()).shl_usize(t), c", \"size\": ".p()).shl_usize(2 * t), c", \"alignment\": ".p()).shl_usize(t), c", \"fields\": [".p()), c"{\"cpp_name\": \"length_\", \"cpp_type\": \"TaggedMember<Smi>\", \"offset\": ".p()).shl_usize(t), c", \"size\": ".p()).shl_usize(t), c", \"storage\": {\"kind\": \"tagged\", \"arg\": ".p()), c"{\"kind\": \"name\", \"name\": \"Smi\"}}, ".p()), c"\"annotations\": [{\"name\": \"V8_TQ_CONST\"}]}], ".p()), c"\"tail\": {\"cpp_name\": \"flexible_array_member_data_\", ".p()), c"\"cpp_element_type\": \"uint8_t\", ".p()), c"\"offset\": ".p()).shl_usize(2 * t), c", \"element_size\": 1, ".p()), c"\"element_storage\": {\"kind\": \"int\", \"width\": 1, \"signed\": false}, ".p()), c"\"annotations\": [{\"name\": \"V8_TQ_NAME\", \"arg\": \"bytes\"}]}, ".p()), c"\"annotations\": [".p());
    }
    if !length_field.is_null() {
        print_str(
            print_str(
                print_str(
                    s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    c"{\"name\": \"V8_TQ_TAIL_LENGTH\", \"arg\": \"".p(),
                ),
                length_field,
            ),
            c"\"}".p(),
        );
    }
    if no_tail {
        if !length_field.is_null() {
            print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", ".p());
        }
        print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"{\"name\": \"V8_TQ_NO_TAIL\"}".p());
    }
    print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"]}]}".p());
    s.str(ret);
}

/// A named-constant array extent cannot be folded into a static class
/// size; the record carries both the numeric extent and the Torque
/// constant name.
pub static TEST_LAYOUT_NAMED_EXTENT_CLASS: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"\n  const kTestExtent: constexpr int31 generates '2';\n  @cppObjectLayoutDefinition\n  extern class TestExtent extends HeapObject {\n    a[kTestExtent]: Smi;\n  }\n".as_ptr()));

pub unsafe fn test_named_extent_json(ret: Ptr<string>) {
    let t = TAGGED_SIZE as usize;
    rt::object!(s = stringstream::construct());
    {
        rt::temp!(t_2, string);
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
                                                    print_str(
                                                        print_str(
                                                            print_string(
                                                                print_str(
                                                                    s.cast::<u8>()
                                                                        .add(offset_of!(stringstream, vptr_16))
                                                                        .cast(),
                                                                    c"{\"schema_version\": 1, ".p(),
                                                                ),
                                                                {
                                                                    test_config(t_2.p());
                                                                    t_2.live()
                                                                },
                                                            ),
                                                            c"\"classes\": [{".p(),
                                                        ),
                                                        c"\"cpp_name\": \"v8::internal::TestExtent\", ".p(),
                                                    ),
                                                    c"\"base\": \"v8::internal::HeapObject\", ".p(),
                                                ),
                                                c"\"base_size\": ".p(),
                                            )
                                            .shl_usize(t),
                                            c", \"size\": ".p(),
                                        )
                                        .shl_usize(3 * t),
                                        c", \"alignment\": ".p(),
                                    )
                                    .shl_usize(t),
                                    c", \"fields\": [".p(),
                                ),
                                c"{\"cpp_name\": \"a_\", \"cpp_type\": \"TaggedMember<Object>\", \"offset\": ".p(),
                            )
                            .shl_usize(t),
                            c", \"size\": ".p(),
                        )
                        .shl_usize(2 * t),
                        c", \"storage\": {\"kind\": \"tagged\", \"arg\": ".p(),
                    ),
                    c"{\"kind\": \"name\", \"name\": \"Smi\"}}, \"array_extent\": 2, ".p(),
                ),
                c"\"annotations\": [{\"name\": \"V8_TQ_EXTENT_NAME\", ".p(),
            ),
            c"\"arg\": \"kTestExtent\"}]}]}]}".p(),
        );
    }
    s.str(ret);
}

/// TEST_LAYOUT_CLASS with field a declared as the override target.
pub static TEST_LAYOUT_OVERRIDE_CLASS: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"\n  @cppObjectLayoutDefinition\n  extern class TestLayout extends HeapObject {\n    a: SmiTagged<uint31>;\n    b: Map;\n  }\n".as_ptr()));

/// One scalar field on top of HeapObject. The storage record is the
/// only input the Torque type is derived from, so declaring the class
/// with the expected type turns the strict comparison into an assertion
/// on the derivation.
pub unsafe fn test_scalar_class(ret: Ptr<string>, field: Ptr<string>) {
    // "T" names a field called value of type T; "n: T" names it n.
    let mut spelled = rt::room!(string);
    if field.find_2(b':' as i8, 0) == usize::MAX {
        add_str_copy(spelled.p(), c"value: ".p(), field);
    } else {
        spelled = string::new_copy(field);
    }
    let _spelled = rt::guard(spelled.p());
    rt::object!(
        string,
        t = add_str_copy(
            c"@cppObjectLayoutDefinition\nextern class TestScalar extends HeapObject {\n  ".p(),
            spelled.p()
        )
    );
    add_string(ret, t, c";\n}\n".p());
}

pub unsafe fn test_scalar_json(ret: Ptr<string>, storage: Ptr<string>, size: usize, annotations: Ptr<i8>) {
    let t = TAGGED_SIZE as usize;
    rt::object!(s = stringstream::construct());
    {
        rt::temp!(t_2, string);
        print_string(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
                                                    print_string(
                                                        print_str(
                                                            s.cast::<u8>()
                                                                .add(offset_of!(stringstream, vptr_16))
                                                                .cast(),
                                                            c"{\"schema_version\": 1, ".p(),
                                                        ),
                                                        {
                                                            test_config(t_2.p());
                                                            t_2.live()
                                                        },
                                                    ),
                                                    c"\"classes\": [{".p(),
                                                ),
                                                c"\"cpp_name\": \"v8::internal::TestScalar\", ".p(),
                                            ),
                                            c"\"base\": \"v8::internal::HeapObject\", ".p(),
                                        ),
                                        c"\"base_size\": ".p(),
                                    )
                                    .shl_usize(t),
                                    c", \"size\": ".p(),
                                )
                                .shl_usize(t.wrapping_add(size)),
                                c", \"alignment\": ".p(),
                            )
                            .shl_usize(t),
                            c", \"fields\": [".p(),
                        ),
                        c"{\"cpp_name\": \"value_\", \"offset\": ".p(),
                    )
                    .shl_usize(t),
                    c", \"size\": ".p(),
                )
                .shl_usize(size),
                c", \"storage\": ".p(),
            ),
            storage,
        );
    }
    if !annotations.is_null() {
        print_str(
            print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", \"annotations\": ".p()),
            annotations,
        );
    }
    print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"}]}]}".p());
    s.str(ret);
}

/// A "bitfield" storage named Test::BitFields; by default one bit followed by a
/// three-bit field.
pub unsafe fn test_bit_field_storage(ret: Ptr<string>, bits: Ptr<string>) {
    rt::object!(
        string,
        t = add_str_copy(
            c"{\"kind\": \"bitfield\", \"name\": \"Test::BitFields\", \"width\": 1, \"bits\": [".p(),
            bits
        )
    );
    add_string(ret, t, c"]}".p());
}

/// The positions JSON for TEST_LAYOUT_CLASS and its variants.
pub static TEST_LAYOUT_POSITIONS: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"{\"schema_version\": 1,\n  \"classes\": [{\"cpp_name\": \"v8::internal::TestLayout\",\n    \"position\": \"src/objects/test-layout.h:10:1\",\n    \"members\": {\"a_\": \"src/objects/test-layout.h:11:3\",\n                \"b_\": \"src/objects/test-layout.h:12:3\"}}]}".as_ptr()));

/// The same layout, with the class omitting its tail (V8_TQ_NO_TAIL)
/// instead of indexing it: only the fixed header becomes Torque fields.
pub unsafe fn test_no_tail_json(ret: Ptr<string>, also_index_the_tail: bool) {
    test_tail_json(ret, if also_index_the_tail { c"length".p() } else { Ptr::null() }, /* no_tail= */ true);
}

pub static TEST_LAYOUT_NO_TAIL_CLASS: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(
    c"\n  @cppObjectLayoutDefinition\n  extern class TestBlob extends HeapObject {\n    const length: Smi;\n  }\n"
        .as_ptr(),
));

/// Tail lengths can be expressions over preceding fields.
pub static TEST_LAYOUT_EXPRESSION_TAIL_CLASS: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"\n  @cppObjectLayoutDefinition\n  extern class TestBlob extends HeapObject {\n    const length: Smi;\n    bytes[Convert<intptr>(length) * 2]: uint8;\n  }\n".as_ptr()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest, base: Test);

impl TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_EXPRESSION_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_tail_json(c"Convert<intptr>(length) * 2".p(), false));
        expect_successful_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTS_A_TAIL_WITH_AN_EXPRESSION_LENGTH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_imports_a_tail_with_an_expression_length_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTS_A_TAIL_WITH_AN_EXPRESSION_LENGTH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImportsATailWithAnExpressionLength".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1481)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1481), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImportsATailWithAnExpressionLengthTest>(TestFactoryImpl::<TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest>::new_torque_layout_loader_imports_a_tail_with_an_expression_length_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImportsATailWithAnExpressionLengthTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTS_A_TAIL_WITH_AN_EXPRESSION_LENGTH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImportsATailWithAnExpressionLengthTestVtable {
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
pub struct TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest, base: Test);

impl TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_TAIL_BODY_LESS_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_tail_json(c"Convert<intptr>(length) * 2".p(), false));
        expect_successful_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTS_A_BODY_LESS_TAIL_WITH_AN_EXPRESSION_LENGTH_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_imports_a_body_less_tail_with_an_expression_length_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTS_A_BODY_LESS_TAIL_WITH_AN_EXPRESSION_LENGTH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImportsABodyLessTailWithAnExpressionLength".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1487)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1487), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1487), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest>(TestFactoryImpl::<TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest>::new_torque_layout_loader_imports_a_body_less_tail_with_an_expression_length_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTS_A_BODY_LESS_TAIL_WITH_AN_EXPRESSION_LENGTH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImportsABodyLessTailWithAnExpressionLengthTestVtable {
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
pub struct TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest, base: Test);

impl TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest {
    pub unsafe fn test_body(&self) {
        // A compound extent must compare on its structure. Mapping every
        // unsupported expression to one placeholder would let these two match.
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_EXPRESSION_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_tail_json(c"Convert<intptr>(length) * 4".p(), false));
        rt::scoped!(string, t_3 = string::with_value(c"(Convert<intptr>(length) * 4)".p(), rt::zeroed!(allocator<i8>)));
        expect_failing_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ true, t_3.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_A_COMPLEX_EXTENT_THAT_DIFFERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_a_complex_extent_that_differs_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_A_COMPLEX_EXTENT_THAT_DIFFERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"RejectsAComplexExtentThatDiffers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1493)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1493), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1493), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest>::new_torque_layout_loader_rejects_a_complex_extent_that_differs_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_A_COMPLEX_EXTENT_THAT_DIFFERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderRejectsAComplexExtentThatDiffersTestVtable {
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
pub struct TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest, base: Test);

impl TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_EXPRESSION_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_tail_json(c"Convert<intptr>(length) * 4".p(), false));
        rt::scoped!(
            string,
            t_3 = string::with_value(c"Torque uses a different index expression".p(), rt::zeroed!(allocator<i8>))
        );
        expect_failing_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ false, t_3.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_A_COMPLEX_EXTENT_THAT_DIFFERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_a_complex_extent_that_differs_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_A_COMPLEX_EXTENT_THAT_DIFFERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"VerifierRejectsAComplexExtentThatDiffers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1502)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1502), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1502), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest>::new_torque_layout_loader_verifier_rejects_a_complex_extent_that_differs_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_A_COMPLEX_EXTENT_THAT_DIFFERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsAComplexExtentThatDiffersTestVtable {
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
pub struct TorqueLayoutLoaderRejectsAMalformedTailLengthTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderRejectsAMalformedTailLengthTest, base: Test);

impl TorqueLayoutLoaderRejectsAMalformedTailLengthTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_tail_json(c"length +".p(), false));
        rt::scoped!(string, t_3 = string::with_value(c"unexpected end of input".p(), rt::zeroed!(allocator<i8>)));
        expect_failing_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ true, t_3.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_A_MALFORMED_TAIL_LENGTH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_a_malformed_tail_length_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_A_MALFORMED_TAIL_LENGTH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"RejectsAMalformedTailLength".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1509)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1509), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1509), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderRejectsAMalformedTailLengthTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsAMalformedTailLengthTest>::new_torque_layout_loader_rejects_a_malformed_tail_length_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderRejectsAMalformedTailLengthTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_A_MALFORMED_TAIL_LENGTH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderRejectsAMalformedTailLengthTestVtable {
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
pub struct TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest, base: Test);

impl TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest {
    pub unsafe fn test_body(&self) {
        // V8_TQ_NO_TAIL: the C++ class has a flexible array member Torque
        // does not model, so the fields stop at the fixed header.
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_NO_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_no_tail_json(false));
        expect_successful_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTS_FIXED_HEADER_WITH_NO_TAIL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_imports_fixed_header_with_no_tail_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTS_FIXED_HEADER_WITH_NO_TAIL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImportsFixedHeaderWithNoTail".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1515)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1515), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1515), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImportsFixedHeaderWithNoTailTest>(TestFactoryImpl::<TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest>::new_torque_layout_loader_imports_fixed_header_with_no_tail_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImportsFixedHeaderWithNoTailTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTS_FIXED_HEADER_WITH_NO_TAIL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImportsFixedHeaderWithNoTailTestVtable {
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
pub struct TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest, base: Test);

impl TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_NO_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_no_tail_json(/* also_index_the_tail= */ true));
        rt::scoped!(
            string,
            t_3 = string::with_value(
                c"V8_TQ_TAIL_LENGTH and V8_TQ_NO_TAIL are exclusive".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        expect_failing_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ true, t_3.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_A_TAIL_THAT_IS_BOTH_INDEXED_AND_OMITTED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_a_tail_that_is_both_indexed_and_omitted_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_A_TAIL_THAT_IS_BOTH_INDEXED_AND_OMITTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"RejectsATailThatIsBothIndexedAndOmitted".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1522)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1522), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1522), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest>::new_torque_layout_loader_rejects_a_tail_that_is_both_indexed_and_omitted_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_A_TAIL_THAT_IS_BOTH_INDEXED_AND_OMITTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderRejectsATailThatIsBothIndexedAndOmittedTestVtable {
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
pub struct TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest, base: Test);

impl TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest {
    pub unsafe fn test_body(&self) {
        // The tail contributes no field, so a Torque class that does declare
        // one no longer matches the record.
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_no_tail_json(false));
        rt::scoped!(
            string,
            t_3 = string::with_value(c".tq declares 2 field(s), C++ 1".p(), rt::zeroed!(allocator<i8>))
        );
        expect_failing_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ true, t_3.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_OMITTED_TAIL_STILL_REJECTS_AN_INDEXED_FIELD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_omitted_tail_still_rejects_an_indexed_field_test_test_info() {
    *TORQUE_LAYOUT_LOADER_OMITTED_TAIL_STILL_REJECTS_AN_INDEXED_FIELD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"OmittedTailStillRejectsAnIndexedField".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1529)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1529), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1529), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest>(TestFactoryImpl::<TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest>::new_torque_layout_loader_omitted_tail_still_rejects_an_indexed_field_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_OMITTED_TAIL_STILL_REJECTS_AN_INDEXED_FIELD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderOmittedTailStillRejectsAnIndexedFieldTestVtable {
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
pub struct TorqueLayoutLoaderVerifierAcceptsTailedRecordTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderVerifierAcceptsTailedRecordTest, base: Test);

impl TorqueLayoutLoaderVerifierAcceptsTailedRecordTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_tail_json(c"length".p(), false));
        expect_successful_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ false);
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_TAILED_RECORD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_accepts_tailed_record_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_TAILED_RECORD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"VerifierAcceptsTailedRecord".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1537)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1537), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1537), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderVerifierAcceptsTailedRecordTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierAcceptsTailedRecordTest>::new_torque_layout_loader_verifier_accepts_tailed_record_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderVerifierAcceptsTailedRecordTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_TAILED_RECORD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderVerifierAcceptsTailedRecordTestVtable {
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
pub struct TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest, base: Test);

impl TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_TAIL_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_tail_json(c"other".p(), false));
        rt::scoped!(string, t_3 = string::with_value(c"indexed by".p(), rt::zeroed!(allocator<i8>)));
        expect_failing_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ false, t_3.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_TAIL_INDEX_MISMATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_tail_index_mismatch_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_TAIL_INDEX_MISMATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"VerifierRejectsTailIndexMismatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1542)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1542), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1542), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest>::new_torque_layout_loader_verifier_rejects_tail_index_mismatch_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_TAIL_INDEX_MISMATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsTailIndexMismatchTestVtable {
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
pub struct TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest, base: Test);

impl TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest {
    pub unsafe fn test_body(&self) {
        // Import builds the indexed field from the tail record; the
        // verifier then cross-checks element size, index, and header size.
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_TAIL_BODY_LESS_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_tail_json(c"length".p(), false));
        expect_successful_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_IMPORTS_TAILED_BODY_LESS_CLASS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_imports_tailed_body_less_class_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_IMPORTS_TAILED_BODY_LESS_CLASS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterImportsTailedBodyLessClass".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1547)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1547), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1547), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterImportsTailedBodyLessClassTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest>::new_torque_layout_loader_importer_imports_tailed_body_less_class_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterImportsTailedBodyLessClassTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_IMPORTS_TAILED_BODY_LESS_CLASS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterImportsTailedBodyLessClassTestVtable {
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
pub struct TorqueLayoutLoaderImporterAppliesTypeOverrideTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterAppliesTypeOverrideTest, base: Test);

impl TorqueLayoutLoaderImporterAppliesTypeOverrideTest {
    pub unsafe fn test_body(&self) {
        // The type derived from the record's storage is Smi; only the
        // V8_TQ_TYPE override makes the strict comparison pass.
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_OVERRIDE_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(
            string,
            t_2 = test_layout_json(1, 0, c"Map".p(), c"Smi".p(), /* type_override_a= */ c"SmiTagged<uint31>".p())
        );
        expect_successful_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_APPLIES_TYPE_OVERRIDE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_applies_type_override_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_APPLIES_TYPE_OVERRIDE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterAppliesTypeOverride".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1555)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1555), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1555), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterAppliesTypeOverrideTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterAppliesTypeOverrideTest>::new_torque_layout_loader_importer_applies_type_override_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterAppliesTypeOverrideTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_APPLIES_TYPE_OVERRIDE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterAppliesTypeOverrideTestVtable {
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
pub struct TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest, base: Test);

impl TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest {
    pub unsafe fn test_body(&self) {
        // The grammar reports the parse failure itself; with the positions
        // JSON the error points at the annotation's C++ header.
        rt::local!(result, TorqueCompilerResult);
        {
            rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_OVERRIDE_CLASS.p(), rt::zeroed!(allocator<i8>)));
            rt::object!(
                string,
                t_2 = test_layout_json(1, 0, c"Map".p(), c"Smi".p(), /* type_override_a= */ c"Smi |".p())
            );
            test_compile_torque_with_layout(
                result,
                t.p(),
                t_2,
                /* use_cpp_layouts= */ true,
                *TEST_LAYOUT_POSITIONS.p(),
            );
        }
        let _result = rt::guard(result);
        assert_false!(
            result.messages.empty(),
            c"../../test/unittests/torque/torque-unittest.cc",
            c"result.messages.empty()",
            1572
        );
        let message = result.messages.front_mut();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    PolymorphicMatcher<HasSubstrMatcher>,
                    t = has_substr::<24>(Ptr::new(rt::literal(b"unexpected end of input\0")))
                );
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"message.message".p(), message.message.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".p(),
                        1574,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        assert_true!(
            message.position.base.has_value_2(),
            c"../../test/unittests/torque/torque-unittest.cc",
            c"message.position.has_value()",
            1575
        );
        rt::object!(
            source_map_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct_from_source_file_map(
                result.source_file_map.deref_mut()
            )
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 26], ()>(c"SourceFileMap::PathFromV8Root(message.position->source)".p(), c"\"src/objects/test-layout.h\"".p(), SourceFileMap::path_from_v8_root(message.position.source), Ptr::new(rt::literal(b"src/objects/test-layout.h\0"))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/torque/torque-unittest.cc".p(),
                    1578,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MALFORMED_TYPE_OVERRIDE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_rejects_malformed_type_override_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MALFORMED_TYPE_OVERRIDE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterRejectsMalformedTypeOverride".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1565)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1565), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1565), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest>::new_torque_layout_loader_importer_rejects_malformed_type_override_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MALFORMED_TYPE_OVERRIDE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterRejectsMalformedTypeOverrideTestVtable {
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
pub struct TorqueLayoutLoaderImporterFallsBackToClassPositionTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterFallsBackToClassPositionTest, base: Test);

impl TorqueLayoutLoaderImporterFallsBackToClassPositionTest {
    pub unsafe fn test_body(&self) {
        // Without the positions JSON the same error points at the .tq class
        // declaration.
        rt::local!(result, TorqueCompilerResult);
        {
            rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_OVERRIDE_CLASS.p(), rt::zeroed!(allocator<i8>)));
            rt::object!(
                string,
                t_2 = test_layout_json(1, 0, c"Map".p(), c"Smi".p(), /* type_override_a= */ c"Smi |".p())
            );
            test_compile_torque_with_layout(result, t.p(), t_2, /* use_cpp_layouts= */ true, Ptr::null());
        }
        let _result = rt::guard(result);
        assert_false!(
            result.messages.empty(),
            c"../../test/unittests/torque/torque-unittest.cc",
            c"result.messages.empty()",
            1588
        );
        let message = result.messages.front_mut();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    PolymorphicMatcher<HasSubstrMatcher>,
                    t = has_substr::<24>(Ptr::new(rt::literal(b"unexpected end of input\0")))
                );
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"message.message".p(), message.message.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".p(),
                        1590,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        assert_true!(
            message.position.base.has_value_2(),
            c"../../test/unittests/torque/torque-unittest.cc",
            c"message.position.has_value()",
            1591
        );
        rt::object!(
            source_map_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct_from_source_file_map(
                result.source_file_map.deref_mut()
            )
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(PolymorphicMatcher<EndsWithMatcher>, t = ends_with::<4>(Ptr::new(rt::literal(b".tq\0"))));
            rt::object!(
                PredicateFormatterFromMatcher<PolymorphicMatcher<EndsWithMatcher>>,
                t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<EndsWithMatcher>>(t)
            );
            t_2.call_string::<false>(
                gtest_ar.p(),
                c"SourceFileMap::PathFromV8Root(message.position->source)".p(),
                SourceFileMap::path_from_v8_root(message.position.source),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/torque/torque-unittest.cc".p(),
                    1594,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_FALLS_BACK_TO_CLASS_POSITION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_falls_back_to_class_position_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_FALLS_BACK_TO_CLASS_POSITION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterFallsBackToClassPosition".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1581)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1581), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1581), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterFallsBackToClassPositionTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterFallsBackToClassPositionTest>::new_torque_layout_loader_importer_falls_back_to_class_position_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterFallsBackToClassPositionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_FALLS_BACK_TO_CLASS_POSITION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterFallsBackToClassPositionTestVtable {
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
pub struct TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest, base: Test);

impl TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest {
    pub unsafe fn test_body(&self) {
        {
            rt::scoped!(string, t = string::with_value(c"uint32".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_3 = test_scalar_class(t.p()));
            rt::scoped!(
                string,
                t_4 = string::with_value(
                    c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".p(),
                    rt::zeroed!(allocator<i8>)
                )
            );
            rt::object!(string, t_2 = test_scalar_json(t_4.p(), 4, Ptr::null()));
            expect_successful_layout_compilation(t_3, t_2, /* use_cpp_layouts= */ true);
        }
        rt::scoped!(string, t = string::with_value(c"int32".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_scalar_class(t.p()));
        rt::scoped!(
            string,
            t_3 = string::with_value(
                c"{\"kind\": \"int\", \"width\": 4, \"signed\": true}".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_4 = test_scalar_json(t_3.p(), 4, Ptr::null()));
        expect_successful_layout_compilation(t_2, t_4, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_DERIVES_INT_TYPE_FROM_WIDTH_AND_SIGN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_derives_int_type_from_width_and_sign_test_test_info() {
    *TORQUE_LAYOUT_LOADER_DERIVES_INT_TYPE_FROM_WIDTH_AND_SIGN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"DerivesIntTypeFromWidthAndSign".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1597)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1597), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1597), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest>(TestFactoryImpl::<TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest>::new_torque_layout_loader_derives_int_type_from_width_and_sign_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_DERIVES_INT_TYPE_FROM_WIDTH_AND_SIGN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderDerivesIntTypeFromWidthAndSignTestVtable {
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
pub struct TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest, base: Test);

impl TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest {
    pub unsafe fn test_body(&self) {
        // A member written through uintptr_t: the layout JSON names the C++
        // alias, and the loader maps it to a Torque type. The width alone
        // would give uint64 here and uint32 on a 32-bit target.
        rt::scoped!(string, t = string::with_value(c"uintptr".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_6 = test_scalar_class(t.p()));
        rt::temp!(t_5, string);
        to_string(t_5.p().raw(), SYSTEM_POINTER_SIZE);
        rt::object!(string, t_4 = add_str(c"{\"kind\": \"int\", \"width\": ".p(), t_5.live()));
        rt::object!(string, t_3 = add_string(t_4, c", \"signed\": false, \"pointer_width_alias\": \"uintptr_t\"}".p()));
        rt::object!(string, t_2 = test_scalar_json(t_3, SYSTEM_POINTER_SIZE as usize, Ptr::null()));
        expect_successful_layout_compilation(t_6, t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_DERIVES_POINTER_WIDTH_ALIAS_AS_UINTPTR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_derives_pointer_width_alias_as_uintptr_test_test_info() {
    *TORQUE_LAYOUT_LOADER_DERIVES_POINTER_WIDTH_ALIAS_AS_UINTPTR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"DerivesPointerWidthAliasAsUintptr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1608)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1608), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1608), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest>(TestFactoryImpl::<TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest>::new_torque_layout_loader_derives_pointer_width_alias_as_uintptr_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_DERIVES_POINTER_WIDTH_ALIAS_AS_UINTPTR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderDerivesPointerWidthAliasAsUintptrTestVtable {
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
pub struct TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest, base: Test);

impl TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest {
    pub unsafe fn test_body(&self) {
        // The same storage without the alias would derive uint64, so
        // declaring uint64 must be rejected.
        rt::scoped!(string, t = string::with_value(c"uint64".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_6 = test_scalar_class(t.p()));
        rt::temp!(t_5, string);
        to_string(t_5.p().raw(), SYSTEM_POINTER_SIZE);
        rt::object!(string, t_4 = add_str(c"{\"kind\": \"int\", \"width\": ".p(), t_5.live()));
        rt::object!(string, t_3 = add_string(t_4, c", \"signed\": false, \"pointer_width_alias\": \"uintptr_t\"}".p()));
        rt::object!(string, t_2 = test_scalar_json(t_3, SYSTEM_POINTER_SIZE as usize, Ptr::null()));
        rt::scoped!(string, t_7 = string::with_value(c"differs from C++ field".p(), rt::zeroed!(allocator<i8>)));
        expect_failing_layout_compilation(t_6, t_2, /* use_cpp_layouts= */ true, t_7.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_POINTER_SIZED_INT_IS_NOT_ITS_FIXED_WIDTH_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_pointer_sized_int_is_not_its_fixed_width_type_test_test_info() {
    *TORQUE_LAYOUT_LOADER_POINTER_SIZED_INT_IS_NOT_ITS_FIXED_WIDTH_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"PointerSizedIntIsNotItsFixedWidthType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1621)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1621), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1621), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest>(TestFactoryImpl::<TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest>::new_torque_layout_loader_pointer_sized_int_is_not_its_fixed_width_type_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_POINTER_SIZED_INT_IS_NOT_ITS_FIXED_WIDTH_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderPointerSizedIntIsNotItsFixedWidthTypeTestVtable {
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
pub struct TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest, base: Test);

impl TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest {
    pub unsafe fn test_body(&self) {
        // The zero-length-array padding idiom.
        rt::scoped!(string, t = string::with_value(c"void".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t.p()));
        rt::scoped!(
            string,
            t_4 = string::with_value(
                c"{\"kind\": \"int\", \"width\": 1, \"signed\": true}".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_2 = test_scalar_json(t_4.p(), 0, Ptr::null()));
        expect_successful_layout_compilation(t_3, t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_DERIVES_VOID_FOR_ZERO_SIZED_FIELD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_derives_void_for_zero_sized_field_test_test_info() {
    *TORQUE_LAYOUT_LOADER_DERIVES_VOID_FOR_ZERO_SIZED_FIELD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"DerivesVoidForZeroSizedField".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1633)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1633), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1633), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest>(TestFactoryImpl::<TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest>::new_torque_layout_loader_derives_void_for_zero_sized_field_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_DERIVES_VOID_FOR_ZERO_SIZED_FIELD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderDerivesVoidForZeroSizedFieldTestVtable {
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
pub struct TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest, base: Test);

impl TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"uint8".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t.p()));
        rt::scoped!(
            string,
            t_4 = string::with_value(
                c"{\"kind\": \"enum\", \"name\": \"uint8\", \"width\": 1, \"signed\": false}".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_2 = test_scalar_json(t_4.p(), 1, Ptr::null()));
        expect_successful_layout_compilation(t_3, t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_DERIVES_NAMED_TYPE_FOR_ENUM_STORAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_derives_named_type_for_enum_storage_test_test_info() {
    *TORQUE_LAYOUT_LOADER_DERIVES_NAMED_TYPE_FOR_ENUM_STORAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"DerivesNamedTypeForEnumStorage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1641)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1641), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1641), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest>(TestFactoryImpl::<TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest>::new_torque_layout_loader_derives_named_type_for_enum_storage_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_DERIVES_NAMED_TYPE_FOR_ENUM_STORAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderDerivesNamedTypeForEnumStorageTestVtable {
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

/// A .tq declaration matching test_bit_field_storage(), with a configurable
/// second field.
pub unsafe fn test_bit_field_struct(ret: Ptr<string>, bar: Ptr<string>) {
    rt::object!(string, t = add_str_copy(c"\n  @cppScope('TestScalar::Bits')\n  bitfield struct TestBitFields extends uint8 {\n    is_foo: bool: 1 bit;\n    ".p(), bar));
    add_string(ret, t, c"\n  }\n".p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest, base: Test);

impl TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"TestBitFields".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_4 = test_scalar_class(t.p()));
        rt::scoped!(string, t_5 = string::with_value(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_bit_field_storage(t_5.p()));
        rt::object!(string, t_2 = test_scalar_json(t_3, 1, Ptr::null()));
        expect_successful_layout_compilation(t_4, t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_BIT_FIELD_STRUCT_FROM_RECORD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_declares_bit_field_struct_from_record_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_BIT_FIELD_STRUCT_FROM_RECORD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterDeclaresBitFieldStructFromRecord".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1663)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1663), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1663), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest>::new_torque_layout_loader_importer_declares_bit_field_struct_from_record_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_BIT_FIELD_STRUCT_FROM_RECORD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterDeclaresBitFieldStructFromRecordTestVtable {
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
pub struct TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest, base: Test);

impl TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"bar: uint8: 3 bit;".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_bit_field_struct(t.p()));
        rt::scoped!(string, t_6 = string::with_value(c"TestBitFields".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t_6.p()));
        rt::object!(string, t_7 = add_string_string(t_2, t_3));
        rt::scoped!(string, t_8 = string::with_value(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_5 = test_bit_field_storage(t_8.p()));
        rt::object!(string, t_4 = test_scalar_json(t_5, 1, Ptr::null()));
        expect_successful_layout_compilation(t_7, t_4, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_BIT_FIELD_STRUCT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_replaces_matching_bit_field_struct_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_BIT_FIELD_STRUCT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterReplacesMatchingBitFieldStruct".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1669)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1669), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1669), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest>::new_torque_layout_loader_importer_replaces_matching_bit_field_struct_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_BIT_FIELD_STRUCT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterReplacesMatchingBitFieldStructTestVtable {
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
pub struct TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest, base: Test);

impl TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"bar: uint8: 2 bit;".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_bit_field_struct(t.p()));
        rt::scoped!(string, t_6 = string::with_value(c"TestBitFields".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t_6.p()));
        rt::object!(string, t_7 = add_string_string(t_2, t_3));
        rt::scoped!(string, t_8 = string::with_value(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_5 = test_bit_field_storage(t_8.p()));
        rt::object!(string, t_4 = test_scalar_json(t_5, 1, Ptr::null()));
        rt::scoped!(
            string,
            t_9 = string::with_value(
                c".tq field \"bar: uint8: 2 bit at 1\" differs from C++ field \"bar: uint8: 3 bit at 1\"".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        expect_failing_layout_compilation(t_7, t_4, /* use_cpp_layouts= */ true, t_9.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MISMATCHED_BIT_FIELD_STRUCT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_rejects_mismatched_bit_field_struct_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MISMATCHED_BIT_FIELD_STRUCT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterRejectsMismatchedBitFieldStruct".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1676)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1676), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1676), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest>::new_torque_layout_loader_importer_rejects_mismatched_bit_field_struct_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_MISMATCHED_BIT_FIELD_STRUCT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterRejectsMismatchedBitFieldStructTestVtable {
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
pub struct TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest, base: Test);

impl TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"bar: uint8: 3 bit;".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_bit_field_struct(t.p()));
        rt::scoped!(string, t_6 = string::with_value(c"TestBitFields".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t_6.p()));
        rt::object!(string, t_7 = add_string_string(t_2, t_3));
        rt::scoped!(string, t_8 = string::with_value(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_5 = test_bit_field_storage(t_8.p()));
        rt::object!(string, t_4 = test_scalar_json(t_5, 1, Ptr::null()));
        expect_successful_layout_compilation(t_7, t_4, /* use_cpp_layouts= */ false);
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_BIT_FIELD_STRUCT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_accepts_matching_bit_field_struct_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_BIT_FIELD_STRUCT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"VerifierAcceptsMatchingBitFieldStruct".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1686)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1686), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1686), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest>::new_torque_layout_loader_verifier_accepts_matching_bit_field_struct_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_BIT_FIELD_STRUCT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderVerifierAcceptsMatchingBitFieldStructTestVtable {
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
pub struct TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest, base: Test);

impl TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_bit_field_struct(t.p()));
        rt::scoped!(string, t_6 = string::with_value(c"TestBitFields".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t_6.p()));
        rt::object!(string, t_7 = add_string_string(t_2, t_3));
        rt::scoped!(string, t_8 = string::with_value(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_5 = test_bit_field_storage(t_8.p()));
        rt::object!(string, t_4 = test_scalar_json(t_5, 1, Ptr::null()));
        rt::scoped!(
            string,
            t_9 = string::with_value(c"C++ declares 2 bit field(s), Torque has 1".p(), rt::zeroed!(allocator<i8>))
        );
        expect_failing_layout_compilation(t_7, t_4, /* use_cpp_layouts= */ false, t_9.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_COUNT_MISMATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_bit_field_count_mismatch_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_COUNT_MISMATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"VerifierRejectsBitFieldCountMismatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1693)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1693), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1693), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest>::new_torque_layout_loader_verifier_rejects_bit_field_count_mismatch_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_COUNT_MISMATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsBitFieldCountMismatchTestVtable {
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
pub struct TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest, base: Test);

impl TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"baz: uint8: 3 bit;".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_bit_field_struct(t.p()));
        rt::scoped!(string, t_6 = string::with_value(c"TestBitFields".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t_6.p()));
        rt::object!(string, t_7 = add_string_string(t_2, t_3));
        rt::scoped!(string, t_8 = string::with_value(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_5 = test_bit_field_storage(t_8.p()));
        rt::object!(string, t_4 = test_scalar_json(t_5, 1, Ptr::null()));
        rt::scoped!(
            string,
            t_9 = string::with_value(c"C++ bit field 1 is bar, Torque declares baz".p(), rt::zeroed!(allocator<i8>))
        );
        expect_failing_layout_compilation(t_7, t_4, /* use_cpp_layouts= */ false, t_9.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_NAME_MISMATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_bit_field_name_mismatch_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_NAME_MISMATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"VerifierRejectsBitFieldNameMismatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1700)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1700), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1700), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest>::new_torque_layout_loader_verifier_rejects_bit_field_name_mismatch_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_NAME_MISMATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsBitFieldNameMismatchTestVtable {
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
pub struct TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest, base: Test);

impl TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"bar: uint8: 2 bit;".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_bit_field_struct(t.p()));
        rt::scoped!(string, t_6 = string::with_value(c"TestBitFields".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t_6.p()));
        rt::object!(string, t_7 = add_string_string(t_2, t_3));
        rt::scoped!(string, t_8 = string::with_value(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_5 = test_bit_field_storage(t_8.p()));
        rt::object!(string, t_4 = test_scalar_json(t_5, 1, Ptr::null()));
        rt::scoped!(
            string,
            t_9 = string::with_value(c"3 bit(s) at 1 in C++, 2 at 1 in Torque".p(), rt::zeroed!(allocator<i8>))
        );
        expect_failing_layout_compilation(t_7, t_4, /* use_cpp_layouts= */ false, t_9.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_WIDTH_MISMATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_bit_field_width_mismatch_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_WIDTH_MISMATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"VerifierRejectsBitFieldWidthMismatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1708)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1708), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1708), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest>::new_torque_layout_loader_verifier_rejects_bit_field_width_mismatch_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_WIDTH_MISMATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsBitFieldWidthMismatchTestVtable {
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
pub struct TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest, base: Test);

impl TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest {
    pub unsafe fn test_body(&self) {
        // Same size and category, but the Torque field is a plain integer.
        rt::scoped!(string, t = string::with_value(c"uint8".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_4 = test_scalar_class(t.p()));
        rt::scoped!(string, t_5 = string::with_value(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_bit_field_storage(t_5.p()));
        rt::object!(string, t_2 = test_scalar_json(t_3, 1, Ptr::null()));
        rt::scoped!(
            string,
            t_6 = string::with_value(c"a bit field group in C++, uint8 in Torque".p(), rt::zeroed!(allocator<i8>))
        );
        expect_failing_layout_compilation(t_4, t_2, /* use_cpp_layouts= */ false, t_6.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_NON_BIT_FIELD_TORQUE_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_non_bit_field_torque_type_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_NON_BIT_FIELD_TORQUE_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"VerifierRejectsNonBitFieldTorqueType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1716)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1716), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1716), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest>::new_torque_layout_loader_verifier_rejects_non_bit_field_torque_type_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_NON_BIT_FIELD_TORQUE_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsNonBitFieldTorqueTypeTestVtable {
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
pub struct TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest, base: Test);

impl TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest {
    pub unsafe fn test_body(&self) {
        // The Torque struct is not named after the C++ group (MapBits1 for
        // Map::Bits1).
        let mut source = rt::room!(string);
        {
            rt::scoped!(string, t = string::with_value(c"bar: uint8: 3 bit;".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_3 = test_bit_field_struct(t.p()));
            rt::scoped!(string, t_4 = string::with_value(c"TestBitFields".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = test_scalar_class(t_4.p()));
            add_string_string(source.p(), t_3, t_2);
        }
        let _source = rt::guard(source.p());
        let mut pos: usize = 0;
        while {
            pos = source.find_str(c"TestBitFields".p(), 0);
            pos
        } != usize::MAX
        {
            source.replace_value(
                pos,
                rt::scoped(string::with_value(c"TestBitFields".p(), rt::zeroed!(allocator<i8>))).0.size(),
                c"OtherBits".p(),
            );
        }
        rt::scoped!(string, t = string::with_value(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_bit_field_storage(t.p()));
        rt::object!(string, t_3 = test_scalar_json(t_2, 1, Ptr::null()));
        rt::scoped!(
            string,
            t_4 = string::with_value(
                c"the C++ bit field group is Test::BitFields, Torque uses OtherBits".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        expect_failing_layout_compilation(source.p(), t_3, /* use_cpp_layouts= */ false, t_4.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_STRUCT_NAME_MISMATCH_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_bit_field_struct_name_mismatch_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_STRUCT_NAME_MISMATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"VerifierRejectsBitFieldStructNameMismatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1723)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1723), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1723), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest>::new_torque_layout_loader_verifier_rejects_bit_field_struct_name_mismatch_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_BIT_FIELD_STRUCT_NAME_MISMATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsBitFieldStructNameMismatchTestVtable {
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

/// The class-scoped enum TestScalar::Mode, named in Torque by dropping the
/// "::".
pub unsafe fn test_mode_enum(ret: Ptr<string>, name: Ptr<string>) {
    rt::object!(string, t = add_str_copy(c"extern enum ".p(), name));
    add_string(ret, t, c" extends uint8 constexpr 'TestScalar::Mode' { kA, kB }\n".p());
}

/// test_bit_field_storage() with a bit of type TestScalar::Mode in place of bar.
pub unsafe fn test_mode_bit_field_storage(ret: Ptr<string>) {
    test_bit_field_storage(ret, Ptr::to(&mut rt::scoped(string::with_value(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"ModeBit\", \"type\": \"TestScalar::Mode\", \"offset\": 1, \"num_bits\": 1}".p(), rt::zeroed!(allocator<i8>))).0));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest, base: Test);

impl TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"TestScalarMode".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_mode_enum(t.p()));
        rt::scoped!(string, t_6 = string::with_value(c"TestBitFields".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t_6.p()));
        rt::object!(string, t_7 = add_string_string(t_2, t_3));
        rt::object!(string, t_5 = test_mode_bit_field_storage());
        rt::object!(string, t_4 = test_scalar_json(t_5, 1, Ptr::null()));
        expect_successful_layout_compilation(t_7, t_4, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_DERIVES_CLASS_SCOPED_ENUM_BIT_FIELD_TYPE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_derives_class_scoped_enum_bit_field_type_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_DERIVES_CLASS_SCOPED_ENUM_BIT_FIELD_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterDerivesClassScopedEnumBitFieldType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1753)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1753), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1753), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest>::new_torque_layout_loader_importer_derives_class_scoped_enum_bit_field_type_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_DERIVES_CLASS_SCOPED_ENUM_BIT_FIELD_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterDerivesClassScopedEnumBitFieldTypeTestVtable {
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
pub struct TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest, base: Test);

impl TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"TestScalarMode".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_mode_enum(t.p()));
        rt::scoped!(string, t_8 = string::with_value(c"mode: TestScalarMode: 1 bit;".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_4 = test_bit_field_struct(t_8.p()));
        rt::object!(string, t_2 = add_string_string(t_3, t_4));
        rt::scoped!(string, t_9 = string::with_value(c"TestBitFields".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_5 = test_scalar_class(t_9.p()));
        rt::object!(string, t_10 = add_string_string(t_2, t_5));
        rt::object!(string, t_7 = test_mode_bit_field_storage());
        rt::object!(string, t_6 = test_scalar_json(t_7, 1, Ptr::null()));
        expect_successful_layout_compilation(t_10, t_6, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_BIT_FIELD_STRUCT_WITH_CLASS_SCOPED_ENUM_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_replaces_bit_field_struct_with_class_scoped_enum_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_BIT_FIELD_STRUCT_WITH_CLASS_SCOPED_ENUM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterReplacesBitFieldStructWithClassScopedEnum".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1760)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1760), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1760), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest>::new_torque_layout_loader_importer_replaces_bit_field_struct_with_class_scoped_enum_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_BIT_FIELD_STRUCT_WITH_CLASS_SCOPED_ENUM_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterReplacesBitFieldStructWithClassScopedEnumTestVtable {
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
pub struct TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest, base: Test);

impl TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"TestMode".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_mode_enum(t.p()));
        rt::scoped!(string, t_6 = string::with_value(c"TestBitFields".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t_6.p()));
        rt::object!(string, t_7 = add_string_string(t_2, t_3));
        rt::object!(string, t_5 = test_mode_bit_field_storage());
        rt::object!(string, t_4 = test_scalar_json(t_5, 1, Ptr::null()));
        rt::scoped!(
            string,
            t_8 = string::with_value(c"cannot find \"TestScalarMode\"".p(), rt::zeroed!(allocator<i8>))
        );
        expect_failing_layout_compilation(t_7, t_4, /* use_cpp_layouts= */ true, t_8.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_ENUM_NOT_NAMED_AFTER_CPP_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_rejects_enum_not_named_after_cpp_type_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_ENUM_NOT_NAMED_AFTER_CPP_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterRejectsEnumNotNamedAfterCppType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1768)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1768), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1768), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest>::new_torque_layout_loader_importer_rejects_enum_not_named_after_cpp_type_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_ENUM_NOT_NAMED_AFTER_CPP_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterRejectsEnumNotNamedAfterCppTypeTestVtable {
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
pub struct TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest, base: Test);

impl TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest {
    pub unsafe fn test_body(&self) {
        let mut t = rt::room!([bool; 2]);
        *t.p().cast::<bool>().m() = true;
        *t.p().cast::<bool>().add(1).m() = false;
        let range = initializer_list::<bool>::of(t.p().raw());
        for use_cpp_layouts in rt::values(range.begin(), range.end()) {
            rt::scoped!(string, t_7 = string::with_value(c"type: uint8: 3 bit;".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_3 = test_bit_field_struct(t_7.p()));
            rt::scoped!(string, t_8 = string::with_value(c"TestBitFields".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_4 = test_scalar_class(t_8.p()));
            rt::object!(string, t_2 = add_string_string(t_3, t_4));
            rt::scoped!(string, t_9 = string::with_value(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"TypeBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_6 = test_bit_field_storage(t_9.p()));
            rt::object!(string, t_5 = test_scalar_json(t_6, 1, Ptr::null()));
            expect_successful_layout_compilation(t_2, t_5, use_cpp_layouts);
        }
    }
}

pub static TORQUE_LAYOUT_LOADER_ACCEPTS_BIT_FIELD_NAMED_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_accepts_bit_field_named_type_test_test_info() {
    *TORQUE_LAYOUT_LOADER_ACCEPTS_BIT_FIELD_NAMED_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"AcceptsBitFieldNamedType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1775)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1775), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1775), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderAcceptsBitFieldNamedTypeTest>(TestFactoryImpl::<TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest>::new_torque_layout_loader_accepts_bit_field_named_type_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderAcceptsBitFieldNamedTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_ACCEPTS_BIT_FIELD_NAMED_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderAcceptsBitFieldNamedTypeTestVtable {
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
pub struct TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest, base: Test);

impl TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest {
    pub unsafe fn test_body(&self) {
        // TestBase has no Torque declaration. Import its fields into TestScalar,
        // including the bitfield struct used by value.
        let t = TAGGED_SIZE as usize;
        rt::object!(json = stringstream::construct());
        {
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_string(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_string(print_str(json.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"{\"schema_version\": 1, ".p()), {
                test_config(t_4.p());
                t_4.live()
            }), c"\"classes\": [".p()), c"{\"cpp_name\": \"v8::internal::TestBase\", ".p()), c"\"base\": \"v8::internal::HeapObject\", \"base_size\": ".p()).shl_usize(t), c", \"size\": ".p()).shl_usize(t + 1), c", \"alignment\": ".p()).shl_usize(t), c", \"fields\": [{\"cpp_name\": \"value_\", \"offset\": ".p()).shl_usize(t), c", \"size\": 1, \"storage\": ".p()), {
                *t_3.p().m() = string::with_value(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".p(), rt::zeroed!(allocator<i8>));
                test_bit_field_storage(t_2.p(), t_3.live());
                t_2.live()
            }), c"}]}, ".p()), c"{\"cpp_name\": \"v8::internal::TestScalar\", ".p()), c"\"base\": \"v8::internal::TestBase\", \"base_size\": ".p()).shl_usize(t + 1), c", \"size\": ".p()).shl_usize(t + 2), c", \"alignment\": ".p()).shl_usize(t), c", \"fields\": [{\"cpp_name\": \"other_\", \"offset\": ".p()).shl_usize(t + 1), c", \"size\": 1, \"storage\": {\"kind\": \"int\", \"width\": 1, ".p()), c"\"signed\": false}}]}]}".p());
        }
        rt::scoped!(string, t_2 = string::with_value(c"\n  @cppObjectLayoutDefinition\n  extern class TestScalar extends HeapObject {\n    value: TestBitFields;\n    other: uint8;\n  }\n".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_4 = json.str());
        expect_successful_layout_compilation(t_2.p(), t_4, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_BIT_FIELD_STRUCT_FROM_CPP_ONLY_BASE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_declares_bit_field_struct_from_cpp_only_base_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_BIT_FIELD_STRUCT_FROM_CPP_ONLY_BASE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterDeclaresBitFieldStructFromCppOnlyBase".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1791)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1791), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1791), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest>::new_torque_layout_loader_importer_declares_bit_field_struct_from_cpp_only_base_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_BIT_FIELD_STRUCT_FROM_CPP_ONLY_BASE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterDeclaresBitFieldStructFromCppOnlyBaseTestVtable {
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

pub unsafe fn test_smi_bit_field_storage(ret: Ptr<string>) {
    *ret.m() = string::with_value(c"{\"kind\": \"smi_bitfield\", \"name\": \"TestFlags\", \"bits\": [{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"CountBits\", \"type\": \"uint32_t\", \"offset\": 1, \"num_bits\": 30}]}".p(), rt::zeroed!(allocator<i8>));
}

pub unsafe fn test_smi_bit_field_struct(ret: Ptr<string>, count: Ptr<string>) {
    rt::object!(string, t = add_str_copy(c"\n  @cppScope('TestScalar::Flags')\n  bitfield struct TestFlags extends uint31 {\n    is_foo: bool: 1 bit;\n    ".p(), count));
    add_string(ret, t, c"\n  }\n".p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest, base: Test);

impl TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"SmiTagged<TestFlags>".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_4 = test_scalar_class(t.p()));
        rt::object!(string, t_3 = test_smi_bit_field_storage());
        rt::object!(string, t_2 = test_scalar_json(t_3, TAGGED_SIZE as usize, Ptr::null()));
        expect_successful_layout_compilation(t_4, t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_SMI_BIT_FIELD_STRUCT_FROM_RECORD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_declares_smi_bit_field_struct_from_record_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_SMI_BIT_FIELD_STRUCT_FROM_RECORD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterDeclaresSmiBitFieldStructFromRecord".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1839)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1839), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1839), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest>::new_torque_layout_loader_importer_declares_smi_bit_field_struct_from_record_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_DECLARES_SMI_BIT_FIELD_STRUCT_FROM_RECORD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterDeclaresSmiBitFieldStructFromRecordTestVtable {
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
pub struct TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest, base: Test);

impl TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"count: uint32: 30 bit;".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_smi_bit_field_struct(t.p()));
        rt::scoped!(string, t_6 = string::with_value(c"SmiTagged<TestFlags>".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t_6.p()));
        rt::object!(string, t_7 = add_string_string(t_2, t_3));
        rt::object!(string, t_5 = test_smi_bit_field_storage());
        rt::object!(string, t_4 = test_scalar_json(t_5, TAGGED_SIZE as usize, Ptr::null()));
        expect_successful_layout_compilation(t_7, t_4, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_SMI_BIT_FIELD_STRUCT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_replaces_matching_smi_bit_field_struct_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_SMI_BIT_FIELD_STRUCT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterReplacesMatchingSmiBitFieldStruct".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1846)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1846), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1846), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest>::new_torque_layout_loader_importer_replaces_matching_smi_bit_field_struct_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_REPLACES_MATCHING_SMI_BIT_FIELD_STRUCT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterReplacesMatchingSmiBitFieldStructTestVtable {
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
pub struct TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest, base: Test);

impl TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            string,
            source = test_smi_bit_field_struct(Ptr::to(
                &mut rt::scoped(string::with_value(c"count: uint32: 30 bit;".p(), rt::zeroed!(allocator<i8>))).0
            ))
        );
        let pos = source.find_str(c"uint31".p(), 0);
        check_ne!(pos, c"pos != std::string::npos");
        source.replace_value(pos, 6, c"uint32".p());
        rt::scoped!(string, t = string::with_value(c"SmiTagged<TestFlags>".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_scalar_class(t.p()));
        rt::object!(string, t_5 = add_copy_string(source, t_2));
        rt::object!(string, t_4 = test_smi_bit_field_storage());
        rt::object!(string, t_3 = test_scalar_json(t_4, TAGGED_SIZE as usize, Ptr::null()));
        rt::scoped!(
            string,
            t_6 = string::with_value(c".tq extends uint32, C++ uint31".p(), rt::zeroed!(allocator<i8>))
        );
        expect_failing_layout_compilation(t_5, t_3, /* use_cpp_layouts= */ true, t_6.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_SMI_BIT_FIELD_STRUCT_WITH_WRONG_PARENT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_rejects_smi_bit_field_struct_with_wrong_parent_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_SMI_BIT_FIELD_STRUCT_WITH_WRONG_PARENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterRejectsSmiBitFieldStructWithWrongParent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1853)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1853), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1853), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest>::new_torque_layout_loader_importer_rejects_smi_bit_field_struct_with_wrong_parent_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            TORQUE_LAYOUT_LOADER_IMPORTER_REJECTS_SMI_BIT_FIELD_STRUCT_WITH_WRONG_PARENT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterRejectsSmiBitFieldStructWithWrongParentTestVtable {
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
pub struct TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest, base: Test);

impl TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"count: uint32: 30 bit;".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_smi_bit_field_struct(t.p()));
        rt::scoped!(string, t_6 = string::with_value(c"SmiTagged<TestFlags>".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t_6.p()));
        rt::object!(string, t_7 = add_string_string(t_2, t_3));
        rt::object!(string, t_5 = test_smi_bit_field_storage());
        rt::object!(string, t_4 = test_scalar_json(t_5, TAGGED_SIZE as usize, Ptr::null()));
        expect_successful_layout_compilation(t_7, t_4, /* use_cpp_layouts= */ false);
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_SMI_BIT_FIELD_STRUCT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_accepts_matching_smi_bit_field_struct_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_SMI_BIT_FIELD_STRUCT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"VerifierAcceptsMatchingSmiBitFieldStruct".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1864)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1864), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1864), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest>::new_torque_layout_loader_verifier_accepts_matching_smi_bit_field_struct_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_ACCEPTS_MATCHING_SMI_BIT_FIELD_STRUCT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderVerifierAcceptsMatchingSmiBitFieldStructTestVtable {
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
pub struct TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest, base: Test);

impl TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"count: uint32: 29 bit;".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_smi_bit_field_struct(t.p()));
        rt::scoped!(string, t_6 = string::with_value(c"SmiTagged<TestFlags>".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t_6.p()));
        rt::object!(string, t_7 = add_string_string(t_2, t_3));
        rt::object!(string, t_5 = test_smi_bit_field_storage());
        rt::object!(string, t_4 = test_scalar_json(t_5, TAGGED_SIZE as usize, Ptr::null()));
        rt::scoped!(
            string,
            t_8 = string::with_value(c"30 bit(s) at 1 in C++, 29 at 1 in Torque".p(), rt::zeroed!(allocator<i8>))
        );
        expect_failing_layout_compilation(t_7, t_4, /* use_cpp_layouts= */ false, t_8.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_SMI_BIT_FIELD_WIDTH_MISMATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_smi_bit_field_width_mismatch_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_SMI_BIT_FIELD_WIDTH_MISMATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"VerifierRejectsSmiBitFieldWidthMismatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1871)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1871), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1871), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest>::new_torque_layout_loader_verifier_rejects_smi_bit_field_width_mismatch_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_SMI_BIT_FIELD_WIDTH_MISMATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsSmiBitFieldWidthMismatchTestVtable {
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
pub struct TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest, base: Test);

impl TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"count: uint32: 30 bit;".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_smi_bit_field_struct(t.p()));
        rt::scoped!(string, t_6 = string::with_value(c"Smi".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t_6.p()));
        rt::object!(string, t_7 = add_string_string(t_2, t_3));
        rt::object!(string, t_5 = test_smi_bit_field_storage());
        rt::object!(string, t_4 = test_scalar_json(t_5, TAGGED_SIZE as usize, Ptr::null()));
        rt::scoped!(
            string,
            t_8 =
                string::with_value(c"a bit field group in a Smi in C++, Smi in Torque".p(), rt::zeroed!(allocator<i8>))
        );
        expect_failing_layout_compilation(t_7, t_4, /* use_cpp_layouts= */ false, t_8.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_SMI_BIT_FIELD_WITHOUT_SMI_TAGGED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_verifier_rejects_smi_bit_field_without_smi_tagged_test_test_info() {
    *TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_SMI_BIT_FIELD_WITHOUT_SMI_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"VerifierRejectsSmiBitFieldWithoutSmiTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1879)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1879), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1879), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest>(TestFactoryImpl::<TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest>::new_torque_layout_loader_verifier_rejects_smi_bit_field_without_smi_tagged_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_VERIFIER_REJECTS_SMI_BIT_FIELD_WITHOUT_SMI_TAGGED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderVerifierRejectsSmiBitFieldWithoutSmiTaggedTestVtable {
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
pub struct TorqueLayoutLoaderAcceptsBitFieldGapTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderAcceptsBitFieldGapTest, base: Test);

impl TorqueLayoutLoaderAcceptsBitFieldGapTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"TestBitFields".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_4 = test_scalar_class(t.p()));
        rt::scoped!(string, t_5 = string::with_value(c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 2, \"num_bits\": 3}".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_bit_field_storage(t_5.p()));
        rt::object!(string, t_2 = test_scalar_json(t_3, 1, Ptr::null()));
        expect_successful_layout_compilation(t_4, t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_ACCEPTS_BIT_FIELD_GAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_accepts_bit_field_gap_test_test_info() {
    *TORQUE_LAYOUT_LOADER_ACCEPTS_BIT_FIELD_GAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"AcceptsBitFieldGap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1887)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1887), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1887), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderAcceptsBitFieldGapTest>(TestFactoryImpl::<TorqueLayoutLoaderAcceptsBitFieldGapTest>::new_torque_layout_loader_accepts_bit_field_gap_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderAcceptsBitFieldGapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_ACCEPTS_BIT_FIELD_GAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderAcceptsBitFieldGapTestVtable {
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
pub struct TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest, base: Test);

impl TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest {
    pub unsafe fn test_body(&self) {
        // The C++ alias name must be one Torque's naming rule can produce.
        rt::scoped!(string, t = string::with_value(c"TestBitFields".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_4 = test_scalar_class(t.p()));
        rt::scoped!(
            string,
            t_5 = string::with_value(
                c"{\"cpp_name\": \"isFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_3 = test_bit_field_storage(t_5.p()));
        rt::object!(string, t_2 = test_scalar_json(t_3, 1, Ptr::null()));
        rt::scoped!(
            string,
            t_6 = string::with_value(c"cannot be derived from a Torque field name".p(), rt::zeroed!(allocator<i8>))
        );
        expect_failing_layout_compilation(t_4, t_2, /* use_cpp_layouts= */ true, t_6.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_BIT_FIELD_NAME_THAT_DOES_NOT_ROUND_TRIP_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_bit_field_name_that_does_not_round_trip_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_BIT_FIELD_NAME_THAT_DOES_NOT_ROUND_TRIP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"RejectsBitFieldNameThatDoesNotRoundTrip".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1899)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1899), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1899), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest>::new_torque_layout_loader_rejects_bit_field_name_that_does_not_round_trip_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_BIT_FIELD_NAME_THAT_DOES_NOT_ROUND_TRIP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderRejectsBitFieldNameThatDoesNotRoundTripTestVtable {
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
pub struct TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest, base: Test);

impl TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest {
    pub unsafe fn test_body(&self) {
        // "Bits" suffix on a single bit.
        rt::scoped!(string, t = string::with_value(c"TestBitFields".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_4 = test_scalar_class(t.p()));
        rt::scoped!(
            string,
            t_5 = string::with_value(
                c"{\"cpp_name\": \"IsFooBits\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_3 = test_bit_field_storage(t_5.p()));
        rt::object!(string, t_2 = test_scalar_json(t_3, 1, Ptr::null()));
        rt::scoped!(string, t_6 = string::with_value(c"does not end in \"Bit\"".p(), rt::zeroed!(allocator<i8>)));
        expect_failing_layout_compilation(t_4, t_2, /* use_cpp_layouts= */ true, t_6.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_BIT_FIELD_NAME_WITHOUT_THE_EXPECTED_SUFFIX_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_bit_field_name_without_the_expected_suffix_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_BIT_FIELD_NAME_WITHOUT_THE_EXPECTED_SUFFIX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"RejectsBitFieldNameWithoutTheExpectedSuffix".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1910)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1910), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1910), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest>::new_torque_layout_loader_rejects_bit_field_name_without_the_expected_suffix_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_BIT_FIELD_NAME_WITHOUT_THE_EXPECTED_SUFFIX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderRejectsBitFieldNameWithoutTheExpectedSuffixTestVtable {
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
pub struct TorqueLayoutLoaderDerivesWrappedPointerTypesTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderDerivesWrappedPointerTypesTest, base: Test);

impl TorqueLayoutLoaderDerivesWrappedPointerTypesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"ExternalPointer".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t.p()));
        rt::scoped!(
            string,
            t_4 = string::with_value(
                c"{\"kind\": \"external_pointer\", \"tag\": \"kTestTag\"}".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_2 = test_scalar_json(t_4.p(), EXTERNAL_POINTER_SLOT_SIZE as usize, Ptr::null()));
        expect_successful_layout_compilation(t_3, t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_DERIVES_WRAPPED_POINTER_TYPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_derives_wrapped_pointer_types_test_test_info() {
    *TORQUE_LAYOUT_LOADER_DERIVES_WRAPPED_POINTER_TYPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"DerivesWrappedPointerTypes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1921)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1921), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1921), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderDerivesWrappedPointerTypesTest>(TestFactoryImpl::<TorqueLayoutLoaderDerivesWrappedPointerTypesTest>::new_torque_layout_loader_derives_wrapped_pointer_types_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderDerivesWrappedPointerTypesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_DERIVES_WRAPPED_POINTER_TYPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderDerivesWrappedPointerTypesTestVtable {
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
pub struct TorqueLayoutLoaderRejectsUnknownStorageKindTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderRejectsUnknownStorageKindTest, base: Test);

impl TorqueLayoutLoaderRejectsUnknownStorageKindTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"uint32".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t.p()));
        rt::scoped!(string, t_4 = string::with_value(c"{\"kind\": \"quantum\"}".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_scalar_json(t_4.p(), 4, Ptr::null()));
        rt::scoped!(string, t_5 = string::with_value(c"unknown storage kind".p(), rt::zeroed!(allocator<i8>)));
        expect_failing_layout_compilation(t_3, t_2, /* use_cpp_layouts= */ true, t_5.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_UNKNOWN_STORAGE_KIND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_unknown_storage_kind_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_UNKNOWN_STORAGE_KIND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"RejectsUnknownStorageKind".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1929)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1929), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1929), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderRejectsUnknownStorageKindTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsUnknownStorageKindTest>::new_torque_layout_loader_rejects_unknown_storage_kind_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderRejectsUnknownStorageKindTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_UNKNOWN_STORAGE_KIND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderRejectsUnknownStorageKindTestVtable {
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
pub struct TorqueLayoutLoaderRejectsUnknownAnnotationTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderRejectsUnknownAnnotationTest, base: Test);

impl TorqueLayoutLoaderRejectsUnknownAnnotationTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"uint32".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t.p()));
        rt::scoped!(
            string,
            t_4 = string::with_value(
                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_2 = test_scalar_json(t_4.p(), 4, c"[{\"name\": \"V8_TQ_BOGUS\"}]".p()));
        rt::scoped!(
            string,
            t_5 = string::with_value(c"unknown annotation V8_TQ_BOGUS".p(), rt::zeroed!(allocator<i8>))
        );
        expect_failing_layout_compilation(t_3, t_2, /* use_cpp_layouts= */ true, t_5.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_UNKNOWN_ANNOTATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_unknown_annotation_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_UNKNOWN_ANNOTATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"RejectsUnknownAnnotation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1935)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1935), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1935), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderRejectsUnknownAnnotationTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsUnknownAnnotationTest>::new_torque_layout_loader_rejects_unknown_annotation_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderRejectsUnknownAnnotationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_UNKNOWN_ANNOTATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderRejectsUnknownAnnotationTestVtable {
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
pub struct TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest, base: Test);

impl TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest {
    pub unsafe fn test_body(&self) {
        {
            rt::scoped!(string, t = string::with_value(c"uint32".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_3 = test_scalar_class(t.p()));
            rt::scoped!(
                string,
                t_4 = string::with_value(
                    c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".p(),
                    rt::zeroed!(allocator<i8>)
                )
            );
            rt::object!(
                string,
                t_2 = test_scalar_json(t_4.p(), 4, c"[{\"name\": \"V8_TQ_CONST\", \"arg\": \"x\"}]".p())
            );
            rt::scoped!(
                string,
                t_5 = string::with_value(c"V8_TQ_CONST takes no argument".p(), rt::zeroed!(allocator<i8>))
            );
            expect_failing_layout_compilation(t_3, t_2, /* use_cpp_layouts= */ true, t_5.p());
        }
        rt::scoped!(string, t = string::with_value(c"uint32".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_scalar_class(t.p()));
        rt::scoped!(
            string,
            t_3 = string::with_value(
                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_4 = test_scalar_json(t_3.p(), 4, c"[{\"name\": \"V8_TQ_NAME\"}]".p()));
        rt::scoped!(string, t_5 = string::with_value(c"V8_TQ_NAME needs an argument".p(), rt::zeroed!(allocator<i8>)));
        expect_failing_layout_compilation(t_2, t_4, /* use_cpp_layouts= */ true, t_5.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_ANNOTATION_WITH_WRONG_ARITY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_annotation_with_wrong_arity_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_ANNOTATION_WITH_WRONG_ARITY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"RejectsAnnotationWithWrongArity".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1943)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1943), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1943), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderRejectsAnnotationWithWrongArityTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest>::new_torque_layout_loader_rejects_annotation_with_wrong_arity_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderRejectsAnnotationWithWrongArityTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_ANNOTATION_WITH_WRONG_ARITY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderRejectsAnnotationWithWrongArityTestVtable {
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
pub struct TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest, base: Test);

impl TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest {
    pub unsafe fn test_body(&self) {
        // Tail length annotations belong on the class, not on a field.
        rt::scoped!(string, t = string::with_value(c"uint32".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t.p()));
        rt::scoped!(
            string,
            t_4 = string::with_value(
                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(
            string,
            t_2 = test_scalar_json(t_4.p(), 4, c"[{\"name\": \"V8_TQ_TAIL_LENGTH\", \"arg\": \"length\"}]".p())
        );
        rt::scoped!(
            string,
            t_5 = string::with_value(c"V8_TQ_TAIL_LENGTH is not allowed here".p(), rt::zeroed!(allocator<i8>))
        );
        expect_failing_layout_compilation(t_3, t_2, /* use_cpp_layouts= */ true, t_5.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_ANNOTATION_ON_THE_WRONG_DECLARATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_annotation_on_the_wrong_declaration_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_ANNOTATION_ON_THE_WRONG_DECLARATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"RejectsAnnotationOnTheWrongDeclaration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1956)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1956), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1956), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest>::new_torque_layout_loader_rejects_annotation_on_the_wrong_declaration_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_ANNOTATION_ON_THE_WRONG_DECLARATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderRejectsAnnotationOnTheWrongDeclarationTestVtable {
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
pub struct TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest, base: Test);

impl TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"uint32".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t.p()));
        rt::scoped!(
            string,
            t_4 = string::with_value(
                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(
            string,
            t_2 = test_scalar_json(t_4.p(), 4, c"[{\"name\": \"V8_TQ_RELAXED\"}, {\"name\": \"V8_TQ_ACQ_REL\"}]".p())
        );
        rt::scoped!(string, t_5 = string::with_value(c"on the same member".p(), rt::zeroed!(allocator<i8>)));
        expect_failing_layout_compilation(t_3, t_2, /* use_cpp_layouts= */ true, t_5.p());
    }
}

pub static TORQUE_LAYOUT_LOADER_REJECTS_CONFLICTING_SYNCHRONIZATION_ANNOTATIONS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_rejects_conflicting_synchronization_annotations_test_test_info() {
    *TORQUE_LAYOUT_LOADER_REJECTS_CONFLICTING_SYNCHRONIZATION_ANNOTATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"RejectsConflictingSynchronizationAnnotations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1965)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1965), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1965), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest>(TestFactoryImpl::<TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest>::new_torque_layout_loader_rejects_conflicting_synchronization_annotations_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_REJECTS_CONFLICTING_SYNCHRONIZATION_ANNOTATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderRejectsConflictingSynchronizationAnnotationsTestVtable {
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
pub struct TorqueLayoutLoaderAppliesFieldNameAnnotationTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderAppliesFieldNameAnnotationTest, base: Test);

impl TorqueLayoutLoaderAppliesFieldNameAnnotationTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, t = string::with_value(c"renamed: uint32".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = test_scalar_class(t.p()));
        rt::scoped!(
            string,
            t_4 = string::with_value(
                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(
            string,
            t_2 = test_scalar_json(t_4.p(), 4, c"[{\"name\": \"V8_TQ_NAME\", \"arg\": \"renamed\"}]".p())
        );
        expect_successful_layout_compilation(t_3, t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_APPLIES_FIELD_NAME_ANNOTATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_applies_field_name_annotation_test_test_info() {
    *TORQUE_LAYOUT_LOADER_APPLIES_FIELD_NAME_ANNOTATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"AppliesFieldNameAnnotation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1974)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1974), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1974), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderAppliesFieldNameAnnotationTest>(TestFactoryImpl::<TorqueLayoutLoaderAppliesFieldNameAnnotationTest>::new_torque_layout_loader_applies_field_name_annotation_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderAppliesFieldNameAnnotationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_APPLIES_FIELD_NAME_ANNOTATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderAppliesFieldNameAnnotationTestVtable {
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
pub struct TorqueLayoutLoaderImporterAppliesNamedExtentTest {
    pub base: Test,
}

rt::derives!(TorqueLayoutLoaderImporterAppliesNamedExtentTest, base: Test);

impl TorqueLayoutLoaderImporterAppliesNamedExtentTest {
    pub unsafe fn test_body(&self) {
        // The extent expression comes from V8_TQ_EXTENT_NAME through the
        // expression parser; the class size stays dynamic in Torque, so the
        // verifier checks that the array spans from the header to sizeof.
        rt::scoped!(string, t = string::with_value(*TEST_LAYOUT_NAMED_EXTENT_CLASS.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = test_named_extent_json());
        expect_successful_layout_compilation(t.p(), t_2, /* use_cpp_layouts= */ true);
    }
}

pub static TORQUE_LAYOUT_LOADER_IMPORTER_APPLIES_NAMED_EXTENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_torque_layout_loader_importer_applies_named_extent_test_test_info() {
    *TORQUE_LAYOUT_LOADER_IMPORTER_APPLIES_NAMED_EXTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueLayoutLoader".p(), rt::zeroed!(allocator<i8>))).0), c"ImporterAppliesNamedExtent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1982)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1982), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-unittest.cc".p(), 1982), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueLayoutLoaderImporterAppliesNamedExtentTest>(TestFactoryImpl::<TorqueLayoutLoaderImporterAppliesNamedExtentTest>::new_torque_layout_loader_importer_applies_named_extent_test())).0).release().cast())
    };
}

impl TorqueLayoutLoaderImporterAppliesNamedExtentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_LAYOUT_LOADER_IMPORTER_APPLIES_NAMED_EXTENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueLayoutLoaderImporterAppliesNamedExtentTestVtable {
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
