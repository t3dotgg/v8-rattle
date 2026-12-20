// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/torque-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1006_51006, __Cr_unique_ptr_1a82_01a82, __Cr_unique_ptr_1e64_d1e64, __Cr_unique_ptr_2e0e_72e0e,
    __Cr_unique_ptr_5572_25572, __Cr_unique_ptr_5e30_75e30, __Cr_unique_ptr_728c_f728c, __Cr_unique_ptr_83ff_b83ff,
    __Cr_unique_ptr_8429_c8429, __Cr_unique_ptr_8736_78736, __Cr_unique_ptr_8c8c_f8c8c, __Cr_unique_ptr_8dd9_b8dd9,
    __Cr_unique_ptr_9b6b_c9b6b, __Cr_unique_ptr_a29e_ea29e, __Cr_unique_ptr_a539_4a539, __Cr_unique_ptr_b225_1b225,
    __Cr_unique_ptr_dc0a_3dc0a, __Cr_unique_ptr_ea6d_2ea6d, __Cr_unique_ptr_f12f_8f12f, __Cr_unique_ptr_fc9e_5fc9e,
    __Cr_unique_ptr_fe84_5fe84, make_unique_T_712, unique_ptr_015b, unique_ptr_0306, unique_ptr_0532, unique_ptr_080a,
    unique_ptr_1c33, unique_ptr_2622, unique_ptr_2cd6, unique_ptr_3343, unique_ptr_33c0, unique_ptr_33c2,
    unique_ptr_33e6, unique_ptr_35f9, unique_ptr_3a35, unique_ptr_3a4d, unique_ptr_3b91, unique_ptr_3ec0,
    unique_ptr_496f, unique_ptr_5bb3, unique_ptr_5e79, unique_ptr_6487, unique_ptr_671d, unique_ptr_67d6,
    unique_ptr_6974, unique_ptr_6cbb, unique_ptr_6e66, unique_ptr_704b, unique_ptr_73dc, unique_ptr_76f0,
    unique_ptr_7a0a, unique_ptr_7afc, unique_ptr_7b42, unique_ptr_83fb, unique_ptr_8515, unique_ptr_872d,
    unique_ptr_89a5, unique_ptr_8be2, unique_ptr_8eea, unique_ptr_92da, unique_ptr_9571, unique_ptr_9579,
    unique_ptr_98fa, unique_ptr_a174, unique_ptr_a2da, unique_ptr_a521, unique_ptr_ad0d, unique_ptr_b4e9,
    unique_ptr_b8d1, unique_ptr_badf, unique_ptr_bd7f, unique_ptr_bdcd, unique_ptr_bed0, unique_ptr_c060,
    unique_ptr_c56a, unique_ptr_c666, unique_ptr_c872, unique_ptr_ccc7, unique_ptr_cf3d, unique_ptr_d4a6,
    unique_ptr_d786, unique_ptr_d99c, unique_ptr_dde7, unique_ptr_de7f, unique_ptr_e120, unique_ptr_e2cd,
    unique_ptr_e800, unique_ptr_e9fd, unique_ptr_ec38, unique_ptr_efeb, unique_ptr_f03c, unique_ptr_f19b,
    unique_ptr_f1ec, unique_ptr_f21c, unique_ptr_f3e2, unique_ptr_f484, unique_ptr_f5e1, unique_ptr_f876,
    unique_ptr_fc54,
};
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_SourceFileMap_0,
    __optional_storage_base_SourcePosition,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair_3bd7;
use crate::lib::__vector::vector::{vector_542c, vector_TorqueMessage, vector_string};
use crate::lib::fstream::ofstream;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::ios_base;
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::lib::string_view::basic_string_view;
use crate::src::base::contextual::ContextualVariable_Scope;
use crate::src::base::logging::{CmpNEImpl_usize_usize, V8_Fatal};
use crate::src::common::globals::{
    kCppHeapPointerSlotSize, kExternalPointerSlotSize, kSystemPointerSize, kTaggedSize, kTrustedPointerSize,
};
use crate::src::copies::lib::string::op_add_i8_char_traits_i8_allocator_i8_string_ref;
use crate::src::torque::source_positions::{LineAndColumn, SourceFileMap, SourcePosition};
use crate::src::torque::torque_compiler::{CompileTorque, TorqueCompilerOptions, TorqueCompilerResult};
use crate::src::torque::utils::{BottomOffset, Stack, StackRange, TorqueMessage};
use crate::test_::unittests::copies::lib::__algorithm::count::count___wrap_iter_i8_ptr_i8;
use crate::test_::unittests::copies::lib::string::string_npos_;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    EndsWithMatcher_string, HasSubstrMatcher_string, HasSubstr_string, MakePredicateFormatterFromMatcher_2cd2,
    MakePredicateFormatterFromMatcher_6e65,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_usize_usize, CmpHelperLT_usize_usize,
    internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    EndsWith, HasSubstr, PredicateFormatterFromMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp, UnitTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo, TempDir,
};
use crate::third_party::libc__::src::src::string::to_string_i32;
use rt::offset_of;

/// This is a simplified version of the basic Torque type definitions.
/// Some class types are replaced by abstact types to keep it self-contained and
/// small.
pub static kTestTorquePrelude: rt::Const<*const i8> = rt::Const::new(c"\ntype void;\ntype never;\n\ntype IntegerLiteral constexpr 'IntegerLiteral';\n\nnamespace torque_internal {\n  struct Reference<T: type> {\n    const object: HeapObject;\n    const offset: intptr;\n  }\n  type ConstReference<T : type> extends Reference<T>;\n  type MutableReference<T : type> extends ConstReference<T>;\n\n  type UninitializedHeapObject extends HeapObject;\n  macro DownCastForTorqueClass<T : type extends HeapObject>(o: HeapObject):\n      T labels _CastError {\n    return %RawDownCast<T>(o);\n  }\n  macro IsWithContext<T : type extends HeapObject>(o: HeapObject): bool {\n    return false;\n  }\n}\n\nnamespace torque_internal {\n  intrinsic %SizeOf<T: type>(): constexpr int31;\n  macro TimesSizeOf<T: type>(i: intptr): intptr {\n    return i * %SizeOf<T>();\n  }\n  struct Slice<T: type, Reference: type> {\n    macro AtIndex(index: intptr): Reference {\n      return unsafe::NewReference<T>(\n          this.object, this.offset + TimesSizeOf<T>(index));\n    }\n    const object: HeapObject;\n    const offset: intptr;\n    const length: intptr;\n  }\n  namespace unsafe {\n    macro NewReference<T: type>(object: HeapObject, offset: intptr): &T {\n      return %RawDownCast<&T>(Reference<T>{object: object, offset: offset});\n    }\n    macro NewMutableSlice<T: type>(\n        object: HeapObject, offset: intptr, length: intptr): MutableSlice<T> {\n      return %RawDownCast<MutableSlice<T>>(\n          Slice<T, &T>{object: object, offset: offset, length: length});\n    }\n    macro NewConstSlice<T: type>(\n        object: HeapObject, offset: intptr, length: intptr): ConstSlice<T> {\n      return %RawDownCast<ConstSlice<T>>(\n          Slice<T, const &T>{object: object, offset: offset, length: length});\n    }\n  }\n  intrinsic %IndexedFieldLength<T: type>(o: T, f: constexpr string): intptr;\n  intrinsic %FieldSlice<T: type, TSlice: type>(o: T, f: constexpr string):\n      TSlice;\n}\ntype MutableSlice<T : type> extends torque_internal::Slice<T, &T>;\ntype ConstSlice<T : type> extends torque_internal::Slice<T, const &T>;\n\ntype Tagged generates 'TNode<MaybeObject>' constexpr 'MaybeObject';\ntype StrongTagged extends Tagged\n    generates 'TNode<Object>' constexpr 'Object';\ntype Smi extends StrongTagged generates 'TNode<Smi>' constexpr 'Smi';\ntype WeakHeapObject extends Tagged;\ntype Weak<T : type extends HeapObject> extends WeakHeapObject;\ntype TaggedIndex extends StrongTagged;\ntype TaggedZeroPattern extends TaggedIndex;\n\n@abstract\n@doNotGenerateCppClass\nextern class HeapObject extends StrongTagged {\n  map: Map;\n}\ntype Map extends HeapObject generates 'TNode<Map>';\ntype Object = Smi | HeapObject;\ntype Number = Smi|HeapNumber;\ntype JSReceiver extends HeapObject generates 'TNode<JSReceiver>';\ntype JSObject extends JSReceiver generates 'TNode<JSObject>';\ntype int32 generates 'TNode<Int32T>' constexpr 'int32_t';\ntype uint32 generates 'TNode<Uint32T>' constexpr 'uint32_t';\ntype int31 extends int32\n    generates 'TNode<Int32T>' constexpr 'int31_t';\ntype uint31 extends uint32\n    generates 'TNode<Uint32T>' constexpr 'uint31_t';\ntype int16 extends int31\n    generates 'TNode<Int16T>' constexpr 'int16_t';\ntype uint16 extends uint31\n    generates 'TNode<Uint16T>' constexpr 'uint16_t';\ntype int8 extends int16 generates 'TNode<Int8T>' constexpr 'int8_t';\ntype uint8 extends uint16\n    generates 'TNode<Uint8T>' constexpr 'uint8_t';\ntype int64 generates 'TNode<Int64T>' constexpr 'int64_t';\ntype uint64 generates 'TNode<UInt64T>' constexpr 'uint64_t';\ntype intptr generates 'TNode<IntPtrT>' constexpr 'intptr_t';\ntype uintptr generates 'TNode<UintPtrT>' constexpr 'uintptr_t';\ntype float32 generates 'TNode<Float32T>' constexpr 'float';\ntype float64 generates 'TNode<Float64T>' constexpr 'double';\ntype bool generates 'TNode<BoolT>' constexpr 'bool';\ntype bint generates 'TNode<BInt>' constexpr 'BInt';\ntype string constexpr 'const char*';\ntype RawPtr generates 'TNode<RawPtrT>' constexpr 'void*';\ntype ExternalPointer\n    generates 'TNode<ExternalPointerT>' constexpr 'ExternalPointer_t';\ntype CppHeapPointer\n    generates 'TNode<CppHeapPointerT>' constexpr 'CppHeapPointer_t';\ntype TrustedPointer\n    generates 'TNode<TrustedPointerT>' constexpr 'TrustedPointer_t';\ntype ProtectedPointer extends Tagged;\ntype InstructionStream extends HeapObject generates 'TNode<InstructionStream>';\ntype BuiltinPtr extends Smi generates 'TNode<BuiltinPtr>';\ntype Context extends HeapObject generates 'TNode<Context>';\ntype NativeContext extends Context;\ntype SmiTagged<T : type extends uint31> extends Smi;\ntype String extends HeapObject;\ntype HeapNumber extends HeapObject;\ntype FixedArrayBase extends HeapObject;\ntype Lazy<T: type>;\n\nstruct float64_or_undefined_or_hole {\n  is_undefined: bool;\n  is_hole: bool;\n  value: float64;\n}\n\nextern operator '+' macro IntPtrAdd(intptr, intptr): intptr;\nextern operator '*' macro IntPtrMul(intptr, intptr): intptr;\nextern operator '!' macro Word32BinaryNot(bool): bool;\nextern operator '==' macro Word32Equal(int32, int32): bool;\n\nintrinsic %FromConstexpr<To: type, From: type>(b: From): To;\nmacro Convert<To: type, From: type>(i: From): To;\nextern macro SmiUntag(Smi): intptr;\nConvert<intptr, Smi>(s: Smi): intptr {\n  return SmiUntag(s);\n}\nConvert<intptr, intptr>(i: intptr): intptr {\n  return i;\n}\nConvert<intptr, constexpr int31>(i: constexpr int31): intptr {\n  return %FromConstexpr<intptr>(i);\n}\nintrinsic %RawDownCast<To: type, From: type>(x: From): To;\nintrinsic %RawConstexprCast<To: type, From: type>(f: From): To;\nextern macro SmiConstant(constexpr Smi): Smi;\nextern macro TaggedToSmi(Object): Smi\n    labels CastError;\nextern macro TaggedToHeapObject(Object): HeapObject\n    labels CastError;\nextern macro Float64SilenceNaN(float64): float64;\n\nextern macro IntPtrConstant(constexpr int31): intptr;\nextern macro ConstexprIntegerLiteralToInt32(constexpr IntegerLiteral): constexpr int32;\nextern macro SmiFromInt32(int32): Smi;\n\nmacro FromConstexpr<To: type, From: type>(o: From): To;\nFromConstexpr<Smi, constexpr Smi>(s: constexpr Smi): Smi {\n  return SmiConstant(s);\n}\nFromConstexpr<Smi, constexpr int31>(s: constexpr int31): Smi {\n  return %FromConstexpr<Smi>(s);\n}\nFromConstexpr<intptr, constexpr int31>(i: constexpr int31): intptr {\n  return IntPtrConstant(i);\n}\nFromConstexpr<intptr, constexpr intptr>(i: constexpr intptr): intptr {\n  return %FromConstexpr<intptr>(i);\n}\nFromConstexpr<intptr, constexpr IntegerLiteral>(\n    i: constexpr IntegerLiteral): intptr {\n  return %FromConstexpr<intptr>(i);\n}\nextern macro BoolConstant(constexpr bool): bool;\nFromConstexpr<bool, constexpr bool>(b: constexpr bool): bool {\n  return BoolConstant(b);\n}\nFromConstexpr<int32, constexpr int31>(i: constexpr int31): int32 {\n  return %FromConstexpr<int32>(i);\n}\nFromConstexpr<int32, constexpr int32>(i: constexpr int32): int32 {\n  return %FromConstexpr<int32>(i);\n}\nFromConstexpr<int32, constexpr IntegerLiteral>(i: constexpr IntegerLiteral): int32 {\n  return FromConstexpr<int32>(ConstexprIntegerLiteralToInt32(i));\n}\nFromConstexpr<Smi, constexpr IntegerLiteral>(i: constexpr IntegerLiteral): Smi {\n  return SmiFromInt32(FromConstexpr<int32>(i));\n}\n\nmacro Cast<A : type extends Object>(implicit context: Context)(o: Object): A\n    labels CastError {\n  return Cast<A>(TaggedToHeapObject(o) otherwise CastError)\n      otherwise CastError;\n}\nmacro Cast<A : type extends HeapObject>(o: HeapObject): A\n    labels CastError;\nCast<Smi>(o: Object): Smi\n    labels CastError {\n  return TaggedToSmi(o) otherwise CastError;\n}\n".as_ptr());

pub unsafe fn TestCompileTorque(ret: *mut TorqueCompilerResult, source: *mut basic_string<i8>) {
    rt::local!(options, TorqueCompilerOptions);
    TorqueCompilerOptions::ctor(options);
    let _options = rt::guard(options);
    <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*options).output_directory, rt::EMPTY.as_ptr());
    (*options).collect_language_server_data = false;
    (*options).force_assert_statements = false;
    <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*options).v8_root, c".".as_ptr());
    {
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8(t_1.p(), *kTestTorquePrelude.p(), source);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(source, t_1.live());
    }
    {
        rt::temp!(t_2, TorqueCompilerOptions);
        TorqueCompilerOptions::ctor_TorqueCompilerOptions_ref(t_2.p(), options);
        CompileTorque(ret, source, t_2.live());
    }
}

pub unsafe fn ExpectSuccessfulCompilation(source: *mut basic_string<i8>) {
    rt::local!(result, TorqueCompilerResult);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_1.p(), source);
        TestCompileTorque(result, t_1.live());
    }
    let _result = rt::guard(result);
    let mut messages = vector_string::new();
    let _messages = rt::guard(&raw mut messages);
    for message in rt::each(
        vector_TorqueMessage::begin(&raw mut (*result).messages).__i_,
        vector_TorqueMessage::end(&raw mut (*result).messages).__i_,
    ) {
        vector_string::__Cr_push_back_string_ref_ccded(&raw mut messages, &raw const (*message).message);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_vector_string_vector_string(
            &raw mut gtest_ar,
            c"messages".as_ptr(),
            c"std::vector<std::string>{}".as_ptr(),
            &raw const messages,
            &rt::scoped(vector_string::new()).0,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_2, Message);
                rt::temp!(t_4, AssertHelper);
                Message::ctor(t_2.p());
                let a_3 = t_2.live() as *const Message;
                AssertHelper::ctor(
                    t_4.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    243,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_4.live(), a_3);
            }
        }
    }
}

pub unsafe fn ExpectFailingCompilation_HasSubstrMatcher_string(
    source: *mut basic_string<i8>,
    message_patterns: *mut vector_542c,
) {
    rt::local!(result, TorqueCompilerResult);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_1.p(), source);
        TestCompileTorque(result, t_1.live());
    }
    let _result = rt::guard(result);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(vector_TorqueMessage::empty(&raw const (*result).messages)),
            expected_result: false,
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
                        __data_: c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        __size_: 46,
                        _of: std::marker::PhantomData,
                    },
                    254,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_5.p(),
                            &raw const gtest_are_.assertion_result,
                            c"result.messages.empty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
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
        CmpHelperGE_usize_usize(
            &raw mut gtest_ar,
            c"result.messages.size()".as_ptr(),
            c"message_patterns.size()".as_ptr(),
            &vector_TorqueMessage::size(&raw const (*result).messages),
            &vector_542c::size(message_patterns),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_6, Message);
                rt::temp!(t_8, AssertHelper);
                Message::ctor(t_6.p());
                let a_7 = t_6.live() as *const Message;
                AssertHelper::ctor(
                    t_8.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    255,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_8.live(), a_7);
            }
        }
    }
    let mut limit = vector_542c::size(message_patterns);
    if vector_TorqueMessage::size(&raw const (*result).messages) < limit {
        limit = vector_TorqueMessage::size(&raw const (*result).messages);
    }
    for i in 0..limit {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_9, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_9.p(), {
                    PolymorphicMatcher::<HasSubstrMatcher_string>::testing_ctor_PolymorphicMatcher_HasSubstrMatcher_string_ref_0baa4(t_10.p(), &raw const (*vector_542c::op_index(message_patterns, i)).first);
                    t_10.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_9.live(), c"result.messages[i].message".as_ptr(), &raw const (*vector_TorqueMessage::op_index(&raw mut (*result).messages, i)).message);
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        if (*vector_542c::op_index(message_patterns, i)).second.op_ne(&LineAndColumn::Invalid()) {
            let mut actual = (*vector_TorqueMessage::op_index(&raw mut (*result).messages, i)).position;
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        __optional_storage_base_SourcePosition::__Cr_has_value_const_8f61d(
                            &raw const actual.base.base.base.base.base,
                        ),
                    ),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_14, Message);
                        rt::temp!(t_17, basic_string<i8>);
                        rt::temp!(t_16, AssertHelper);
                        Message::ctor(t_14.p());
                        let a_15 = t_14.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_16.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            264,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_17.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"actual.has_value()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_17.live()
                            }),
                        );
                        AssertHelper::op_assign(t_16.live(), a_15);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_LineAndColumn_LineAndColumn(
                    &raw mut gtest_ar,
                    c"actual->start".as_ptr(),
                    c"message_patterns[i].second".as_ptr(),
                    &raw const (*__Cr_optional_15d95::<SourcePosition>::__Cr_op_arrow_35013(&raw mut actual)).start,
                    &raw const (*vector_542c::op_index(message_patterns, i)).second,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_18, Message);
                        rt::temp!(t_20, AssertHelper);
                        Message::ctor(t_18.p());
                        let a_19 = t_18.live() as *const Message;
                        AssertHelper::ctor(
                            t_20.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            265,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_20.live(), a_19);
                    }
                }
            }
        }
    }
}

pub unsafe fn ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(
    source: *mut basic_string<i8>,
    message_pattern: *mut PolymorphicMatcher<HasSubstrMatcher_string>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        let mut t_5 = rt::room!(LineAndColumn);
        rt::temp!(t_3, [pair_3bd7; 1]);
        rt::temp!(t_2, vector_542c);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), source);
        ExpectFailingCompilation_HasSubstrMatcher_string(t_1.live(), {
            vector_542c::ctor_initializer_list_7ed4(
                t_2.p(),
                initializer_list::<pair_3bd7> {
                    __begin_: {
                        let a_4 = t_3.p() as *mut pair_3bd7;
                        t_5 = LineAndColumn::Invalid();
                        pair_3bd7::ctor_5e62(a_4, message_pattern, &raw mut t_5);
                        t_3.live()
                    } as *const pair_3bd7,
                    __size_: 1,
                },
            );
            t_2.live()
        });
    }
}

// TODO(almuthanna): the definition of this function is skipped on Fuchsia
// because it causes an 'unused function' exception upon buidling gn
// Ticket: https://crbug.com/1028617

pub unsafe fn CountPreludeLines() -> i32 {
    if *CountPreludeLines_result.p() == -1 {
        rt::local!(prelude, basic_string<i8>);
        <basic_string<i8>>::ctor_0(prelude, *kTestTorquePrelude.p(), rt::zeroed!(allocator<i8>));
        let _prelude = rt::guard(prelude);
        *CountPreludeLines_result.p() = count___wrap_iter_i8_ptr_i8(
            <basic_string<i8>>::__Cr_begin_97e26(prelude),
            <basic_string<i8>>::end(prelude),
            &(b'\n' as i8),
        ) as i32;
    }
    *CountPreludeLines_result.p()
}

pub static CountPreludeLines_result: rt::Global<i32> = rt::Global::new(-1);

// TODO(almuthanna): the definition of this function is skipped on Fuchsia
// because it causes an 'unused function' exception upon buidling gn
// Ticket: https://crbug.com/1028617

pub unsafe fn SubstrTester(ret: *mut pair_3bd7, message: *const basic_string<i8>, line: i32, col: i32) {
    // Change line and column from 1-based to 0-based.
    {
        rt::temp!(t_1, PolymorphicMatcher<HasSubstrMatcher_string>);
        HasSubstr_string(t_1.p(), message);
        pair_3bd7::ctor_68ef(
            ret,
            t_1.live(),
            &mut LineAndColumn::WithUnknownOffset(
                line.wrapping_add(CountPreludeLines()).wrapping_sub(1),
                col.wrapping_sub(1),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_Prelude_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_Prelude_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_Prelude_Test),
    pub delete: unsafe fn(*mut Torque_Prelude_Test),
    pub SetUp: unsafe fn(*mut Torque_Prelude_Test),
    pub TearDown: unsafe fn(*mut Torque_Prelude_Test),
    pub TestBody: unsafe fn(*mut Torque_Prelude_Test),
    pub Setup: unsafe fn(*mut Torque_Prelude_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_Prelude_Test_VTABLE: rt::Const<(rt::VTable<Torque_Prelude_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Torque_Prelude_Test_vtable {
            destroy: Torque_Prelude_Test::dtor,
            delete: |p0| unsafe {
                Torque_Prelude_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Torque_Prelude_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Torque_Prelude_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_Prelude_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_Prelude_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_Prelude_Test_test_info_() {
    *Torque_Prelude_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5572_25572);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Prelude".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    312,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                312,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                312,
            ),
            __Cr_unique_ptr_5572_25572::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_Prelude_Test>>(TestFactoryImpl::<
                    Torque_Prelude_Test,
                >::internal_new_bd0c1(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_Prelude_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_StackDeleteRange_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_StackDeleteRange_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_StackDeleteRange_Test),
    pub delete: unsafe fn(*mut Torque_StackDeleteRange_Test),
    pub SetUp: unsafe fn(*mut Torque_StackDeleteRange_Test),
    pub TearDown: unsafe fn(*mut Torque_StackDeleteRange_Test),
    pub TestBody: unsafe fn(*mut Torque_StackDeleteRange_Test),
    pub Setup: unsafe fn(*mut Torque_StackDeleteRange_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_StackDeleteRange_Test_VTABLE: rt::Const<(rt::VTable<Torque_StackDeleteRange_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Torque_StackDeleteRange_Test_vtable {
            destroy: Torque_StackDeleteRange_Test::dtor,
            delete: |p0| unsafe {
                Torque_StackDeleteRange_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Torque_StackDeleteRange_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Torque_StackDeleteRange_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut stack = Stack::<i32>::new_initializer_list_i32(initializer_list::<i32> {
            __begin_: &[1i32, 2, 3, 4, 5, 6, 7] as *const [i32; 7] as *const i32,
            __size_: 7,
        });
        let _stack = rt::guard(&raw mut stack);
        Stack::<i32>::torque_DeleteRange_StackRange_9f988(
            &raw mut stack,
            StackRange::new(BottomOffset { offset: 2 }, BottomOffset { offset: 4 }),
        );
        let mut result = Stack::<i32>::new_initializer_list_i32(initializer_list::<i32> {
            __begin_: &[1i32, 2, 5, 6, 7] as *const [i32; 5] as *const i32,
            __size_: 5,
        });
        let _result = rt::guard(&raw mut result);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Stack::<i32>::op_eq(&raw const stack, &raw const result)),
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
                            __data_: c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        318,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"stack == result".as_ptr(),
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_StackDeleteRange_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_StackDeleteRange_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_StackDeleteRange_Test_test_info_() {
    *Torque_StackDeleteRange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c56a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackDeleteRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    314,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                314,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                314,
            ),
            unique_ptr_c56a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_StackDeleteRange_Test>>(TestFactoryImpl::<
                    Torque_StackDeleteRange_Test,
                >::internal_new_26852(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_StackDeleteRange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_TypeNamingConventionLintError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_TypeNamingConventionLintError_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_TypeNamingConventionLintError_Test),
    pub delete: unsafe fn(*mut Torque_TypeNamingConventionLintError_Test),
    pub SetUp: unsafe fn(*mut Torque_TypeNamingConventionLintError_Test),
    pub TearDown: unsafe fn(*mut Torque_TypeNamingConventionLintError_Test),
    pub TestBody: unsafe fn(*mut Torque_TypeNamingConventionLintError_Test),
    pub Setup: unsafe fn(*mut Torque_TypeNamingConventionLintError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_TypeNamingConventionLintError_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_TypeNamingConventionLintError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_TypeNamingConventionLintError_Test_vtable {
        destroy: Torque_TypeNamingConventionLintError_Test::dtor,
        delete: |p0| unsafe {
            Torque_TypeNamingConventionLintError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_TypeNamingConventionLintError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_TypeNamingConventionLintError_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"\n    type foo generates 'TNode<Foo>';\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_1.live(), {
                HasSubstr::<6>(t_2.p(), rt::literal(b"\"foo\"\0"));
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_TypeNamingConventionLintError_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_TypeNamingConventionLintError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_TypeNamingConventionLintError_Test_test_info_() {
    *Torque_TypeNamingConventionLintError_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_a174);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TypeNamingConventionLintError".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        322,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    322,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    322,
                ),
                unique_ptr_a174::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_TypeNamingConventionLintError_Test>>(
                        TestFactoryImpl::<Torque_TypeNamingConventionLintError_Test>::internal_new_07642(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl Torque_TypeNamingConventionLintError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_StructNamingConventionLintError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_StructNamingConventionLintError_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_StructNamingConventionLintError_Test),
    pub delete: unsafe fn(*mut Torque_StructNamingConventionLintError_Test),
    pub SetUp: unsafe fn(*mut Torque_StructNamingConventionLintError_Test),
    pub TearDown: unsafe fn(*mut Torque_StructNamingConventionLintError_Test),
    pub TestBody: unsafe fn(*mut Torque_StructNamingConventionLintError_Test),
    pub Setup: unsafe fn(*mut Torque_StructNamingConventionLintError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_StructNamingConventionLintError_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_StructNamingConventionLintError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_StructNamingConventionLintError_Test_vtable {
        destroy: Torque_StructNamingConventionLintError_Test::dtor,
        delete: |p0| unsafe {
            Torque_StructNamingConventionLintError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_StructNamingConventionLintError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_StructNamingConventionLintError_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"\n    struct foo {}\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_1.live(), {
                HasSubstr::<6>(t_2.p(), rt::literal(b"\"foo\"\0"));
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_StructNamingConventionLintError_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_StructNamingConventionLintError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_StructNamingConventionLintError_Test_test_info_() {
    *Torque_StructNamingConventionLintError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f19b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StructNamingConventionLintError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    329,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                329,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                329,
            ),
            unique_ptr_f19b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_StructNamingConventionLintError_Test>>(
                    TestFactoryImpl::<Torque_StructNamingConventionLintError_Test>::internal_new_70c19(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_StructNamingConventionLintError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_ClassDefinition_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_ClassDefinition_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_ClassDefinition_Test),
    pub delete: unsafe fn(*mut Torque_ClassDefinition_Test),
    pub SetUp: unsafe fn(*mut Torque_ClassDefinition_Test),
    pub TearDown: unsafe fn(*mut Torque_ClassDefinition_Test),
    pub TestBody: unsafe fn(*mut Torque_ClassDefinition_Test),
    pub Setup: unsafe fn(*mut Torque_ClassDefinition_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_ClassDefinition_Test_VTABLE: rt::Const<(rt::VTable<Torque_ClassDefinition_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Torque_ClassDefinition_Test_vtable {
            destroy: Torque_ClassDefinition_Test::dtor,
            delete: |p0| unsafe {
                Torque_ClassDefinition_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Torque_ClassDefinition_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Torque_ClassDefinition_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"\n    extern class TestClassWithAllTypes extends HeapObject {\n      a: int8;\n      b: uint8;\n      b2: uint8;\n      b3: uint8;\n      c: int16;\n      d: uint16;\n      e: int32;\n      f: uint32;\n      g: RawPtr;\n      h: intptr;\n      i: uintptr;\n    }\n\n    @export\n    macro TestClassWithAllTypesLoadsAndStores(\n        t: TestClassWithAllTypes, r: RawPtr, v1: int8, v2: uint8, v3: int16,\n        v4: uint16, v5: int32, v6: uint32, v7: intptr, v8: uintptr): void {\n      t.a = v1;\n      t.b = v2;\n      t.c = v3;\n      t.d = v4;\n      t.e = v5;\n      t.f = v6;\n      t.g = r;\n      t.h = v7;\n      t.i = v8;\n      t.a = t.a;\n      t.b = t.b;\n      t.c = t.c;\n      t.d = t.d;\n      t.e = t.e;\n      t.f = t.f;\n      t.g = t.g;\n      t.h = t.h;\n      t.i = t.i;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_ClassDefinition_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_ClassDefinition_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_ClassDefinition_Test_test_info_() {
    *Torque_ClassDefinition_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ea6d_2ea6d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClassDefinition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    336,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                336,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                336,
            ),
            __Cr_unique_ptr_ea6d_2ea6d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_ClassDefinition_Test>>(TestFactoryImpl::<
                    Torque_ClassDefinition_Test,
                >::internal_new_1bfd0(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_ClassDefinition_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_TypeDeclarationOrder_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_TypeDeclarationOrder_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_TypeDeclarationOrder_Test),
    pub delete: unsafe fn(*mut Torque_TypeDeclarationOrder_Test),
    pub SetUp: unsafe fn(*mut Torque_TypeDeclarationOrder_Test),
    pub TearDown: unsafe fn(*mut Torque_TypeDeclarationOrder_Test),
    pub TestBody: unsafe fn(*mut Torque_TypeDeclarationOrder_Test),
    pub Setup: unsafe fn(*mut Torque_TypeDeclarationOrder_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_TypeDeclarationOrder_Test_VTABLE: rt::Const<(rt::VTable<Torque_TypeDeclarationOrder_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Torque_TypeDeclarationOrder_Test_vtable {
            destroy: Torque_TypeDeclarationOrder_Test::dtor,
            delete: |p0| unsafe {
                Torque_TypeDeclarationOrder_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Torque_TypeDeclarationOrder_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Torque_TypeDeclarationOrder_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"\n    type Baztype = Foo | FooType;\n\n    @abstract\n    extern class Foo extends HeapObject {\n      fooField: FooType;\n    }\n\n    extern class Bar extends Foo {\n      barField: Bartype;\n      bazfield: Baztype;\n    }\n\n    type Bartype = FooType;\n\n    type FooType = Smi | Bar;\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_TypeDeclarationOrder_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_TypeDeclarationOrder_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_TypeDeclarationOrder_Test_test_info_() {
    *Torque_TypeDeclarationOrder_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2cd6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeDeclarationOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    378,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                378,
            ),
            unique_ptr_2cd6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_TypeDeclarationOrder_Test>>(TestFactoryImpl::<
                    Torque_TypeDeclarationOrder_Test,
                >::internal_new_8099f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_TypeDeclarationOrder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

// TODO(almuthanna): These tests were skipped because they cause a crash when
// they are ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_ConditionalFields_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_ConditionalFields_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_ConditionalFields_Test),
    pub delete: unsafe fn(*mut Torque_ConditionalFields_Test),
    pub SetUp: unsafe fn(*mut Torque_ConditionalFields_Test),
    pub TearDown: unsafe fn(*mut Torque_ConditionalFields_Test),
    pub TestBody: unsafe fn(*mut Torque_ConditionalFields_Test),
    pub Setup: unsafe fn(*mut Torque_ConditionalFields_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_ConditionalFields_Test_VTABLE: rt::Const<(rt::VTable<Torque_ConditionalFields_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Torque_ConditionalFields_Test_vtable {
            destroy: Torque_ConditionalFields_Test::dtor,
            delete: |p0| unsafe {
                Torque_ConditionalFields_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Torque_ConditionalFields_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Torque_ConditionalFields_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // This class should throw alignment errors if @if decorators aren't
        // working.
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"\n  extern class PreprocessingTest extends HeapObject {\n    @if(FALSE_FOR_TESTING) a: int8;\n    @if(TRUE_FOR_TESTING) a: int16;\n    b: int16;\n    d: int32;\n    @ifnot(TRUE_FOR_TESTING) e: int8;\n    @ifnot(FALSE_FOR_TESTING) f: int16;\n    g: int16;\n    h: int32;\n  }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"\n  extern class PreprocessingTest extends HeapObject {\n    @if(TRUE_FOR_TESTING) a: int8;\n    @if(FALSE_FOR_TESTING) a: int16;\n    b: int16;\n    d: int32;\n    @ifnot(FALSE_FOR_TESTING) e: int8;\n    @ifnot(TRUE_FOR_TESTING) f: int16;\n    g: int16;\n    h: int32;\n  }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_2.live(), {
                HasSubstr::<8>(t_3.p(), rt::literal(b"aligned\0"));
                t_3.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_ConditionalFields_Test_VTABLE.0.0.slots as *const rt::Table;
        // TODO(almuthanna): These tests were skipped because they cause a crash when
        // they are ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }
}

pub static Torque_ConditionalFields_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_ConditionalFields_Test_test_info_() {
    *Torque_ConditionalFields_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5bb3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConditionalFields".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    402,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                402,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                402,
            ),
            unique_ptr_5bb3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_ConditionalFields_Test>>(TestFactoryImpl::<
                    Torque_ConditionalFields_Test,
                >::internal_new_13ad9(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_ConditionalFields_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_ConstexprLetBindingDoesNotCrash_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_ConstexprLetBindingDoesNotCrash_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_ConstexprLetBindingDoesNotCrash_Test),
    pub delete: unsafe fn(*mut Torque_ConstexprLetBindingDoesNotCrash_Test),
    pub SetUp: unsafe fn(*mut Torque_ConstexprLetBindingDoesNotCrash_Test),
    pub TearDown: unsafe fn(*mut Torque_ConstexprLetBindingDoesNotCrash_Test),
    pub TestBody: unsafe fn(*mut Torque_ConstexprLetBindingDoesNotCrash_Test),
    pub Setup: unsafe fn(*mut Torque_ConstexprLetBindingDoesNotCrash_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_ConstexprLetBindingDoesNotCrash_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_ConstexprLetBindingDoesNotCrash_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_ConstexprLetBindingDoesNotCrash_Test_vtable {
        destroy: Torque_ConstexprLetBindingDoesNotCrash_Test::dtor,
        delete: |p0| unsafe {
            Torque_ConstexprLetBindingDoesNotCrash_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_ConstexprLetBindingDoesNotCrash_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_ConstexprLetBindingDoesNotCrash_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"@export macro FooBar(): void { let foo = 0; check(foo >= 0); }".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_1.live(), {
                HasSubstr::<48>(t_2.p(), rt::literal(b"Use 'const' instead of 'let' for variable 'foo'\0"));
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_ConstexprLetBindingDoesNotCrash_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_ConstexprLetBindingDoesNotCrash_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_ConstexprLetBindingDoesNotCrash_Test_test_info_() {
    *Torque_ConstexprLetBindingDoesNotCrash_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fc54);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstexprLetBindingDoesNotCrash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    432,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                432,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                432,
            ),
            unique_ptr_fc54::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_ConstexprLetBindingDoesNotCrash_Test>>(
                    TestFactoryImpl::<Torque_ConstexprLetBindingDoesNotCrash_Test>::internal_new_fa3f3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_ConstexprLetBindingDoesNotCrash_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test),
    pub delete: unsafe fn(*mut Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test),
    pub SetUp: unsafe fn(*mut Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test),
    pub TearDown: unsafe fn(*mut Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test),
    pub TestBody: unsafe fn(*mut Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test),
    pub Setup: unsafe fn(
        *mut Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test_vtable {
        destroy: Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test::dtor,
        delete: |p0| unsafe {
            Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"\n    extern enum SomeEnum {\n      kValue,\n      ...\n    }\n    macro Foo(): void {\n      Bar(SomeEnum::kValue);\n    }\n    macro Bar<T: type>(value: T): void {}\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_1.live(), {
                HasSubstr::<65>(
                    t_2.p(),
                    rt::literal(b"Cannot find non-constexpr type corresponding to constexpr kValue\0"),
                );
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test_test_info_() {
    *Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3ec0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FailedImplicitCastFromConstexprDoesNotCrash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    438,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                438,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                438,
            ),
            unique_ptr_3ec0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test>>(
                    TestFactoryImpl::<Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test>::internal_new_0cf9e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_FailedImplicitCastFromConstexprDoesNotCrash_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test),
    pub delete: unsafe fn(*mut Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test),
    pub SetUp: unsafe fn(*mut Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test),
    pub TearDown: unsafe fn(*mut Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test),
    pub TestBody: unsafe fn(*mut Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test),
    pub Setup: unsafe fn(
        *mut Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test_vtable {
        destroy: Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test::dtor,
        delete: |p0| unsafe {
            Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"\n    @export macro Foo(): void {\n      let __x;\n    }\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_1.live(), {
                HasSubstr::<12>(t_2.p(), rt::literal(b"Lexer Error\0"));
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test_test_info_() {
    *Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dde7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoubleUnderScorePrefixIllegalForIdentifiers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    454,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                454,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                454,
            ),
            unique_ptr_dde7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test>>(
                    TestFactoryImpl::<Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test>::internal_new_49de6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_DoubleUnderScorePrefixIllegalForIdentifiers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_UnusedLetBindingLintError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_UnusedLetBindingLintError_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_UnusedLetBindingLintError_Test),
    pub delete: unsafe fn(*mut Torque_UnusedLetBindingLintError_Test),
    pub SetUp: unsafe fn(*mut Torque_UnusedLetBindingLintError_Test),
    pub TearDown: unsafe fn(*mut Torque_UnusedLetBindingLintError_Test),
    pub TestBody: unsafe fn(*mut Torque_UnusedLetBindingLintError_Test),
    pub Setup: unsafe fn(*mut Torque_UnusedLetBindingLintError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_UnusedLetBindingLintError_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_UnusedLetBindingLintError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_UnusedLetBindingLintError_Test_vtable {
        destroy: Torque_UnusedLetBindingLintError_Test::dtor,
        delete: |p0| unsafe {
            Torque_UnusedLetBindingLintError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_UnusedLetBindingLintError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_UnusedLetBindingLintError_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"\n    @export macro Foo(y: Smi): void {\n      let x: Smi = y;\n    }\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_1.live(), {
                HasSubstr::<28>(t_2.p(), rt::literal(b"Variable 'x' is never used.\0"));
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_UnusedLetBindingLintError_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_UnusedLetBindingLintError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_UnusedLetBindingLintError_Test_test_info_() {
    *Torque_UnusedLetBindingLintError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f03c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnusedLetBindingLintError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    464,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                464,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                464,
            ),
            unique_ptr_f03c::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<Torque_UnusedLetBindingLintError_Test>>(TestFactoryImpl::<
                        Torque_UnusedLetBindingLintError_Test,
                    >::internal_new_3b6a6(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_UnusedLetBindingLintError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_UnderscorePrefixSilencesUnusedWarning_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_UnderscorePrefixSilencesUnusedWarning_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_UnderscorePrefixSilencesUnusedWarning_Test),
    pub delete: unsafe fn(*mut Torque_UnderscorePrefixSilencesUnusedWarning_Test),
    pub SetUp: unsafe fn(*mut Torque_UnderscorePrefixSilencesUnusedWarning_Test),
    pub TearDown: unsafe fn(*mut Torque_UnderscorePrefixSilencesUnusedWarning_Test),
    pub TestBody: unsafe fn(*mut Torque_UnderscorePrefixSilencesUnusedWarning_Test),
    pub Setup:
        unsafe fn(*mut Torque_UnderscorePrefixSilencesUnusedWarning_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_UnderscorePrefixSilencesUnusedWarning_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_UnderscorePrefixSilencesUnusedWarning_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_UnderscorePrefixSilencesUnusedWarning_Test_vtable {
        destroy: Torque_UnderscorePrefixSilencesUnusedWarning_Test::dtor,
        delete: |p0| unsafe {
            Torque_UnderscorePrefixSilencesUnusedWarning_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_UnderscorePrefixSilencesUnusedWarning_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_UnderscorePrefixSilencesUnusedWarning_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"\n    @export macro Foo(y: Smi): void {\n      let _x: Smi = y;\n    }\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectSuccessfulCompilation(t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const Torque_UnderscorePrefixSilencesUnusedWarning_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_UnderscorePrefixSilencesUnusedWarning_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_UnderscorePrefixSilencesUnusedWarning_Test_test_info_() {
    *Torque_UnderscorePrefixSilencesUnusedWarning_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f5e1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnderscorePrefixSilencesUnusedWarning".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    473,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                473,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                473,
            ),
            unique_ptr_f5e1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_UnderscorePrefixSilencesUnusedWarning_Test>>(
                    TestFactoryImpl::<Torque_UnderscorePrefixSilencesUnusedWarning_Test>::internal_new_d2796(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_UnderscorePrefixSilencesUnusedWarning_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

// TODO(almuthanna): This test was skipped because it causes a crash when it is
// ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_UsingUnderscorePrefixedIdentifierError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_UsingUnderscorePrefixedIdentifierError_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_UsingUnderscorePrefixedIdentifierError_Test),
    pub delete: unsafe fn(*mut Torque_UsingUnderscorePrefixedIdentifierError_Test),
    pub SetUp: unsafe fn(*mut Torque_UsingUnderscorePrefixedIdentifierError_Test),
    pub TearDown: unsafe fn(*mut Torque_UsingUnderscorePrefixedIdentifierError_Test),
    pub TestBody: unsafe fn(*mut Torque_UsingUnderscorePrefixedIdentifierError_Test),
    pub Setup:
        unsafe fn(*mut Torque_UsingUnderscorePrefixedIdentifierError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_UsingUnderscorePrefixedIdentifierError_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_UsingUnderscorePrefixedIdentifierError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_UsingUnderscorePrefixedIdentifierError_Test_vtable {
        destroy: Torque_UsingUnderscorePrefixedIdentifierError_Test::dtor,
        delete: |p0| unsafe {
            Torque_UsingUnderscorePrefixedIdentifierError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_UsingUnderscorePrefixedIdentifierError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_UsingUnderscorePrefixedIdentifierError_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"\n    @export macro Foo(y: Smi): void {\n      let _x: Smi = y;\n      check(_x == y);\n    }\n  "
                    .as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_1.live(), {
                HasSubstr::<25>(t_2.p(), rt::literal(b"Trying to reference '_x'\0"));
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const Torque_UsingUnderscorePrefixedIdentifierError_Test_VTABLE.0.0.slots as *const rt::Table;
        // TODO(almuthanna): This test was skipped because it causes a crash when it is
        // ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }
}

pub static Torque_UsingUnderscorePrefixedIdentifierError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_UsingUnderscorePrefixedIdentifierError_Test_test_info_() {
    *Torque_UsingUnderscorePrefixedIdentifierError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bd7f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UsingUnderscorePrefixedIdentifierError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    485,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                485,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                485,
            ),
            unique_ptr_bd7f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_UsingUnderscorePrefixedIdentifierError_Test>>(
                    TestFactoryImpl::<Torque_UsingUnderscorePrefixedIdentifierError_Test>::internal_new_7f43c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_UsingUnderscorePrefixedIdentifierError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_UnusedArgumentLintError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_UnusedArgumentLintError_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_UnusedArgumentLintError_Test),
    pub delete: unsafe fn(*mut Torque_UnusedArgumentLintError_Test),
    pub SetUp: unsafe fn(*mut Torque_UnusedArgumentLintError_Test),
    pub TearDown: unsafe fn(*mut Torque_UnusedArgumentLintError_Test),
    pub TestBody: unsafe fn(*mut Torque_UnusedArgumentLintError_Test),
    pub Setup: unsafe fn(*mut Torque_UnusedArgumentLintError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_UnusedArgumentLintError_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_UnusedArgumentLintError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_UnusedArgumentLintError_Test_vtable {
        destroy: Torque_UnusedArgumentLintError_Test::dtor,
        delete: |p0| unsafe {
            Torque_UnusedArgumentLintError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_UnusedArgumentLintError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_UnusedArgumentLintError_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"\n    @export macro Foo(x: Smi): void {}\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_1.live(), {
                HasSubstr::<28>(t_2.p(), rt::literal(b"Variable 'x' is never used.\0"));
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_UnusedArgumentLintError_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_UnusedArgumentLintError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_UnusedArgumentLintError_Test_test_info_() {
    *Torque_UnusedArgumentLintError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1a82_01a82);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnusedArgumentLintError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    496,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                496,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                496,
            ),
            __Cr_unique_ptr_1a82_01a82::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<Torque_UnusedArgumentLintError_Test>>(TestFactoryImpl::<
                        Torque_UnusedArgumentLintError_Test,
                    >::internal_new_a7d50(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_UnusedArgumentLintError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test),
    pub delete: unsafe fn(*mut Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test),
    pub SetUp: unsafe fn(*mut Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test),
    pub TearDown: unsafe fn(*mut Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test),
    pub TestBody: unsafe fn(*mut Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test),
    pub Setup: unsafe fn(
        *mut Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test_vtable {
        destroy: Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test::dtor,
        delete: |p0| unsafe {
            Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"\n    @export macro Foo(_y: Smi): void {}\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectSuccessfulCompilation(t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test_test_info_() {
    *Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7b42);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UsingUnderscorePrefixedArgumentSilencesWarning".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    503,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                503,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                503,
            ),
            unique_ptr_7b42::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test>,
                >(TestFactoryImpl::<
                    Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test,
                >::internal_new_c0707());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_UsingUnderscorePrefixedArgumentSilencesWarning_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_UnusedLabelLintError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_UnusedLabelLintError_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_UnusedLabelLintError_Test),
    pub delete: unsafe fn(*mut Torque_UnusedLabelLintError_Test),
    pub SetUp: unsafe fn(*mut Torque_UnusedLabelLintError_Test),
    pub TearDown: unsafe fn(*mut Torque_UnusedLabelLintError_Test),
    pub TestBody: unsafe fn(*mut Torque_UnusedLabelLintError_Test),
    pub Setup: unsafe fn(*mut Torque_UnusedLabelLintError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_UnusedLabelLintError_Test_VTABLE: rt::Const<(rt::VTable<Torque_UnusedLabelLintError_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Torque_UnusedLabelLintError_Test_vtable {
            destroy: Torque_UnusedLabelLintError_Test::dtor,
            delete: |p0| unsafe {
                Torque_UnusedLabelLintError_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Torque_UnusedLabelLintError_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Torque_UnusedLabelLintError_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"\n    @export macro Foo(): void labels Bar {}\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_1.live(), {
                HasSubstr::<27>(t_2.p(), rt::literal(b"Label 'Bar' is never used.\0"));
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_UnusedLabelLintError_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_UnusedLabelLintError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_UnusedLabelLintError_Test_test_info_() {
    *Torque_UnusedLabelLintError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_080a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnusedLabelLintError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    509,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                509,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                509,
            ),
            unique_ptr_080a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_UnusedLabelLintError_Test>>(TestFactoryImpl::<
                    Torque_UnusedLabelLintError_Test,
                >::internal_new_c69f9(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_UnusedLabelLintError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_UsingUnderScorePrefixLabelSilencesWarning_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_UsingUnderScorePrefixLabelSilencesWarning_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_UsingUnderScorePrefixLabelSilencesWarning_Test),
    pub delete: unsafe fn(*mut Torque_UsingUnderScorePrefixLabelSilencesWarning_Test),
    pub SetUp: unsafe fn(*mut Torque_UsingUnderScorePrefixLabelSilencesWarning_Test),
    pub TearDown: unsafe fn(*mut Torque_UsingUnderScorePrefixLabelSilencesWarning_Test),
    pub TestBody: unsafe fn(*mut Torque_UsingUnderScorePrefixLabelSilencesWarning_Test),
    pub Setup: unsafe fn(
        *mut Torque_UsingUnderScorePrefixLabelSilencesWarning_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_UsingUnderScorePrefixLabelSilencesWarning_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_UsingUnderScorePrefixLabelSilencesWarning_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_UsingUnderScorePrefixLabelSilencesWarning_Test_vtable {
        destroy: Torque_UsingUnderScorePrefixLabelSilencesWarning_Test::dtor,
        delete: |p0| unsafe {
            Torque_UsingUnderScorePrefixLabelSilencesWarning_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_UsingUnderScorePrefixLabelSilencesWarning_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_UsingUnderScorePrefixLabelSilencesWarning_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"\n    @export macro Foo(): void labels _Bar {}\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectSuccessfulCompilation(t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const Torque_UsingUnderScorePrefixLabelSilencesWarning_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_UsingUnderScorePrefixLabelSilencesWarning_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_Torque_UsingUnderScorePrefixLabelSilencesWarning_Test_test_info_() {
    *Torque_UsingUnderScorePrefixLabelSilencesWarning_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_dc0a_3dc0a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UsingUnderScorePrefixLabelSilencesWarning".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    516,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                516,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                516,
            ),
            __Cr_unique_ptr_dc0a_3dc0a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_UsingUnderScorePrefixLabelSilencesWarning_Test>>(
                    TestFactoryImpl::<Torque_UsingUnderScorePrefixLabelSilencesWarning_Test>::internal_new_21748(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_UsingUnderScorePrefixLabelSilencesWarning_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_NoUnusedWarningForImplicitArguments_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_NoUnusedWarningForImplicitArguments_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_NoUnusedWarningForImplicitArguments_Test),
    pub delete: unsafe fn(*mut Torque_NoUnusedWarningForImplicitArguments_Test),
    pub SetUp: unsafe fn(*mut Torque_NoUnusedWarningForImplicitArguments_Test),
    pub TearDown: unsafe fn(*mut Torque_NoUnusedWarningForImplicitArguments_Test),
    pub TestBody: unsafe fn(*mut Torque_NoUnusedWarningForImplicitArguments_Test),
    pub Setup:
        unsafe fn(*mut Torque_NoUnusedWarningForImplicitArguments_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_NoUnusedWarningForImplicitArguments_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_NoUnusedWarningForImplicitArguments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_NoUnusedWarningForImplicitArguments_Test_vtable {
        destroy: Torque_NoUnusedWarningForImplicitArguments_Test::dtor,
        delete: |p0| unsafe {
            Torque_NoUnusedWarningForImplicitArguments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_NoUnusedWarningForImplicitArguments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_NoUnusedWarningForImplicitArguments_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"\n    @export macro Foo(implicit c: Context, r: JSReceiver)(): void {}\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectSuccessfulCompilation(t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const Torque_NoUnusedWarningForImplicitArguments_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_NoUnusedWarningForImplicitArguments_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_NoUnusedWarningForImplicitArguments_Test_test_info_() {
    *Torque_NoUnusedWarningForImplicitArguments_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bed0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoUnusedWarningForImplicitArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    522,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                522,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                522,
            ),
            unique_ptr_bed0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_NoUnusedWarningForImplicitArguments_Test>>(
                    TestFactoryImpl::<Torque_NoUnusedWarningForImplicitArguments_Test>::internal_new_41e2b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_NoUnusedWarningForImplicitArguments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test),
    pub delete: unsafe fn(*mut Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test),
    pub SetUp: unsafe fn(*mut Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test),
    pub TearDown: unsafe fn(*mut Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test),
    pub TestBody: unsafe fn(*mut Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test),
    pub Setup: unsafe fn(
        *mut Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test_vtable {
        destroy: Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test::dtor,
        delete: |p0| unsafe {
            Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"\n    @export macro Foo(x: bool): void {\n      dcheck(x);\n    }\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectSuccessfulCompilation(t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test_test_info_() {
    *Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e9fd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoUnusedWarningForVariablesOnlyUsedInDchecks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    528,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                528,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                528,
            ),
            unique_ptr_e9fd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test>>(
                    TestFactoryImpl::<Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test>::internal_new_7ec86(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_NoUnusedWarningForVariablesOnlyUsedInDchecks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

// TODO(almuthanna): This test was skipped because it causes a crash when it is
// ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_ImportNonExistentFile_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_ImportNonExistentFile_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_ImportNonExistentFile_Test),
    pub delete: unsafe fn(*mut Torque_ImportNonExistentFile_Test),
    pub SetUp: unsafe fn(*mut Torque_ImportNonExistentFile_Test),
    pub TearDown: unsafe fn(*mut Torque_ImportNonExistentFile_Test),
    pub TestBody: unsafe fn(*mut Torque_ImportNonExistentFile_Test),
    pub Setup: unsafe fn(*mut Torque_ImportNonExistentFile_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_ImportNonExistentFile_Test_VTABLE: rt::Const<
    (rt::VTable<Torque_ImportNonExistentFile_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_ImportNonExistentFile_Test_vtable {
        destroy: Torque_ImportNonExistentFile_Test::dtor,
        delete: |p0| unsafe {
            Torque_ImportNonExistentFile_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_ImportNonExistentFile_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_ImportNonExistentFile_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"import \"foo/bar.tq\"".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_1.live(), {
                HasSubstr::<29>(t_2.p(), rt::literal(b"File 'foo/bar.tq' not found.\0"));
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_ImportNonExistentFile_Test_VTABLE.0.0.slots as *const rt::Table;
        // TODO(almuthanna): This test was skipped because it causes a crash when it is
        // ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }
}

pub static Torque_ImportNonExistentFile_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_ImportNonExistentFile_Test_test_info_() {
    *Torque_ImportNonExistentFile_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_83fb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImportNonExistentFile".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    540,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                540,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                540,
            ),
            unique_ptr_83fb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_ImportNonExistentFile_Test>>(TestFactoryImpl::<
                    Torque_ImportNonExistentFile_Test,
                >::internal_new_775fe(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_ImportNonExistentFile_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_LetShouldBeConstLintError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_LetShouldBeConstLintError_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_LetShouldBeConstLintError_Test),
    pub delete: unsafe fn(*mut Torque_LetShouldBeConstLintError_Test),
    pub SetUp: unsafe fn(*mut Torque_LetShouldBeConstLintError_Test),
    pub TearDown: unsafe fn(*mut Torque_LetShouldBeConstLintError_Test),
    pub TestBody: unsafe fn(*mut Torque_LetShouldBeConstLintError_Test),
    pub Setup: unsafe fn(*mut Torque_LetShouldBeConstLintError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_LetShouldBeConstLintError_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_LetShouldBeConstLintError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_LetShouldBeConstLintError_Test_vtable {
        destroy: Torque_LetShouldBeConstLintError_Test::dtor,
        delete: |p0| unsafe {
            Torque_LetShouldBeConstLintError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_LetShouldBeConstLintError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_LetShouldBeConstLintError_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"\n    @export macro Foo(y: Smi): Smi {\n      let x: Smi = y;\n      return x;\n    }".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_1.live(), {
                HasSubstr::<35>(t_2.p(), rt::literal(b"Variable 'x' is never assigned to.\0"));
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_LetShouldBeConstLintError_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_LetShouldBeConstLintError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_LetShouldBeConstLintError_Test_test_info_() {
    *Torque_LetShouldBeConstLintError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ec38);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LetShouldBeConstLintError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    546,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                546,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                546,
            ),
            unique_ptr_ec38::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<Torque_LetShouldBeConstLintError_Test>>(TestFactoryImpl::<
                        Torque_LetShouldBeConstLintError_Test,
                    >::internal_new_65e45(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_LetShouldBeConstLintError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_LetShouldBeConstIsSkippedForStructs_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_LetShouldBeConstIsSkippedForStructs_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_LetShouldBeConstIsSkippedForStructs_Test),
    pub delete: unsafe fn(*mut Torque_LetShouldBeConstIsSkippedForStructs_Test),
    pub SetUp: unsafe fn(*mut Torque_LetShouldBeConstIsSkippedForStructs_Test),
    pub TearDown: unsafe fn(*mut Torque_LetShouldBeConstIsSkippedForStructs_Test),
    pub TestBody: unsafe fn(*mut Torque_LetShouldBeConstIsSkippedForStructs_Test),
    pub Setup:
        unsafe fn(*mut Torque_LetShouldBeConstIsSkippedForStructs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_LetShouldBeConstIsSkippedForStructs_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_LetShouldBeConstIsSkippedForStructs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_LetShouldBeConstIsSkippedForStructs_Test_vtable {
        destroy: Torque_LetShouldBeConstIsSkippedForStructs_Test::dtor,
        delete: |p0| unsafe {
            Torque_LetShouldBeConstIsSkippedForStructs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_LetShouldBeConstIsSkippedForStructs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_LetShouldBeConstIsSkippedForStructs_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"\n    struct Foo{ a: Smi; }\n    @export macro Bar(x: Smi): Foo {\n      let foo = Foo{a: x};\n      return foo;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const Torque_LetShouldBeConstIsSkippedForStructs_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_LetShouldBeConstIsSkippedForStructs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_LetShouldBeConstIsSkippedForStructs_Test_test_info_() {
    *Torque_LetShouldBeConstIsSkippedForStructs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ccc7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LetShouldBeConstIsSkippedForStructs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    555,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                555,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                555,
            ),
            unique_ptr_ccc7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_LetShouldBeConstIsSkippedForStructs_Test>>(
                    TestFactoryImpl::<Torque_LetShouldBeConstIsSkippedForStructs_Test>::internal_new_c94a3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_LetShouldBeConstIsSkippedForStructs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

// TODO(almuthanna): These tests were skipped because they cause a crash when
// they are ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_GenericAbstractType_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_GenericAbstractType_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_GenericAbstractType_Test),
    pub delete: unsafe fn(*mut Torque_GenericAbstractType_Test),
    pub SetUp: unsafe fn(*mut Torque_GenericAbstractType_Test),
    pub TearDown: unsafe fn(*mut Torque_GenericAbstractType_Test),
    pub TestBody: unsafe fn(*mut Torque_GenericAbstractType_Test),
    pub Setup: unsafe fn(*mut Torque_GenericAbstractType_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_GenericAbstractType_Test_VTABLE: rt::Const<(rt::VTable<Torque_GenericAbstractType_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Torque_GenericAbstractType_Test_vtable {
            destroy: Torque_GenericAbstractType_Test::dtor,
            delete: |p0| unsafe {
                Torque_GenericAbstractType_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Torque_GenericAbstractType_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Torque_GenericAbstractType_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"\n    type Foo<T: type> extends HeapObject;\n    extern macro F1(HeapObject): void;\n    macro F2<T: type>(x: Foo<T>): void {\n      F1(x);\n    }\n    @export\n    macro F3(a: Foo<Smi>, b: Foo<HeapObject>): void {\n      F2(a);\n      F2(b);\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"\n    type Foo<T: type> extends HeapObject;\n    macro F1<T: type>(x: Foo<T>): void {}\n    @export\n    macro F2(a: Foo<Smi>): void {\n      F1<HeapObject>(a);\n    }".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_2.live(), {
                HasSubstr::<30>(t_3.p(), rt::literal(b"cannot find suitable callable\0"));
                t_3.live()
            });
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_4.p(), c"\n    type Foo<T: type> extends HeapObject;\n    extern macro F1(Foo<HeapObject>): void;\n    @export\n    macro F2(a: Foo<Smi>): void {\n      F1(a);\n    }".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_4.live(), {
                HasSubstr::<30>(t_5.p(), rt::literal(b"cannot find suitable callable\0"));
                t_5.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_GenericAbstractType_Test_VTABLE.0.0.slots as *const rt::Table;
        // TODO(almuthanna): These tests were skipped because they cause a crash when
        // they are ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }
}

pub static Torque_GenericAbstractType_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_GenericAbstractType_Test_test_info_() {
    *Torque_GenericAbstractType_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6cbb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GenericAbstractType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    569,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                569,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                569,
            ),
            unique_ptr_6cbb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_GenericAbstractType_Test>>(TestFactoryImpl::<
                    Torque_GenericAbstractType_Test,
                >::internal_new_45bf6(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_GenericAbstractType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_SpecializationRequesters_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_SpecializationRequesters_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_SpecializationRequesters_Test),
    pub delete: unsafe fn(*mut Torque_SpecializationRequesters_Test),
    pub SetUp: unsafe fn(*mut Torque_SpecializationRequesters_Test),
    pub TearDown: unsafe fn(*mut Torque_SpecializationRequesters_Test),
    pub TestBody: unsafe fn(*mut Torque_SpecializationRequesters_Test),
    pub Setup: unsafe fn(*mut Torque_SpecializationRequesters_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_SpecializationRequesters_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_SpecializationRequesters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_SpecializationRequesters_Test_vtable {
        destroy: Torque_SpecializationRequesters_Test::dtor,
        delete: |p0| unsafe {
            Torque_SpecializationRequesters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_SpecializationRequesters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_SpecializationRequesters_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_3, [pair_3bd7; 3]);
            rt::temp!(t_2, vector_542c);
            <basic_string<i8>>::ctor_0(t_1.p(), c"\n    macro A<T: type extends HeapObject>(): void {}\n    macro B<T: type>(): void {\n      A<T>();\n    }\n    macro C<T: type>(): void {\n      B<T>();\n    }\n    macro D(): void {\n      C<Smi>();\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string(t_1.live(), {
                vector_542c::ctor_initializer_list_7ed4(
                    t_2.p(),
                    initializer_list::<pair_3bd7> {
                        __begin_: {
                            let a_4 = t_3.p() as *mut pair_3bd7;
                            <basic_string<i8>>::ctor_0(
                                t_5.p(),
                                c"cannot find suitable callable".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            SubstrTester(a_4, t_5.live(), 4, 7);
                            SubstrTester(
                                a_4.add(1),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_6.p(),
                                        c"Note: in specialization B<Smi> requested here".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_6.live()
                                },
                                7,
                                7,
                            );
                            SubstrTester(
                                a_4.add(2),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_7.p(),
                                        c"Note: in specialization C<Smi> requested here".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_7.live()
                                },
                                10,
                                7,
                            );
                            t_3.live()
                        } as *const pair_3bd7,
                        __size_: 3,
                    },
                );
                t_2.live()
            });
        }
        {
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_12, basic_string<i8>);
            rt::temp!(t_13, basic_string<i8>);
            rt::temp!(t_14, basic_string<i8>);
            rt::temp!(t_10, [pair_3bd7; 3]);
            rt::temp!(t_9, vector_542c);
            <basic_string<i8>>::ctor_0(t_8.p(), c"\n    extern macro RetVal(): Object;\n    builtin A<T: type extends HeapObject>(implicit context: Context)(): Object {\n      return RetVal();\n    }\n    builtin B<T: type>(implicit context: Context)(): Object {\n      return A<T>();\n    }\n    builtin C<T: type>(implicit context: Context)(): Object {\n      return B<T>();\n    }\n    builtin D(implicit context: Context)(): Object {\n      return C<Smi>();\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string(t_8.live(), {
                vector_542c::ctor_initializer_list_7ed4(
                    t_9.p(),
                    initializer_list::<pair_3bd7> {
                        __begin_: {
                            let a_11 = t_10.p() as *mut pair_3bd7;
                            <basic_string<i8>>::ctor_0(
                                t_12.p(),
                                c"cannot find suitable callable".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            SubstrTester(a_11, t_12.live(), 7, 14);
                            SubstrTester(
                                a_11.add(1),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_13.p(),
                                        c"Note: in specialization B<Smi> requested here".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_13.live()
                                },
                                10,
                                14,
                            );
                            SubstrTester(
                                a_11.add(2),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_14.p(),
                                        c"Note: in specialization C<Smi> requested here".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_14.live()
                                },
                                13,
                                14,
                            );
                            t_10.live()
                        } as *const pair_3bd7,
                        __size_: 3,
                    },
                );
                t_9.live()
            });
        }
        {
            rt::temp!(t_15, basic_string<i8>);
            rt::temp!(t_19, basic_string<i8>);
            rt::temp!(t_20, basic_string<i8>);
            rt::temp!(t_21, basic_string<i8>);
            rt::temp!(t_17, [pair_3bd7; 3]);
            rt::temp!(t_16, vector_542c);
            <basic_string<i8>>::ctor_0(t_15.p(), c"\n    struct A<T: type extends HeapObject> {}\n    struct B<T: type> {\n      a: A<T>;\n    }\n    struct C<T: type> {\n      b: B<T>;\n    }\n    struct D {\n      c: C<Smi>;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string(t_15.live(), {
                vector_542c::ctor_initializer_list_7ed4(
                    t_16.p(),
                    initializer_list::<pair_3bd7> {
                        __begin_: {
                            let a_18 = t_17.p() as *mut pair_3bd7;
                            <basic_string<i8>>::ctor_0(
                                t_19.p(),
                                c"Could not instantiate generic".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            SubstrTester(a_18, t_19.live(), 4, 10);
                            SubstrTester(
                                a_18.add(1),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_20.p(),
                                        c"Note: in specialization B<Smi> requested here".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_20.live()
                                },
                                7,
                                10,
                            );
                            SubstrTester(
                                a_18.add(2),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_21.p(),
                                        c"Note: in specialization C<Smi> requested here".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_21.live()
                                },
                                10,
                                10,
                            );
                            t_17.live()
                        } as *const pair_3bd7,
                        __size_: 3,
                    },
                );
                t_16.live()
            });
        }
        {
            rt::temp!(t_22, basic_string<i8>);
            rt::temp!(t_26, basic_string<i8>);
            rt::temp!(t_27, basic_string<i8>);
            rt::temp!(t_28, basic_string<i8>);
            rt::temp!(t_24, [pair_3bd7; 3]);
            rt::temp!(t_23, vector_542c);
            <basic_string<i8>>::ctor_0(t_22.p(), c"\n    macro A<T: type extends HeapObject>(): void {}\n    macro B<T: type>(): void {\n      A<T>();\n    }\n    struct C<T: type> {\n      macro Method(): void {\n        B<T>();\n      }\n    }\n    macro D(_b: C<Smi>): void {}\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string(t_22.live(), {
                vector_542c::ctor_initializer_list_7ed4(
                    t_23.p(),
                    initializer_list::<pair_3bd7> {
                        __begin_: {
                            let a_25 = t_24.p() as *mut pair_3bd7;
                            <basic_string<i8>>::ctor_0(
                                t_26.p(),
                                c"cannot find suitable callable".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            SubstrTester(a_25, t_26.live(), 4, 7);
                            SubstrTester(
                                a_25.add(1),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_27.p(),
                                        c"Note: in specialization B<Smi> requested here".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_27.live()
                                },
                                8,
                                9,
                            );
                            SubstrTester(
                                a_25.add(2),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_28.p(),
                                        c"Note: in specialization C<Smi> requested here".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_28.live()
                                },
                                11,
                                5,
                            );
                            t_24.live()
                        } as *const pair_3bd7,
                        __size_: 3,
                    },
                );
                t_23.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_SpecializationRequesters_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_SpecializationRequesters_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_SpecializationRequesters_Test_test_info_() {
    *Torque_SpecializationRequesters_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f3e2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpecializationRequesters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    602,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                602,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                602,
            ),
            unique_ptr_f3e2::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<Torque_SpecializationRequesters_Test>>(TestFactoryImpl::<
                        Torque_SpecializationRequesters_Test,
                    >::internal_new_1fdf6(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_SpecializationRequesters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_Enums_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_Enums_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_Enums_Test),
    pub delete: unsafe fn(*mut Torque_Enums_Test),
    pub SetUp: unsafe fn(*mut Torque_Enums_Test),
    pub TearDown: unsafe fn(*mut Torque_Enums_Test),
    pub TestBody: unsafe fn(*mut Torque_Enums_Test),
    pub Setup: unsafe fn(*mut Torque_Enums_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_Enums_Test_VTABLE: rt::Const<(rt::VTable<Torque_Enums_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Torque_Enums_Test_vtable {
            destroy: Torque_Enums_Test::dtor,
            delete: |p0| unsafe {
                Torque_Enums_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Torque_Enums_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Torque_Enums_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"\n    extern enum MyEnum {\n      kValue0,\n      kValue1,\n      @sameEnumValueAs(kValue0) kValue2,\n      kValue3\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(
                t_2.p(),
                c"\n    extern enum MyEmptyEnum {\n    }\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_2.live(), {
                HasSubstr::<21>(t_3.p(), rt::literal(b"unexpected token \"}\"\0"));
                t_3.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_Enums_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_Enums_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_Enums_Test_test_info_() {
    *Torque_Enums_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f21c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Enums".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    684,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                684,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                684,
            ),
            unique_ptr_f21c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_Enums_Test>>(
                    TestFactoryImpl::<Torque_Enums_Test>::internal_new_eae4e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_Enums_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_EnumInTypeswitch_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_EnumInTypeswitch_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_EnumInTypeswitch_Test),
    pub delete: unsafe fn(*mut Torque_EnumInTypeswitch_Test),
    pub SetUp: unsafe fn(*mut Torque_EnumInTypeswitch_Test),
    pub TearDown: unsafe fn(*mut Torque_EnumInTypeswitch_Test),
    pub TestBody: unsafe fn(*mut Torque_EnumInTypeswitch_Test),
    pub Setup: unsafe fn(*mut Torque_EnumInTypeswitch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_EnumInTypeswitch_Test_VTABLE: rt::Const<(rt::VTable<Torque_EnumInTypeswitch_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Torque_EnumInTypeswitch_Test_vtable {
            destroy: Torque_EnumInTypeswitch_Test::dtor,
            delete: |p0| unsafe {
                Torque_EnumInTypeswitch_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Torque_EnumInTypeswitch_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Torque_EnumInTypeswitch_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"\n    extern enum MyEnum extends Smi {\n      kA,\n      kB,\n      kC\n    }\n\n    @export\n    macro Test(implicit context: Context)(v : MyEnum): Smi {\n      typeswitch(v) {\n        case (MyEnum::kA | MyEnum::kB): {\n          return 1;\n        }\n        case (MyEnum::kC): {\n          return 2;\n        }\n      }\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"\n    extern enum MyEnum extends Smi {\n      kA,\n      kB,\n      kC,\n      ...\n    }\n\n    @export\n    macro Test(implicit context: Context)(v : MyEnum): Smi {\n      typeswitch(v) {\n         case (MyEnum::kC): {\n          return 2;\n        }\n        case (MyEnum::kA | MyEnum::kB): {\n          return 1;\n        }\n       case (MyEnum): {\n          return 0;\n        }\n      }\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_2.live());
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_3.p(), c"\n  extern enum MyEnum extends Smi {\n    kA,\n    kB,\n    kC,\n    ...\n  }\n\n  @export\n  macro Test(implicit context: Context)(b: bool): Smi {\n    return b ? MyEnum::kB : MyEnum::kA;\n  }\n".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_3.live());
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_EnumInTypeswitch_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_EnumInTypeswitch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_EnumInTypeswitch_Test_test_info_() {
    *Torque_EnumInTypeswitch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7afc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EnumInTypeswitch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    701,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                701,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                701,
            ),
            unique_ptr_7afc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_EnumInTypeswitch_Test>>(TestFactoryImpl::<
                    Torque_EnumInTypeswitch_Test,
                >::internal_new_7567e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_EnumInTypeswitch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_EnumTypeAnnotations_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_EnumTypeAnnotations_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_EnumTypeAnnotations_Test),
    pub delete: unsafe fn(*mut Torque_EnumTypeAnnotations_Test),
    pub SetUp: unsafe fn(*mut Torque_EnumTypeAnnotations_Test),
    pub TearDown: unsafe fn(*mut Torque_EnumTypeAnnotations_Test),
    pub TestBody: unsafe fn(*mut Torque_EnumTypeAnnotations_Test),
    pub Setup: unsafe fn(*mut Torque_EnumTypeAnnotations_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_EnumTypeAnnotations_Test_VTABLE: rt::Const<(rt::VTable<Torque_EnumTypeAnnotations_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Torque_EnumTypeAnnotations_Test_vtable {
            destroy: Torque_EnumTypeAnnotations_Test::dtor,
            delete: |p0| unsafe {
                Torque_EnumTypeAnnotations_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Torque_EnumTypeAnnotations_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Torque_EnumTypeAnnotations_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"\n    type Type1 extends intptr;\n    type Type2 extends intptr;\n    extern enum MyEnum extends intptr {\n      kValue1: Type1,\n      kValue2: Type2,\n      kValue3\n    }\n    @export macro Foo(): void {\n      const _a: Type1 = MyEnum::kValue1;\n      const _b: Type2 = MyEnum::kValue2;\n      const _c: intptr = MyEnum::kValue3;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_EnumTypeAnnotations_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_EnumTypeAnnotations_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_EnumTypeAnnotations_Test_test_info_() {
    *Torque_EnumTypeAnnotations_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2622);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EnumTypeAnnotations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    761,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                761,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                761,
            ),
            unique_ptr_2622::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_EnumTypeAnnotations_Test>>(TestFactoryImpl::<
                    Torque_EnumTypeAnnotations_Test,
                >::internal_new_57c28(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_EnumTypeAnnotations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_ConstClassFields_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_ConstClassFields_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_ConstClassFields_Test),
    pub delete: unsafe fn(*mut Torque_ConstClassFields_Test),
    pub SetUp: unsafe fn(*mut Torque_ConstClassFields_Test),
    pub TearDown: unsafe fn(*mut Torque_ConstClassFields_Test),
    pub TestBody: unsafe fn(*mut Torque_ConstClassFields_Test),
    pub Setup: unsafe fn(*mut Torque_ConstClassFields_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_ConstClassFields_Test_VTABLE: rt::Const<(rt::VTable<Torque_ConstClassFields_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Torque_ConstClassFields_Test_vtable {
            destroy: Torque_ConstClassFields_Test::dtor,
            delete: |p0| unsafe {
                Torque_ConstClassFields_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Torque_ConstClassFields_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Torque_ConstClassFields_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"\n    class Foo extends HeapObject {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      const _x: int32 = o.x;\n      o.y = n;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"\n    class Foo extends HeapObject {\n      const x: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      o.x = n;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_2.live(), {
                HasSubstr::<29>(t_3.p(), rt::literal(b"cannot assign to const value\0"));
                t_3.live()
            });
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_4.p(), c"\n    class Foo extends HeapObject {\n      s: Bar;\n    }\n    struct Bar {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      const _x: int32 = o.s.x;\n      // Assigning a struct as a value is OK, even when the struct contains\n      // const fields.\n      o.s = Bar{x: n, y: n};\n      o.s.y = n;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_4.live());
        }
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_5.p(), c"\n    class Foo extends HeapObject {\n      const s: Bar;\n    }\n    struct Bar {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      o.s.y = n;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_5.live(), {
                HasSubstr::<29>(t_6.p(), rt::literal(b"cannot assign to const value\0"));
                t_6.live()
            });
        }
        {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_7.p(), c"\n    class Foo extends HeapObject {\n      s: Bar;\n    }\n    struct Bar {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      o.s.x = n;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_7.live(), {
                HasSubstr::<29>(t_8.p(), rt::literal(b"cannot assign to const value\0"));
                t_8.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_ConstClassFields_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_ConstClassFields_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_ConstClassFields_Test_test_info_() {
    *Torque_ConstClassFields_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a2da);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstClassFields".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    778,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                778,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                778,
            ),
            unique_ptr_a2da::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_ConstClassFields_Test>>(TestFactoryImpl::<
                    Torque_ConstClassFields_Test,
                >::internal_new_9dc2f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_ConstClassFields_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_References_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_References_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_References_Test),
    pub delete: unsafe fn(*mut Torque_References_Test),
    pub SetUp: unsafe fn(*mut Torque_References_Test),
    pub TearDown: unsafe fn(*mut Torque_References_Test),
    pub TestBody: unsafe fn(*mut Torque_References_Test),
    pub Setup: unsafe fn(*mut Torque_References_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_References_Test_VTABLE: rt::Const<(rt::VTable<Torque_References_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Torque_References_Test_vtable {
            destroy: Torque_References_Test::dtor,
            delete: |p0| unsafe {
                Torque_References_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Torque_References_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Torque_References_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"\n    class Foo extends HeapObject {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      const constRefX: const &int32 = &o.x;\n      const refY: &int32 = &o.y;\n      const constRefY: const &int32 = refY;\n      const _x: int32 = *constRefX;\n      const _y1: int32 = *refY;\n      const _y2: int32 = *constRefY;\n      *refY = n;\n      let r: const &int32 = constRefX;\n      r = constRefY;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"\n    class Foo extends HeapObject {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo): void {\n      const _refX: &int32 = &o.x;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_2.live(), {
                HasSubstr::<69>(
                    t_3.p(),
                    rt::literal(b"cannot use expression of type const &int32 as a value of type &int32\0"),
                );
                t_3.live()
            });
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_4.p(), c"\n    class Foo extends HeapObject {\n      const x: int32;\n      y: int32;\n    }\n\n    @export\n    macro Test(implicit context: Context)(o: Foo, n: int32): void {\n      const constRefX: const &int32 = &o.x;\n      *constRefX = n;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_4.live(), {
                HasSubstr::<29>(t_5.p(), rt::literal(b"cannot assign to const value\0"));
                t_5.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_References_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_References_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_References_Test_test_info_() {
    *Torque_References_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0306);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"References".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    856,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                856,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                856,
            ),
            unique_ptr_0306::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_References_Test>>(TestFactoryImpl::<
                    Torque_References_Test,
                >::internal_new_ed8a8(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_References_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_CatchFirstHandler_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_CatchFirstHandler_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_CatchFirstHandler_Test),
    pub delete: unsafe fn(*mut Torque_CatchFirstHandler_Test),
    pub SetUp: unsafe fn(*mut Torque_CatchFirstHandler_Test),
    pub TearDown: unsafe fn(*mut Torque_CatchFirstHandler_Test),
    pub TestBody: unsafe fn(*mut Torque_CatchFirstHandler_Test),
    pub Setup: unsafe fn(*mut Torque_CatchFirstHandler_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_CatchFirstHandler_Test_VTABLE: rt::Const<(rt::VTable<Torque_CatchFirstHandler_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Torque_CatchFirstHandler_Test_vtable {
            destroy: Torque_CatchFirstHandler_Test::dtor,
            delete: |p0| unsafe {
                Torque_CatchFirstHandler_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Torque_CatchFirstHandler_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Torque_CatchFirstHandler_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"\n    @export\n    macro Test(): void {\n      try {\n      } label Foo {\n      } catch (_e, _m) {}\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_1.live(), {
                HasSubstr::<63>(
                    t_2.p(),
                    rt::literal(b"catch handler always has to be first, before any label handler\0"),
                );
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_CatchFirstHandler_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_CatchFirstHandler_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_CatchFirstHandler_Test_test_info_() {
    *Torque_CatchFirstHandler_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fe84_5fe84);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CatchFirstHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    906,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                906,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                906,
            ),
            __Cr_unique_ptr_fe84_5fe84::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_CatchFirstHandler_Test>>(TestFactoryImpl::<
                    Torque_CatchFirstHandler_Test,
                >::internal_new_0ed2b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_CatchFirstHandler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_OverlappingBitFieldInitializers_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_OverlappingBitFieldInitializers_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_OverlappingBitFieldInitializers_Test),
    pub delete: unsafe fn(*mut Torque_OverlappingBitFieldInitializers_Test),
    pub SetUp: unsafe fn(*mut Torque_OverlappingBitFieldInitializers_Test),
    pub TearDown: unsafe fn(*mut Torque_OverlappingBitFieldInitializers_Test),
    pub TestBody: unsafe fn(*mut Torque_OverlappingBitFieldInitializers_Test),
    pub Setup: unsafe fn(*mut Torque_OverlappingBitFieldInitializers_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_OverlappingBitFieldInitializers_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_OverlappingBitFieldInitializers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_OverlappingBitFieldInitializers_Test_vtable {
        destroy: Torque_OverlappingBitFieldInitializers_Test::dtor,
        delete: |p0| unsafe {
            Torque_OverlappingBitFieldInitializers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_OverlappingBitFieldInitializers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_OverlappingBitFieldInitializers_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(source, basic_string<i8>);
        <basic_string<i8>>::ctor_0(source, c"\n    extern macro Unsigned(int32): uint32;\n    bitfield struct S extends uint32 {\n      a: uint32: 3 bit;\n      b: uint32: 3 bit at 2;\n    }\n    @export\n    macro Test(a: uint32, b: uint32): S {\n      return S{a: a, b: b};\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
        let _source = rt::guard(source);
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), source);
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_1.live(), {
                HasSubstr::<36>(t_2.p(), rt::literal(b"Overlapping bitfield initializer: b\0"));
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_OverlappingBitFieldInitializers_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_OverlappingBitFieldInitializers_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_OverlappingBitFieldInitializers_Test_test_info_() {
    *Torque_OverlappingBitFieldInitializers_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a4d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OverlappingBitFieldInitializers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    920,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                920,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                920,
            ),
            unique_ptr_3a4d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_OverlappingBitFieldInitializers_Test>>(
                    TestFactoryImpl::<Torque_OverlappingBitFieldInitializers_Test>::internal_new_fd059(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_OverlappingBitFieldInitializers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_BitFieldLogicalAnd_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_BitFieldLogicalAnd_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_BitFieldLogicalAnd_Test),
    pub delete: unsafe fn(*mut Torque_BitFieldLogicalAnd_Test),
    pub SetUp: unsafe fn(*mut Torque_BitFieldLogicalAnd_Test),
    pub TearDown: unsafe fn(*mut Torque_BitFieldLogicalAnd_Test),
    pub TestBody: unsafe fn(*mut Torque_BitFieldLogicalAnd_Test),
    pub Setup: unsafe fn(*mut Torque_BitFieldLogicalAnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_BitFieldLogicalAnd_Test_VTABLE: rt::Const<(rt::VTable<Torque_BitFieldLogicalAnd_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Torque_BitFieldLogicalAnd_Test_vtable {
            destroy: Torque_BitFieldLogicalAnd_Test::dtor,
            delete: |p0| unsafe {
                Torque_BitFieldLogicalAnd_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Torque_BitFieldLogicalAnd_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Torque_BitFieldLogicalAnd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(prelude, basic_string<i8>);
        <basic_string<i8>>::ctor_0(prelude, c"\n    bitfield struct S extends uint32 {\n      a: bool: 1 bit;\n      b: bool: 1 bit;\n      c: int32: 5 bit;\n    }\n    macro Test(s: S): bool { return\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
        let _prelude = rt::guard(prelude);
        rt::local!(postlude, basic_string<i8>);
        <basic_string<i8>>::ctor_0(postlude, c";}".as_ptr(), rt::zeroed!(allocator<i8>));
        let _postlude = rt::guard(postlude);
        rt::local!(message, basic_string<i8>);
        <basic_string<i8>>::ctor_0(message, c"use & rather than &&".as_ptr(), rt::zeroed!(allocator<i8>));
        let _message = rt::guard(message);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, PolymorphicMatcher<HasSubstrMatcher_string>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                        t_2.p(),
                        prelude,
                        c"s.a && s.b".as_ptr(),
                    );
                    t_2.live()
                },
                postlude,
            );
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_1.live(), {
                HasSubstr_string(t_3.p(), message);
                t_3.live()
            });
        }
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_6, PolymorphicMatcher<HasSubstrMatcher_string>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_4.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                        t_5.p(),
                        prelude,
                        c"s.a && !s.b".as_ptr(),
                    );
                    t_5.live()
                },
                postlude,
            );
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_4.live(), {
                HasSubstr_string(t_6.p(), message);
                t_6.live()
            });
        }
        {
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_9, PolymorphicMatcher<HasSubstrMatcher_string>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_7.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                        t_8.p(),
                        prelude,
                        c"!s.b && s.c == 34".as_ptr(),
                    );
                    t_8.live()
                },
                postlude,
            );
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_7.live(), {
                HasSubstr_string(t_9.p(), message);
                t_9.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_BitFieldLogicalAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_BitFieldLogicalAnd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_BitFieldLogicalAnd_Test_test_info_() {
    *Torque_BitFieldLogicalAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3343);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BitFieldLogicalAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    936,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                936,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                936,
            ),
            unique_ptr_3343::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_BitFieldLogicalAnd_Test>>(TestFactoryImpl::<
                    Torque_BitFieldLogicalAnd_Test,
                >::internal_new_2957e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_BitFieldLogicalAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_FieldAccessOnNonClassType_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_FieldAccessOnNonClassType_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_FieldAccessOnNonClassType_Test),
    pub delete: unsafe fn(*mut Torque_FieldAccessOnNonClassType_Test),
    pub SetUp: unsafe fn(*mut Torque_FieldAccessOnNonClassType_Test),
    pub TearDown: unsafe fn(*mut Torque_FieldAccessOnNonClassType_Test),
    pub TestBody: unsafe fn(*mut Torque_FieldAccessOnNonClassType_Test),
    pub Setup: unsafe fn(*mut Torque_FieldAccessOnNonClassType_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_FieldAccessOnNonClassType_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_FieldAccessOnNonClassType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_FieldAccessOnNonClassType_Test_vtable {
        destroy: Torque_FieldAccessOnNonClassType_Test::dtor,
        delete: |p0| unsafe {
            Torque_FieldAccessOnNonClassType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_FieldAccessOnNonClassType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_FieldAccessOnNonClassType_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"\n    @export\n    macro Test(x: Number): Map {\n      return x.map;\n    }\n  ".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_1.live(), {
                HasSubstr::<4>(t_2.p(), rt::literal(b"map\0"));
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_FieldAccessOnNonClassType_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_FieldAccessOnNonClassType_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_FieldAccessOnNonClassType_Test_test_info_() {
    *Torque_FieldAccessOnNonClassType_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8dd9_b8dd9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FieldAccessOnNonClassType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    955,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                955,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                955,
            ),
            __Cr_unique_ptr_8dd9_b8dd9::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<Torque_FieldAccessOnNonClassType_Test>>(TestFactoryImpl::<
                        Torque_FieldAccessOnNonClassType_Test,
                    >::internal_new_141cb(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_FieldAccessOnNonClassType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_UnusedImplicit_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_UnusedImplicit_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_UnusedImplicit_Test),
    pub delete: unsafe fn(*mut Torque_UnusedImplicit_Test),
    pub SetUp: unsafe fn(*mut Torque_UnusedImplicit_Test),
    pub TearDown: unsafe fn(*mut Torque_UnusedImplicit_Test),
    pub TestBody: unsafe fn(*mut Torque_UnusedImplicit_Test),
    pub Setup: unsafe fn(*mut Torque_UnusedImplicit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_UnusedImplicit_Test_VTABLE: rt::Const<(rt::VTable<Torque_UnusedImplicit_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Torque_UnusedImplicit_Test_vtable {
            destroy: Torque_UnusedImplicit_Test::dtor,
            delete: |p0| unsafe {
                Torque_UnusedImplicit_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Torque_UnusedImplicit_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Torque_UnusedImplicit_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"\n    @export\n    macro Test1(implicit c: Smi)(a: Object): Object { return a; }\n    @export\n    macro Test2(b: Object): void { Test1(b);  }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"\n    macro Test1(implicit c: Smi)(_a: Object): Smi { return c; }\n    @export\n    macro Test2(b: Smi): void { Test1(b);  }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_2.live(), {
                HasSubstr::<99>(t_3.p(), rt::literal(b"undefined expression of type Smi: the implicit parameter 'c' is not defined when invoking Test1 at\0"));
                t_3.live()
            });
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_4.p(), c"\n    extern macro Test3(implicit c: Smi)(Object): Smi;\n    @export\n    macro Test4(b: Smi): void { Test3(b);  }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_4.live(), {
                HasSubstr::<141>(t_5.p(), rt::literal(b"unititialized implicit parameters can only be passed to Torque-defined macros: the implicit parameter 'c' is not defined when invoking Test3\0"));
                t_5.live()
            });
        }
        {
            rt::temp!(t_6, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_6.p(), c"\n    macro Test7<T: type>(implicit c: Smi)(o: T): Smi;\n    Test7<Smi>(implicit c: Smi)(o: Smi): Smi { return o; }\n    @export\n    macro Test8(b: Smi): void { Test7(b); }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_6.live());
        }
        {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_7.p(), c"\n    macro Test6<T: type>(_o: T): T;\n    macro Test6<T: type>(implicit c: T)(_o: T): T {\n      return c;\n    }\n    macro Test7<T: type>(o: T): Smi;\n    Test7<Smi>(o: Smi): Smi { return Test6<Smi>(o); }\n    @export\n    macro Test8(b: Smi): void { Test7(b); }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_7.live(), {
                HasSubstr::<102>(t_8.p(), rt::literal(b"\nambiguous callable : \n  Test6(Smi)\ncandidates are:\n  Test6(Smi): Smi\n  Test6(implicit Smi)(Smi): Smi\0"));
                t_8.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_UnusedImplicit_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_UnusedImplicit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_UnusedImplicit_Test_test_info_() {
    *Torque_UnusedImplicit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8515);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnusedImplicit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    966,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                966,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                966,
            ),
            unique_ptr_8515::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_UnusedImplicit_Test>>(TestFactoryImpl::<
                    Torque_UnusedImplicit_Test,
                >::internal_new_55da8(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_UnusedImplicit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_ImplicitTemplateParameterInference_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_ImplicitTemplateParameterInference_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_ImplicitTemplateParameterInference_Test),
    pub delete: unsafe fn(*mut Torque_ImplicitTemplateParameterInference_Test),
    pub SetUp: unsafe fn(*mut Torque_ImplicitTemplateParameterInference_Test),
    pub TearDown: unsafe fn(*mut Torque_ImplicitTemplateParameterInference_Test),
    pub TestBody: unsafe fn(*mut Torque_ImplicitTemplateParameterInference_Test),
    pub Setup:
        unsafe fn(*mut Torque_ImplicitTemplateParameterInference_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_ImplicitTemplateParameterInference_Test_VTABLE: rt::Const<(
    rt::VTable<Torque_ImplicitTemplateParameterInference_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Torque_ImplicitTemplateParameterInference_Test_vtable {
        destroy: Torque_ImplicitTemplateParameterInference_Test::dtor,
        delete: |p0| unsafe {
            Torque_ImplicitTemplateParameterInference_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Torque_ImplicitTemplateParameterInference_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Torque_ImplicitTemplateParameterInference_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"\n    macro Foo(_x: Map): void {}\n    macro Foo(_x: Smi): void {}\n    macro GenericMacro<T: type>(implicit x: T)(): void {\n      Foo(x);\n    }\n    @export\n    macro Test1(implicit x: Smi)(): void { GenericMacro(); }\n    @export\n    macro Test2(implicit x: Map)(): void { GenericMacro();  }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"\n    // Wrap in namespace to avoid redeclaration error.\n    namespace foo {\n    macro Foo(implicit x: Map)(): void {}\n    }\n    macro Foo(implicit x: Smi)(): void {}\n    namespace foo{\n    @export\n    macro Test(implicit x: Smi)(): void { Foo(); }\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_2.live(), {
                HasSubstr::<19>(t_3.p(), rt::literal(b"ambiguous callable\0"));
                t_3.live()
            });
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_4.p(), c"\n    // Wrap in namespace to avoid redeclaration error.\n    namespace foo {\n    macro Foo(implicit x: Map)(): void {}\n    }\n    macro Foo(implicit x: Smi)(): void {}\n    namespace foo{\n    @export\n    macro Test(implicit x: Map)(): void { Foo(); }\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_4.live(), {
                HasSubstr::<19>(t_5.p(), rt::literal(b"ambiguous callable\0"));
                t_5.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const Torque_ImplicitTemplateParameterInference_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_ImplicitTemplateParameterInference_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_ImplicitTemplateParameterInference_Test_test_info_() {
    *Torque_ImplicitTemplateParameterInference_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d4a6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImplicitTemplateParameterInference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1015,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1015,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1015,
            ),
            unique_ptr_d4a6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_ImplicitTemplateParameterInference_Test>>(
                    TestFactoryImpl::<Torque_ImplicitTemplateParameterInference_Test>::internal_new_b6596(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_ImplicitTemplateParameterInference_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_BuiltinReturnsNever_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Torque_BuiltinReturnsNever_Test_vtable {
    pub destroy: unsafe fn(*mut Torque_BuiltinReturnsNever_Test),
    pub delete: unsafe fn(*mut Torque_BuiltinReturnsNever_Test),
    pub SetUp: unsafe fn(*mut Torque_BuiltinReturnsNever_Test),
    pub TearDown: unsafe fn(*mut Torque_BuiltinReturnsNever_Test),
    pub TestBody: unsafe fn(*mut Torque_BuiltinReturnsNever_Test),
    pub Setup: unsafe fn(*mut Torque_BuiltinReturnsNever_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Torque_BuiltinReturnsNever_Test_VTABLE: rt::Const<(rt::VTable<Torque_BuiltinReturnsNever_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Torque_BuiltinReturnsNever_Test_vtable {
            destroy: Torque_BuiltinReturnsNever_Test::dtor,
            delete: |p0| unsafe {
                Torque_BuiltinReturnsNever_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Torque_BuiltinReturnsNever_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Torque_BuiltinReturnsNever_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"builtin Never(): never {}".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_1.live(), {
                HasSubstr::<59>(t_2.p(), rt::literal(b"control reaches end of builtin, expected return of a value\0"));
                t_2.live()
            });
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(
                t_3.p(),
                c"builtin Never(): never { return 1; }".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_3.live(), {
                HasSubstr::<53>(t_4.p(), rt::literal(b"cannot return from a function with return type never\0"));
                t_4.live()
            });
        }
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, PolymorphicMatcher<HasSubstrMatcher_string>);
            <basic_string<i8>>::ctor_0(t_5.p(), c"\n    extern macro Throw(): never;\n    builtin Never(): never {\n      Throw();\n    }\n    builtin CallsNever(): Smi {\n      Never();\n      return 1;\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectFailingCompilation_HasSubstrMatcher_string_PolymorphicMatcher_HasSubstrMatcher_string(t_5.live(), {
                HasSubstr::<40>(t_6.p(), rt::literal(b"statement after non-returning statement\0"));
                t_6.live()
            });
        }
        {
            rt::temp!(t_7, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_7.p(),
                c"extern macro Throw(): never;builtin Never(): never { Throw(); }".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            ExpectSuccessfulCompilation(t_7.live());
        }
        {
            rt::temp!(t_8, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_8.p(), c"\n    extern macro Throw(): never;\n    builtin Never(implicit c: Context, a: int32)(): never {\n      if(a == 1) {\n        Throw();\n      } else {\n        Throw();\n      }\n    }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulCompilation(t_8.live());
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Torque_BuiltinReturnsNever_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Torque_BuiltinReturnsNever_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Torque_BuiltinReturnsNever_Test_test_info_() {
    *Torque_BuiltinReturnsNever_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9b6b_c9b6b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Torque".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BuiltinReturnsNever".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1057,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1057,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1057,
            ),
            __Cr_unique_ptr_9b6b_c9b6b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Torque_BuiltinReturnsNever_Test>>(TestFactoryImpl::<
                    Torque_BuiltinReturnsNever_Test,
                >::internal_new_b5abf(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Torque_BuiltinReturnsNever_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// The build configuration every layout JSON carries. The loader checks it
/// against TargetArchitecture, which under the test options resolves to
/// the host build's sizes.
pub unsafe fn TestConfig(ret: *mut basic_string<i8>) {
    rt::local!(s, stringstream);
    stringstream::ctor(s);
    let _s = rt::guard(s);
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        ostream::op_shl_i32(
                                            op_shl_char_traits_i8_i8_ptr(
                                                (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                                c"\"config\": {\"tagged_size\": ".as_ptr(),
                                            ),
                                            kTaggedSize,
                                        ),
                                        c", \"pointer_size\": ".as_ptr(),
                                    ),
                                    kSystemPointerSize,
                                ),
                                c", \"external_pointer_size\": ".as_ptr(),
                            ),
                            kExternalPointerSlotSize,
                        ),
                        c", \"cpp_heap_pointer_size\": ".as_ptr(),
                    ),
                    kCppHeapPointerSlotSize,
                ),
                c", \"trusted_pointer_size\": ".as_ptr(),
            ),
            kTrustedPointerSize,
        ),
        c"}, ".as_ptr(),
    );
    stringstream::str__const(ret, s);
}

/// A class with its layout defined in C++, as the layout JSON and the
/// loader see it: two tagged fields a and b on top of the prelude's
/// HeapObject.
pub static kTestLayoutClass: rt::Const<*const i8> = rt::Const::new(
    c"\n  @cppObjectLayoutDefinition\n  extern class TestLayout extends HeapObject {\n    a: Smi;\n    b: Map;\n  }\n"
        .as_ptr(),
);

pub static kTestLayoutBodyLessClass: rt::Const<*const i8> =
    rt::Const::new(c"\n  @cppObjectLayoutDefinition\n  extern class TestLayout extends HeapObject;\n".as_ptr());

/// The layout JSON record matching kTestLayoutClass, with the variations
/// the failure tests need.
pub unsafe fn TestLayoutJson(
    ret: *mut basic_string<i8>,
    schema_version: i32,
    offset_b_delta: usize,
    type_b: *const i8,
    type_a: *const i8,
    type_override_a: *const i8,
) {
    // What TargetArchitecture::TaggedSize() resolves to under the
    // force_32bit_output=false options every test here compiles with.
    let t = kTaggedSize as usize;
    rt::local!(s, stringstream);
    stringstream::ctor(s);
    let _s = rt::guard(s);
    {
        rt::temp!(t_1, basic_string<i8>);
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"{\"schema_version\": ".as_ptr()), schema_version), c", ".as_ptr()), {
            TestConfig(t_1.p());
            t_1.live()
        }), c"\"classes\": [{".as_ptr()), c"\"cpp_name\": \"v8::internal::TestLayout\", ".as_ptr()), c"\"base\": \"v8::internal::HeapObject\", ".as_ptr()), c"\"base_size\": ".as_ptr()), t), c", \"size\": ".as_ptr()), 3 * t), c", \"alignment\": ".as_ptr()), t), c", \"fields\": [".as_ptr()), c"{\"cpp_name\": \"a_\", \"cpp_type\": \"TaggedMember<Object>\", \"offset\": ".as_ptr()), t), c", \"size\": ".as_ptr()), t), c", \"storage\": {\"kind\": \"tagged\", \"arg\": ".as_ptr()), c"{\"kind\": \"name\", \"name\": \"".as_ptr()), type_a), c"\"}}".as_ptr());
    }
    if !type_override_a.is_null() {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c", \"annotations\": [{\"name\": \"V8_TQ_TYPE\", \"arg\": \"".as_ptr(),
                ),
                type_override_a,
            ),
            c"\"}]".as_ptr(),
        );
    }
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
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
    stringstream::str__const(ret, s);
}

pub unsafe fn TestCompileTorqueWithLayout(
    ret: *mut TorqueCompilerResult,
    source: *mut basic_string<i8>,
    layout_json: *const basic_string<i8>,
    use_cpp_layouts: bool,
    positions: *const i8,
) {
    // Parallel test runners share TempDir; the test name keys the file.
    let mut path = rt::room!(basic_string<i8>);
    {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_1.p(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_2.p(),
                    {
                        TempDir(t_3.p());
                        t_3.live()
                    },
                    c"/torque-unittest-layout-".as_ptr(),
                );
                t_2.live()
            },
            TestInfo::name(UnitTest::current_test_info(UnitTest::GetInstance())),
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut path, t_1.live(), c".json".as_ptr());
    }
    let _path = rt::guard(&raw mut path);
    {
        rt::local!(out, ofstream);
        ofstream::ctor_string_ref(out, &raw const path, ios_base::out);
        let _out = rt::guard(out);
        op_shl_i8_char_traits_i8_allocator_i8(out as *mut ostream, layout_json);
    }
    rt::local!(options, TorqueCompilerOptions);
    TorqueCompilerOptions::ctor(options);
    let _options = rt::guard(options);
    <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*options).output_directory, rt::EMPTY.as_ptr());
    (*options).collect_language_server_data = false;
    (*options).force_assert_statements = false;
    <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*options).v8_root, c".".as_ptr());
    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*options).layout_json_path, &raw const path);
    (*options).use_cpp_layouts = use_cpp_layouts;
    if !positions.is_null() {
        let mut positions_path = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut positions_path,
            &raw const path,
            c"-positions.json".as_ptr(),
        );
        let _positions_path = rt::guard(&raw mut positions_path);
        rt::local!(out, ofstream);
        ofstream::ctor_string_ref(out, &raw const positions_path, ios_base::out);
        let _out_2 = rt::guard(out);
        op_shl_char_traits_i8_i8_ptr(out as *mut ostream, positions);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*options).layout_positions_path,
            &raw const positions_path,
        );
    }
    {
        rt::temp!(t_4, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8(t_4.p(), *kTestTorquePrelude.p(), source);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(source, t_4.live());
    }
    {
        rt::temp!(t_5, TorqueCompilerOptions);
        TorqueCompilerOptions::ctor_TorqueCompilerOptions_ref(t_5.p(), options);
        CompileTorque(ret, source, t_5.live());
    }
}

pub unsafe fn ExpectSuccessfulLayoutCompilation(
    source: *const basic_string<i8>,
    layout_json: *const basic_string<i8>,
    use_cpp_layouts: bool,
) {
    rt::local!(result, TorqueCompilerResult);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), source);
        TestCompileTorqueWithLayout(result, t_1.live(), layout_json, use_cpp_layouts, std::ptr::null::<i8>());
    }
    let _result = rt::guard(result);
    let mut messages = vector_string::new();
    let _messages = rt::guard(&raw mut messages);
    for message in rt::each(
        vector_TorqueMessage::begin(&raw mut (*result).messages).__i_,
        vector_TorqueMessage::end(&raw mut (*result).messages).__i_,
    ) {
        vector_string::__Cr_push_back_string_ref_ccded(&raw mut messages, &raw const (*message).message);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_vector_string_vector_string(
            &raw mut gtest_ar,
            c"messages".as_ptr(),
            c"std::vector<std::string>{}".as_ptr(),
            &raw const messages,
            &rt::scoped(vector_string::new()).0,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_2, Message);
                rt::temp!(t_4, AssertHelper);
                Message::ctor(t_2.p());
                let a_3 = t_2.live() as *const Message;
                AssertHelper::ctor(
                    t_4.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    1194,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_4.live(), a_3);
            }
        }
    }
}

pub unsafe fn ExpectFailingLayoutCompilation(
    source: *const basic_string<i8>,
    layout_json: *const basic_string<i8>,
    use_cpp_layouts: bool,
    expected_substring: *const basic_string<i8>,
) {
    rt::local!(result, TorqueCompilerResult);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), source);
        TestCompileTorqueWithLayout(result, t_1.live(), layout_json, use_cpp_layouts, std::ptr::null::<i8>());
    }
    let _result = rt::guard(result);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(vector_TorqueMessage::empty(&raw const (*result).messages)),
            expected_result: false,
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
                        __data_: c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        __size_: 46,
                        _of: std::marker::PhantomData,
                    },
                    1203,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_5.p(),
                            &raw const gtest_are_.assertion_result,
                            c"result.messages.empty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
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
            rt::temp!(t_7, PolymorphicMatcher<HasSubstrMatcher_string>);
            rt::temp!(t_6, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
            MakePredicateFormatterFromMatcher_6e65(t_6.p(), {
                HasSubstr_string(t_7.p(), expected_substring);
                t_7.live()
            });
            PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_6.live(), c"result.messages.front().message".as_ptr(), &raw const (*vector_TorqueMessage::front(&raw mut (*result).messages)).message);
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
                    c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                    1204,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_10.live(), a_9);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test_vtable {
        destroy: TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutClass.p(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestLayoutJson(t_2.p(), 1, 0, c"Map".as_ptr(), c"Smi".as_ptr(), std::ptr::null::<i8>());
                    t_2.live()
                },
                /* use_cpp_layouts= */ false,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test_test_info_() {
    *TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_73dc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VerifierAcceptsMatchingRecord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1209,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1209,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1209,
            ),
            unique_ptr_73dc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test>::internal_new_0b5a4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_VerifierAcceptsMatchingRecord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test_vtable {
        destroy: TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutClass.p(), rt::zeroed!(allocator<i8>));
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestLayoutJson(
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
                    <basic_string<i8>>::ctor_0(t_3.p(), c"offset is".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test_test_info_() {
    *TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8429_c8429);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VerifierRejectsOffsetMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1214,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1214,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1214,
            ),
            __Cr_unique_ptr_8429_c8429::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test>::internal_new_6162a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_VerifierRejectsOffsetMismatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_SchemaVersionMismatchAborts_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_SchemaVersionMismatchAborts_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_SchemaVersionMismatchAborts_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_SchemaVersionMismatchAborts_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_SchemaVersionMismatchAborts_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_SchemaVersionMismatchAborts_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_SchemaVersionMismatchAborts_Test),
    pub Setup:
        unsafe fn(*mut TorqueLayoutLoader_SchemaVersionMismatchAborts_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_SchemaVersionMismatchAborts_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_SchemaVersionMismatchAborts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_SchemaVersionMismatchAborts_Test_vtable {
        destroy: TorqueLayoutLoader_SchemaVersionMismatchAborts_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_SchemaVersionMismatchAborts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_SchemaVersionMismatchAborts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_SchemaVersionMismatchAborts_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutClass.p(), rt::zeroed!(allocator<i8>));
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestLayoutJson(t_2.p(), 99, 0, c"Map".as_ptr(), c"Smi".as_ptr(), std::ptr::null::<i8>());
                    t_2.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    <basic_string<i8>>::ctor_0(
                        t_3.p(),
                        c"unsupported schema version".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_SchemaVersionMismatchAborts_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_SchemaVersionMismatchAborts_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_SchemaVersionMismatchAborts_Test_test_info_() {
    *TorqueLayoutLoader_SchemaVersionMismatchAborts_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6487);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SchemaVersionMismatchAborts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1220,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1220,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1220,
            ),
            unique_ptr_6487::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_SchemaVersionMismatchAborts_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_SchemaVersionMismatchAborts_Test>::internal_new_c6b84(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_SchemaVersionMismatchAborts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test_vtable {
        destroy: TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // A layout JSON generated for another configuration describes offsets
        // this Torque run does not target. While the .tq field blocks exist a
        // mismatch also shows up as a field mismatch; once they are gone this
        // check is all that catches a stale layout JSON.
        rt::local!(layout_json, basic_string<i8>);
        TestLayoutJson(layout_json, 1, 0, c"Map".as_ptr(), c"Smi".as_ptr(), std::ptr::null::<i8>());
        let _layout_json = rt::guard(layout_json);
        let mut tagged = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut tagged, c"\"tagged_size\": ".as_ptr(), {
                to_string_i32(t_1.p(), kTaggedSize);
                t_1.live()
            });
        }
        let _tagged = rt::guard(&raw mut tagged);
        let pos = <basic_string<i8>>::find_string_ref(layout_json, &raw const tagged, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"pos".as_ptr(),
                c"std::string::npos".as_ptr(),
                &raw const pos,
                string_npos_.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            <basic_string<i8>>::replace_usize_usize_string_ref(
                layout_json,
                pos,
                <basic_string<i8>>::__Cr_size_const_a6eef(&raw const tagged),
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_5.p(), c"\"tagged_size\": ".as_ptr(), {
                        to_string_i32(t_6.p(), kTaggedSize * 2);
                        t_6.live()
                    });
                    t_5.live()
                },
            );
        }
        {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_7.p(), *kTestLayoutClass.p(), rt::zeroed!(allocator<i8>));
            ExpectFailingLayoutCompilation(t_7.live(), layout_json, /* use_cpp_layouts= */ false, {
                <basic_string<i8>>::ctor_0(
                    t_8.p(),
                    c"does not match this build configuration".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_8.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test_test_info_() {
    *TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c666);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectsAMismatchedBuildConfiguration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1226,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1226,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1226,
            ),
            unique_ptr_c666::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test,
                >::internal_new_f6677());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_RejectsAMismatchedBuildConfiguration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test_vtable {
        destroy: TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(layout_json, basic_string<i8>);
        TestLayoutJson(layout_json, 1, 0, c"Map".as_ptr(), c"Smi".as_ptr(), std::ptr::null::<i8>());
        let _layout_json = rt::guard(layout_json);
        let start = <basic_string<i8>>::find_i8_ptr_usize_const(layout_json, c"\"config\": {".as_ptr(), 0);
        let end = <basic_string<i8>>::find_i8_ptr_usize_const(layout_json, c"\"classes\"".as_ptr(), 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"std::string::npos".as_ptr(),
                &raw const start,
                string_npos_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_usize_usize(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"end".as_ptr(),
                &raw const start,
                &raw const end,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1247,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        <basic_string<i8>>::erase_usize(layout_json, start, end.wrapping_sub(start));
        {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_7.p(), *kTestLayoutClass.p(), rt::zeroed!(allocator<i8>));
            ExpectFailingLayoutCompilation(t_7.live(), layout_json, /* use_cpp_layouts= */ false, {
                <basic_string<i8>>::ctor_0(t_8.p(), c"missing key \"config\"".as_ptr(), rt::zeroed!(allocator<i8>));
                t_8.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test_test_info_() {
    *TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c33);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectsALayoutJsonWithoutAConfig".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1242,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1242,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1242,
            ),
            unique_ptr_1c33::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test>::internal_new_2713a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_RejectsALayoutJsonWithoutAConfig_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test_vtable {
        destroy: TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // No TestLayout class in the source at all; the record is unconsumed.
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestLayoutJson(t_2.p(), 1, 0, c"Map".as_ptr(), c"Smi".as_ptr(), std::ptr::null::<i8>());
                    t_2.live()
                },
                /* use_cpp_layouts= */ false,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test_test_info_() {
    *TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_98fa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RecordsWithoutConsumerAreSkipped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1254,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1254,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1254,
            ),
            unique_ptr_98fa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test>::internal_new_c1a6b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_RecordsWithoutConsumerAreSkipped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterImportsBodyLessClass_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterImportsBodyLessClass_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterImportsBodyLessClass_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterImportsBodyLessClass_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterImportsBodyLessClass_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterImportsBodyLessClass_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterImportsBodyLessClass_Test),
    pub Setup:
        unsafe fn(*mut TorqueLayoutLoader_ImporterImportsBodyLessClass_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterImportsBodyLessClass_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterImportsBodyLessClass_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterImportsBodyLessClass_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterImportsBodyLessClass_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterImportsBodyLessClass_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterImportsBodyLessClass_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterImportsBodyLessClass_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Import builds the fields from the record; the verifier then
        // cross-checks the computed layout against the same record.
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutBodyLessClass.p(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestLayoutJson(t_2.p(), 1, 0, c"Map".as_ptr(), c"Smi".as_ptr(), std::ptr::null::<i8>());
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_ImporterImportsBodyLessClass_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterImportsBodyLessClass_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterImportsBodyLessClass_Test_test_info_() {
    *TorqueLayoutLoader_ImporterImportsBodyLessClass_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c872);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterImportsBodyLessClass".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1260,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1260,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1260,
            ),
            unique_ptr_c872::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_ImporterImportsBodyLessClass_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_ImporterImportsBodyLessClass_Test>::internal_new_b24f9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterImportsBodyLessClass_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutBodyLessClass.p(), rt::zeroed!(allocator<i8>));
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(
                                t_3.p(),
                                c"{\"schema_version\": 1, ".as_ptr(),
                                {
                                    TestConfig(t_4.p());
                                    t_4.live()
                                },
                            );
                            t_3.live()
                        },
                        c"\"classes\": []}".as_ptr(),
                    );
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(t_5.p(), c"has no layout record".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test_test_info_() {
    *TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f12f_8f12f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterRequiresRecordForBodyLessClass".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1267,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1267,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1267,
            ),
            __Cr_unique_ptr_f12f_8f12f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test,
                >::internal_new_2481b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterRequiresRecordForBodyLessClass_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutClass.p(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestLayoutJson(t_2.p(), 1, 0, c"Map".as_ptr(), c"Smi".as_ptr(), std::ptr::null::<i8>());
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test_test_info_() {
    *TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b4e9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterReplacesMatchingTqFieldBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1274,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1274,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1274,
            ),
            unique_ptr_b4e9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test,
                >::internal_new_a8e30());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterReplacesMatchingTqFieldBlock_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test_vtable {
        destroy: TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // A class template in the layout JSON maps to the base class of its
        // instantiations, since Torque has no generic class types.
        let kSource: *const i8 = c"\n    extern class CppGCManagedBase extends HeapObject;\n    @cppObjectLayoutDefinition\n    extern class TestLayout extends HeapObject {\n      a: Smi;\n      b: CppGCManagedBase;\n    }\n  ".as_ptr();
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), kSource, rt::zeroed!(allocator<i8>));
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestLayoutJson(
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test_test_info_() {
    *TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a29e_ea29e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClassTemplateArgumentIsTypedByItsBase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1279,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1279,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1279,
            ),
            __Cr_unique_ptr_a29e_ea29e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test,
                >::internal_new_ff1bc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ClassTemplateArgumentIsTypedByItsBase_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // The record has b: Smi, the .tq field block b: Map. The strict
        // comparison must fail rather than silently replace the block.
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutClass.p(), rt::zeroed!(allocator<i8>));
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestLayoutJson(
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
                    <basic_string<i8>>::ctor_0(t_3.p(), c"differs from C++ field".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test_test_info_() {
    *TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_67d6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterRejectsMismatchedTqFieldBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1295,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1295,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1295,
            ),
            unique_ptr_67d6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test,
                >::internal_new_0bb83());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterRejectsMismatchedTqFieldBlock_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Both fields differ; the comparison reports each one instead of
        // stopping at the first.
        rt::local!(result, TorqueCompilerResult);
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutClass.p(), rt::zeroed!(allocator<i8>));
            TestCompileTorqueWithLayout(
                result,
                t_1.live(),
                {
                    TestLayoutJson(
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
        let mut mismatches = vector_string::new();
        let _mismatches = rt::guard(&raw mut mismatches);
        for message in rt::each(
            vector_TorqueMessage::begin(&raw mut (*result).messages).__i_,
            vector_TorqueMessage::end(&raw mut (*result).messages).__i_,
        ) {
            if <basic_string<i8>>::find_i8_ptr_usize_const(
                &raw const (*message).message,
                c"differs from C++ field".as_ptr(),
                0,
            ) != usize::MAX
            {
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut mismatches, &raw const (*message).message);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"mismatches.size()".as_ptr(),
                c"2u".as_ptr(),
                &vector_string::size(&raw const mismatches),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1317,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_6.p(), {
                    HasSubstr::<7>(t_7.p(), rt::literal(b"a: Smi\0"));
                    t_7.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_6.live(), c"mismatches[0]".as_ptr(), vector_string::op_index(&raw mut mismatches, 0));
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_12, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_11, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_11.p(), {
                    HasSubstr::<14>(t_12.p(), rt::literal(b"a: HeapObject\0"));
                    t_12.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_11.live(), c"mismatches[0]".as_ptr(), vector_string::op_index(&raw mut mismatches, 0));
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1319,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_17, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_16, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_16.p(), {
                    HasSubstr::<7>(t_17.p(), rt::literal(b"b: Map\0"));
                    t_17.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_16.live(), c"mismatches[1]".as_ptr(), vector_string::op_index(&raw mut mismatches, 1));
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1320,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_21, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_21.p(), {
                    HasSubstr::<7>(t_22.p(), rt::literal(b"b: Smi\0"));
                    t_22.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_21.live(), c"mismatches[1]".as_ptr(), vector_string::op_index(&raw mut mismatches, 1));
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test_test_info_() {
    *TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5e30_75e30);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterReportsEveryMismatchedField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1303,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1303,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1303,
            ),
            __Cr_unique_ptr_5e30_75e30::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test,
                >::internal_new_19c45());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterReportsEveryMismatchedField_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// The tail exercises the flexible-array path of the verifier and the
/// importer; the length field indexes it.
pub static kTestLayoutTailClass: rt::Const<*const i8> = rt::Const::new(c"\n  @cppObjectLayoutDefinition\n  extern class TestBlob extends HeapObject {\n    const length: Smi;\n    bytes[length]: uint8;\n  }\n".as_ptr());

pub static kTestLayoutTailBodyLessClass: rt::Const<*const i8> =
    rt::Const::new(c"\n  @cppObjectLayoutDefinition\n  extern class TestBlob extends HeapObject;\n".as_ptr());

pub unsafe fn TestTailJson(ret: *mut basic_string<i8>, length_field: *const i8, no_tail: bool) {
    let t = kTaggedSize as usize;
    rt::local!(s, stringstream);
    stringstream::ctor(s);
    let _s = rt::guard(s);
    {
        rt::temp!(t_1, basic_string<i8>);
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"{\"schema_version\": 1, ".as_ptr()), {
            TestConfig(t_1.p());
            t_1.live()
        }), c"\"classes\": [{".as_ptr()), c"\"cpp_name\": \"v8::internal::TestBlob\", ".as_ptr()), c"\"base\": \"v8::internal::HeapObject\", ".as_ptr()), c"\"base_size\": ".as_ptr()), t), c", \"size\": ".as_ptr()), 2 * t), c", \"alignment\": ".as_ptr()), t), c", \"fields\": [".as_ptr()), c"{\"cpp_name\": \"length_\", \"cpp_type\": \"TaggedMember<Smi>\", \"offset\": ".as_ptr()), t), c", \"size\": ".as_ptr()), t), c", \"storage\": {\"kind\": \"tagged\", \"arg\": ".as_ptr()), c"{\"kind\": \"name\", \"name\": \"Smi\"}}, ".as_ptr()), c"\"annotations\": [{\"name\": \"V8_TQ_CONST\"}]}], ".as_ptr()), c"\"tail\": {\"cpp_name\": \"flexible_array_member_data_\", ".as_ptr()), c"\"cpp_element_type\": \"uint8_t\", ".as_ptr()), c"\"offset\": ".as_ptr()), 2 * t), c", \"element_size\": 1, ".as_ptr()), c"\"element_storage\": {\"kind\": \"int\", \"width\": 1, \"signed\": false}, ".as_ptr()), c"\"annotations\": [{\"name\": \"V8_TQ_NAME\", \"arg\": \"bytes\"}]}, ".as_ptr()), c"\"annotations\": [".as_ptr());
    }
    if !length_field.is_null() {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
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
            op_shl_char_traits_i8_i8_ptr(
                (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c", ".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"{\"name\": \"V8_TQ_NO_TAIL\"}".as_ptr(),
        );
    }
    op_shl_char_traits_i8_i8_ptr(
        (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        c"]}]}".as_ptr(),
    );
    stringstream::str__const(ret, s);
}

/// A named-constant array extent cannot be folded into a static class
/// size; the record carries both the numeric extent and the Torque
/// constant name.
pub static kTestLayoutNamedExtentClass: rt::Const<*const i8> = rt::Const::new(c"\n  const kTestExtent: constexpr int31 generates '2';\n  @cppObjectLayoutDefinition\n  extern class TestExtent extends HeapObject {\n    a[kTestExtent]: Smi;\n  }\n".as_ptr());

pub unsafe fn TestNamedExtentJson(ret: *mut basic_string<i8>) {
    let t = kTaggedSize as usize;
    rt::local!(s, stringstream);
    stringstream::ctor(s);
    let _s = rt::guard(s);
    {
        rt::temp!(t_1, basic_string<i8>);
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"{\"schema_version\": 1, ".as_ptr()), {
            TestConfig(t_1.p());
            t_1.live()
        }), c"\"classes\": [{".as_ptr()), c"\"cpp_name\": \"v8::internal::TestExtent\", ".as_ptr()), c"\"base\": \"v8::internal::HeapObject\", ".as_ptr()), c"\"base_size\": ".as_ptr()), t), c", \"size\": ".as_ptr()), 3 * t), c", \"alignment\": ".as_ptr()), t), c", \"fields\": [".as_ptr()), c"{\"cpp_name\": \"a_\", \"cpp_type\": \"TaggedMember<Object>\", \"offset\": ".as_ptr()), t), c", \"size\": ".as_ptr()), 2 * t), c", \"storage\": {\"kind\": \"tagged\", \"arg\": ".as_ptr()), c"{\"kind\": \"name\", \"name\": \"Smi\"}}, \"array_extent\": 2, ".as_ptr()), c"\"annotations\": [{\"name\": \"V8_TQ_EXTENT_NAME\", ".as_ptr()), c"\"arg\": \"kTestExtent\"}]}]}]}".as_ptr());
    }
    stringstream::str__const(ret, s);
}

/// kTestLayoutClass with field a declared as the override target.
pub static kTestLayoutOverrideClass: rt::Const<*const i8> = rt::Const::new(c"\n  @cppObjectLayoutDefinition\n  extern class TestLayout extends HeapObject {\n    a: SmiTagged<uint31>;\n    b: Map;\n  }\n".as_ptr());

/// One scalar field on top of HeapObject. The storage record is the
/// only input the Torque type is derived from, so declaring the class
/// with the expected type turns the strict comparison into an assertion
/// on the derivation.
pub unsafe fn TestScalarClass(ret: *mut basic_string<i8>, field: *const basic_string<i8>) {
    // "T" names a field called value of type T; "n: T" names it n.
    let mut spelled = rt::room!(basic_string<i8>);
    if <basic_string<i8>>::find(field, b':' as i8, 0) == usize::MAX {
        op_add_i8_char_traits_i8_allocator_i8(&raw mut spelled, c"value: ".as_ptr(), field);
    } else {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut spelled, field);
    }
    let _spelled = rt::guard(&raw mut spelled);
    {
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8(
            t_1.p(),
            c"@cppObjectLayoutDefinition\nextern class TestScalar extends HeapObject {\n  ".as_ptr(),
            &raw const spelled,
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c";\n}\n".as_ptr());
    }
}

pub unsafe fn TestScalarJson(
    ret: *mut basic_string<i8>,
    storage: *const basic_string<i8>,
    size: usize,
    annotations: *const i8,
) {
    let t = kTaggedSize as usize;
    rt::local!(s, stringstream);
    stringstream::ctor(s);
    let _s = rt::guard(s);
    {
        rt::temp!(t_1, basic_string<i8>);
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(
                                            ostream::op_shl_usize(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    ostream::op_shl_usize(
                                                        op_shl_char_traits_i8_i8_ptr(
                                                            op_shl_char_traits_i8_i8_ptr(
                                                                op_shl_char_traits_i8_i8_ptr(
                                                                    op_shl_char_traits_i8_i8_ptr(
                                                                        op_shl_i8_char_traits_i8_allocator_i8(
                                                                            op_shl_char_traits_i8_i8_ptr(
                                                                                (s as *mut u8).add(offset_of!(
                                                                                    stringstream,
                                                                                    vptr_16
                                                                                ))
                                                                                    as *mut ostream,
                                                                                c"{\"schema_version\": 1, ".as_ptr(),
                                                                            ),
                                                                            {
                                                                                TestConfig(t_1.p());
                                                                                t_1.live()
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
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c", \"annotations\": ".as_ptr(),
            ),
            annotations,
        );
    }
    op_shl_char_traits_i8_i8_ptr(
        (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        c"}]}]}".as_ptr(),
    );
    stringstream::str__const(ret, s);
}

/// A "bitfield" storage named Test::BitFields; by default one bit followed by a
/// three-bit field.
pub unsafe fn TestBitFieldStorage(ret: *mut basic_string<i8>, bits: *const basic_string<i8>) {
    {
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8(
            t_1.p(),
            c"{\"kind\": \"bitfield\", \"name\": \"Test::BitFields\", \"width\": 1, \"bits\": [".as_ptr(),
            bits,
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c"]}".as_ptr());
    }
}

/// The positions JSON for kTestLayoutClass and its variants.
pub static kTestLayoutPositions: rt::Const<*const i8> = rt::Const::new(c"{\"schema_version\": 1,\n  \"classes\": [{\"cpp_name\": \"v8::internal::TestLayout\",\n    \"position\": \"src/objects/test-layout.h:10:1\",\n    \"members\": {\"a_\": \"src/objects/test-layout.h:11:3\",\n                \"b_\": \"src/objects/test-layout.h:12:3\"}}]}".as_ptr());

/// The same layout, with the class omitting its tail (V8_TQ_NO_TAIL)
/// instead of indexing it: only the fixed header becomes Torque fields.
pub unsafe fn TestNoTailJson(ret: *mut basic_string<i8>, also_index_the_tail: bool) {
    TestTailJson(
        ret,
        if also_index_the_tail { c"length".as_ptr() } else { std::ptr::null::<i8>() },
        /* no_tail= */ true,
    );
}

pub static kTestLayoutNoTailClass: rt::Const<*const i8> = rt::Const::new(
    c"\n  @cppObjectLayoutDefinition\n  extern class TestBlob extends HeapObject {\n    const length: Smi;\n  }\n"
        .as_ptr(),
);

/// Tail lengths can be expressions over preceding fields.
pub static kTestLayoutExpressionTailClass: rt::Const<*const i8> = rt::Const::new(c"\n  @cppObjectLayoutDefinition\n  extern class TestBlob extends HeapObject {\n    const length: Smi;\n    bytes[Convert<intptr>(length) * 2]: uint8;\n  }\n".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test_vtable {
        destroy: TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutExpressionTailClass.p(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestTailJson(t_2.p(), c"Convert<intptr>(length) * 2".as_ptr(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test_test_info_() {
    *TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_33c2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImportsATailWithAnExpressionLength".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1481,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1481,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1481,
            ),
            unique_ptr_33c2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test,
                >::internal_new_b35b2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImportsATailWithAnExpressionLength_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test_vtable {
        destroy: TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutTailBodyLessClass.p(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestTailJson(t_2.p(), c"Convert<intptr>(length) * 2".as_ptr(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test_test_info_() {
    *TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f484);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImportsABodyLessTailWithAnExpressionLength".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1487,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1487,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1487,
            ),
            unique_ptr_f484::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test,
                >::internal_new_544c6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImportsABodyLessTailWithAnExpressionLength_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test_vtable {
        destroy: TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // A compound extent must compare on its structure. Mapping every
        // unsupported expression to one placeholder would let these two match.
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutExpressionTailClass.p(), rt::zeroed!(allocator<i8>));
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestTailJson(t_2.p(), c"Convert<intptr>(length) * 4".as_ptr(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(
                        t_3.p(),
                        c"(Convert<intptr>(length) * 4)".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test_test_info_() {
    *TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_704b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectsAComplexExtentThatDiffers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1493,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1493,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1493,
            ),
            unique_ptr_704b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test>::internal_new_e7a40(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_RejectsAComplexExtentThatDiffers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test_vtable {
        destroy: TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutExpressionTailClass.p(), rt::zeroed!(allocator<i8>));
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestTailJson(t_2.p(), c"Convert<intptr>(length) * 4".as_ptr(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    <basic_string<i8>>::ctor_0(
                        t_3.p(),
                        c"Torque uses a different index expression".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test_test_info_() {
    *TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e120);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VerifierRejectsAComplexExtentThatDiffers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1502,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1502,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1502,
            ),
            unique_ptr_e120::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test,
                >::internal_new_00d91());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_VerifierRejectsAComplexExtentThatDiffers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsAMalformedTailLength_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsAMalformedTailLength_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_RejectsAMalformedTailLength_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_RejectsAMalformedTailLength_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_RejectsAMalformedTailLength_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_RejectsAMalformedTailLength_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_RejectsAMalformedTailLength_Test),
    pub Setup:
        unsafe fn(*mut TorqueLayoutLoader_RejectsAMalformedTailLength_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_RejectsAMalformedTailLength_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_RejectsAMalformedTailLength_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_RejectsAMalformedTailLength_Test_vtable {
        destroy: TorqueLayoutLoader_RejectsAMalformedTailLength_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_RejectsAMalformedTailLength_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_RejectsAMalformedTailLength_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_RejectsAMalformedTailLength_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutTailClass.p(), rt::zeroed!(allocator<i8>));
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestTailJson(t_2.p(), c"length +".as_ptr(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(
                        t_3.p(),
                        c"unexpected end of input".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_RejectsAMalformedTailLength_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_RejectsAMalformedTailLength_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_RejectsAMalformedTailLength_Test_test_info_() {
    *TorqueLayoutLoader_RejectsAMalformedTailLength_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bdcd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectsAMalformedTailLength".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1509,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1509,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1509,
            ),
            unique_ptr_bdcd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_RejectsAMalformedTailLength_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_RejectsAMalformedTailLength_Test>::internal_new_a4222(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_RejectsAMalformedTailLength_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test),
    pub Setup:
        unsafe fn(*mut TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test_vtable {
        destroy: TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // V8_TQ_NO_TAIL: the C++ class has a flexible array member Torque
        // does not model, so the fields stop at the fixed header.
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutNoTailClass.p(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestNoTailJson(t_2.p(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test_test_info_() {
    *TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_33c0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImportsFixedHeaderWithNoTail".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1515,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1515,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1515,
            ),
            unique_ptr_33c0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test>::internal_new_ccca9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImportsFixedHeaderWithNoTail_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test_vtable {
        destroy: TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutNoTailClass.p(), rt::zeroed!(allocator<i8>));
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestNoTailJson(t_2.p(), /* also_index_the_tail= */ true);
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(
                        t_3.p(),
                        c"V8_TQ_TAIL_LENGTH and V8_TQ_NO_TAIL are exclusive".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test_test_info_() {
    *TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e2cd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectsATailThatIsBothIndexedAndOmitted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1522,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1522,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1522,
            ),
            unique_ptr_e2cd::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test,
                >::internal_new_0fe5d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_RejectsATailThatIsBothIndexedAndOmitted_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test_vtable {
        destroy: TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // The tail contributes no field, so a Torque class that does declare
        // one no longer matches the record.
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutTailClass.p(), rt::zeroed!(allocator<i8>));
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestNoTailJson(t_2.p(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(
                        t_3.p(),
                        c".tq declares 2 field(s), C++ 1".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test_test_info_() {
    *TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_33e6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OmittedTailStillRejectsAnIndexedField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1529,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1529,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1529,
            ),
            unique_ptr_33e6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test,
                >::internal_new_8fea4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_OmittedTailStillRejectsAnIndexedField_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test),
    pub Setup:
        unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test_vtable {
        destroy: TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutTailClass.p(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestTailJson(t_2.p(), c"length".as_ptr(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ false,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test_test_info_() {
    *TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_015b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VerifierAcceptsTailedRecord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1537,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1537,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1537,
            ),
            unique_ptr_015b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test>::internal_new_2806d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_VerifierAcceptsTailedRecord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test_vtable {
        destroy: TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutTailClass.p(), rt::zeroed!(allocator<i8>));
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestTailJson(t_2.p(), c"other".as_ptr(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"indexed by".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test_test_info_() {
    *TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d786);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VerifierRejectsTailIndexMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1542,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1542,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1542,
            ),
            unique_ptr_d786::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test>::internal_new_4cc10(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_VerifierRejectsTailIndexMismatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Import builds the indexed field from the tail record; the
        // verifier then cross-checks element size, index, and header size.
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutTailBodyLessClass.p(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestTailJson(t_2.p(), c"length".as_ptr(), false);
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test_test_info_() {
    *TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_76f0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterImportsTailedBodyLessClass".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1547,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1547,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1547,
            ),
            unique_ptr_76f0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test,
                >::internal_new_6f2a1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterImportsTailedBodyLessClass_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterAppliesTypeOverride_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterAppliesTypeOverride_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterAppliesTypeOverride_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterAppliesTypeOverride_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterAppliesTypeOverride_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterAppliesTypeOverride_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterAppliesTypeOverride_Test),
    pub Setup:
        unsafe fn(*mut TorqueLayoutLoader_ImporterAppliesTypeOverride_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterAppliesTypeOverride_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterAppliesTypeOverride_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterAppliesTypeOverride_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterAppliesTypeOverride_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterAppliesTypeOverride_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterAppliesTypeOverride_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterAppliesTypeOverride_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // The type derived from the record's storage is Smi; only the
        // V8_TQ_TYPE override makes the strict comparison pass.
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutOverrideClass.p(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestLayoutJson(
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_ImporterAppliesTypeOverride_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterAppliesTypeOverride_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterAppliesTypeOverride_Test_test_info_() {
    *TorqueLayoutLoader_ImporterAppliesTypeOverride_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e66);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterAppliesTypeOverride".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1555,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1555,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1555,
            ),
            unique_ptr_6e66::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_ImporterAppliesTypeOverride_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_ImporterAppliesTypeOverride_Test>::internal_new_367b0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterAppliesTypeOverride_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // The grammar reports the parse failure itself; with the positions
        // JSON the error points at the annotation's C++ header.
        rt::local!(result, TorqueCompilerResult);
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutOverrideClass.p(), rt::zeroed!(allocator<i8>));
            TestCompileTorqueWithLayout(
                result,
                t_1.live(),
                {
                    TestLayoutJson(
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
                *kTestLayoutPositions.p(),
            );
        }
        let _result = rt::guard(result);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_TorqueMessage::empty(
                    &raw const (*result).messages,
                )),
                expected_result: false,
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
                            __data_: c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        1572,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_6.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.messages.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_6.live()
                        }),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
        }
        let message = vector_TorqueMessage::front(&raw mut (*result).messages) as *const TorqueMessage;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_7, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_7.p(), {
                    HasSubstr::<24>(t_8.p(), rt::literal(b"unexpected end of input\0"));
                    t_8.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_7.live(), c"message.message".as_ptr(), &raw const (*message).message);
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
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1574,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    __optional_storage_base_SourcePosition::__Cr_has_value_const_8f61d(
                        &raw const (*message).position.base.base.base.base.base,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        1575,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"message.position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        rt::local!(source_map_scope, ContextualVariable_Scope<SourceFileMap, SourceFileMap>);
        ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_SourceFileMap_ref(
            source_map_scope,
            __Cr_optional_695cf::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_op_deref_6c06b(
                &raw mut (*result).source_file_map,
            ),
        );
        let _source_map_scope = rt::guard(source_map_scope);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<26>(
                &raw mut gtest_ar,
                c"SourceFileMap::PathFromV8Root(message.position->source)".as_ptr(),
                c"\"src/objects/test-layout.h\"".as_ptr(),
                SourceFileMap::PathFromV8Root(
                    (*__Cr_optional_15d95::<SourcePosition>::__Cr_op_arrow_const_ae4a1(&raw const (*message).position))
                        .source,
                ),
                rt::literal(b"src/objects/test-layout.h\0"),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1578,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test_test_info_() {
    *TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_92da);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterRejectsMalformedTypeOverride".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1565,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1565,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1565,
            ),
            unique_ptr_92da::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test,
                >::internal_new_97cb7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterRejectsMalformedTypeOverride_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Without the positions JSON the same error points at the .tq class
        // declaration.
        rt::local!(result, TorqueCompilerResult);
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutOverrideClass.p(), rt::zeroed!(allocator<i8>));
            TestCompileTorqueWithLayout(
                result,
                t_1.live(),
                {
                    TestLayoutJson(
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_TorqueMessage::empty(
                    &raw const (*result).messages,
                )),
                expected_result: false,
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
                            __data_: c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        1588,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_6.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.messages.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_6.live()
                        }),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
        }
        let message = vector_TorqueMessage::front(&raw mut (*result).messages) as *const TorqueMessage;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_7, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_7.p(), {
                    HasSubstr::<24>(t_8.p(), rt::literal(b"unexpected end of input\0"));
                    t_8.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_7.live(), c"message.message".as_ptr(), &raw const (*message).message);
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
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1590,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    __optional_storage_base_SourcePosition::__Cr_has_value_const_8f61d(
                        &raw const (*message).position.base.base.base.base.base,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        1591,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"message.position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        rt::local!(source_map_scope, ContextualVariable_Scope<SourceFileMap, SourceFileMap>);
        ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_SourceFileMap_ref(
            source_map_scope,
            __Cr_optional_695cf::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_op_deref_6c06b(
                &raw mut (*result).source_file_map,
            ),
        );
        let _source_map_scope = rt::guard(source_map_scope);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_17, PolymorphicMatcher<EndsWithMatcher_string>);
                rt::temp!(t_16, PredicateFormatterFromMatcher<PolymorphicMatcher<EndsWithMatcher_string>>);
                MakePredicateFormatterFromMatcher_2cd2(t_16.p(), {
                    EndsWith::<4>(t_17.p(), rt::literal(b".tq\0"));
                    t_17.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<EndsWithMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_23844(&raw mut gtest_ar, t_16.live(), c"SourceFileMap::PathFromV8Root(message.position->source)".as_ptr(), SourceFileMap::PathFromV8Root((*__Cr_optional_15d95::<SourcePosition>::__Cr_op_arrow_const_ae4a1(&raw const (*message).position)).source));
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                        1594,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test_test_info_() {
    *TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a539_4a539);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterFallsBackToClassPosition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1581,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1581,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1581,
            ),
            __Cr_unique_ptr_a539_4a539::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test>::internal_new_5220a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterFallsBackToClassPosition_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test_vtable {
        destroy: TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"uint32".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_4.p(),
                                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        4,
                        std::ptr::null::<i8>(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
        {
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            TestScalarClass(t_5.p(), {
                <basic_string<i8>>::ctor_0(t_6.p(), c"int32".as_ptr(), rt::zeroed!(allocator<i8>));
                t_6.live()
            });
            ExpectSuccessfulLayoutCompilation(
                t_5.live(),
                {
                    TestScalarJson(
                        t_7.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_8.p(),
                                c"{\"kind\": \"int\", \"width\": 4, \"signed\": true}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_8.live()
                        },
                        4,
                        std::ptr::null::<i8>(),
                    );
                    t_7.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test_test_info_() {
    *TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a521);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DerivesIntTypeFromWidthAndSign".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1597,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1597,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1597,
            ),
            unique_ptr_a521::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test>::internal_new_02f00(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_DerivesIntTypeFromWidthAndSign_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test_vtable {
        destroy: TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // A member written through uintptr_t: the layout JSON names the C++
        // alias, and the loader maps it to a Torque type. The width alone
        // would give uint64 here and uint32 on a 32-bit target.
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"uintptr".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_4.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(
                                        t_5.p(),
                                        c"{\"kind\": \"int\", \"width\": ".as_ptr(),
                                        {
                                            to_string_i32(t_6.p(), kSystemPointerSize);
                                            t_6.live()
                                        },
                                    );
                                    t_5.live()
                                },
                                c", \"signed\": false, \"pointer_width_alias\": \"uintptr_t\"}".as_ptr(),
                            );
                            t_4.live()
                        },
                        kSystemPointerSize as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test_test_info_() {
    *TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fc9e_5fc9e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DerivesPointerWidthAliasAsUintptr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1608,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1608,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1608,
            ),
            __Cr_unique_ptr_fc9e_5fc9e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test,
                >::internal_new_6110e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_DerivesPointerWidthAliasAsUintptr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test_vtable {
        destroy: TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // The same storage without the alias would derive uint64, so
        // declaring uint64 must be rejected.
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"uint64".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_4.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(
                                        t_5.p(),
                                        c"{\"kind\": \"int\", \"width\": ".as_ptr(),
                                        {
                                            to_string_i32(t_6.p(), kSystemPointerSize);
                                            t_6.live()
                                        },
                                    );
                                    t_5.live()
                                },
                                c", \"signed\": false, \"pointer_width_alias\": \"uintptr_t\"}".as_ptr(),
                            );
                            t_4.live()
                        },
                        kSystemPointerSize as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(t_7.p(), c"differs from C++ field".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_7.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test_test_info_() {
    *TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5e79);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PointerSizedIntIsNotItsFixedWidthType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1621,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1621,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1621,
            ),
            unique_ptr_5e79::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test,
                >::internal_new_a02ae());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_PointerSizedIntIsNotItsFixedWidthType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test),
    pub Setup:
        unsafe fn(*mut TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test_vtable {
        destroy: TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // The zero-length-array padding idiom.
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"void".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_4.p(),
                                c"{\"kind\": \"int\", \"width\": 1, \"signed\": true}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        0,
                        std::ptr::null::<i8>(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test_test_info_() {
    *TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a35);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DerivesVoidForZeroSizedField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1633,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1633,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1633,
            ),
            unique_ptr_3a35::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test>::internal_new_efbfb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_DerivesVoidForZeroSizedField_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test_vtable {
        destroy: TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"uint8".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_4.p(),
                                c"{\"kind\": \"enum\", \"name\": \"uint8\", \"width\": 1, \"signed\": false}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test_test_info_() {
    *TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_efeb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DerivesNamedTypeForEnumStorage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1641,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1641,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1641,
            ),
            unique_ptr_efeb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test>::internal_new_317e3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_DerivesNamedTypeForEnumStorage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// A .tq declaration matching TestBitFieldStorage(), with a configurable
/// second field.
pub unsafe fn TestBitFieldStruct(ret: *mut basic_string<i8>, bar: *const basic_string<i8>) {
    {
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"\n  @cppScope('TestScalar::Bits')\n  bitfield struct TestBitFields extends uint8 {\n    is_foo: bool: 1 bit;\n    ".as_ptr(), bar);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c"\n  }\n".as_ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            TestBitFieldStorage(t_4.p(), {
                                <basic_string<i8>>::ctor_0(t_5.p(), c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_5.live()
                            });
                            t_4.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test_test_info_() {
    *TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8736_78736);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterDeclaresBitFieldStructFromRecord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1663,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1663,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1663,
            ),
            __Cr_unique_ptr_8736_78736::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test,
                >::internal_new_af66f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromRecord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    TestBitFieldStruct(t_2.p(), {
                        <basic_string<i8>>::ctor_0(t_3.p(), c"bar: uint8: 3 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    TestScalarClass(t_4.p(), {
                        <basic_string<i8>>::ctor_0(t_5.p(), c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    });
                    t_4.live()
                },
            );
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_6.p(),
                        {
                            TestBitFieldStorage(t_7.p(), {
                                <basic_string<i8>>::ctor_0(t_8.p(), c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_8.live()
                            });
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test_test_info_() {
    *TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f876);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterReplacesMatchingBitFieldStruct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1669,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1669,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1669,
            ),
            unique_ptr_f876::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test,
                >::internal_new_2bc03());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterReplacesMatchingBitFieldStruct_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    TestBitFieldStruct(t_2.p(), {
                        <basic_string<i8>>::ctor_0(t_3.p(), c"bar: uint8: 2 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    TestScalarClass(t_4.p(), {
                        <basic_string<i8>>::ctor_0(t_5.p(), c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    });
                    t_4.live()
                },
            );
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_6.p(),
                        {
                            TestBitFieldStorage(t_7.p(), {
                                <basic_string<i8>>::ctor_0(t_8.p(), c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_8.live()
                            });
                            t_7.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_6.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(
                        t_9.p(),
                        c".tq field \"bar: uint8: 2 bit at 1\" differs from C++ field \"bar: uint8: 3 bit at 1\""
                            .as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_9.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test_test_info_() {
    *TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_872d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterRejectsMismatchedBitFieldStruct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1676,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1676,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1676,
            ),
            unique_ptr_872d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test,
                >::internal_new_95bb6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterRejectsMismatchedBitFieldStruct_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test_vtable {
        destroy: TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    TestBitFieldStruct(t_2.p(), {
                        <basic_string<i8>>::ctor_0(t_3.p(), c"bar: uint8: 3 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    TestScalarClass(t_4.p(), {
                        <basic_string<i8>>::ctor_0(t_5.p(), c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    });
                    t_4.live()
                },
            );
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_6.p(),
                        {
                            TestBitFieldStorage(t_7.p(), {
                                <basic_string<i8>>::ctor_0(t_8.p(), c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_8.live()
                            });
                            t_7.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_6.live()
                },
                /* use_cpp_layouts= */ false,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test_test_info_() {
    *TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0532);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VerifierAcceptsMatchingBitFieldStruct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1686,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1686,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1686,
            ),
            unique_ptr_0532::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test,
                >::internal_new_12aaf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_VerifierAcceptsMatchingBitFieldStruct_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test_vtable {
        destroy: TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    TestBitFieldStruct(t_2.p(), {
                        <basic_string<i8>>::ctor_0(t_3.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    TestScalarClass(t_4.p(), {
                        <basic_string<i8>>::ctor_0(t_5.p(), c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    });
                    t_4.live()
                },
            );
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_6.p(),
                        {
                            TestBitFieldStorage(t_7.p(), {
                                <basic_string<i8>>::ctor_0(t_8.p(), c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_8.live()
                            });
                            t_7.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_6.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    <basic_string<i8>>::ctor_0(
                        t_9.p(),
                        c"C++ declares 2 bit field(s), Torque has 1".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_9.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test_test_info_() {
    *TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_83ff_b83ff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VerifierRejectsBitFieldCountMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1693,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1693,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1693,
            ),
            __Cr_unique_ptr_83ff_b83ff::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test,
                >::internal_new_d273f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_VerifierRejectsBitFieldCountMismatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test_vtable {
        destroy: TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    TestBitFieldStruct(t_2.p(), {
                        <basic_string<i8>>::ctor_0(t_3.p(), c"baz: uint8: 3 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    TestScalarClass(t_4.p(), {
                        <basic_string<i8>>::ctor_0(t_5.p(), c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    });
                    t_4.live()
                },
            );
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_6.p(),
                        {
                            TestBitFieldStorage(t_7.p(), {
                                <basic_string<i8>>::ctor_0(t_8.p(), c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_8.live()
                            });
                            t_7.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_6.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    <basic_string<i8>>::ctor_0(
                        t_9.p(),
                        c"C++ bit field 1 is bar, Torque declares baz".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_9.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test_test_info_() {
    *TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c060);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VerifierRejectsBitFieldNameMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1700,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1700,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1700,
            ),
            unique_ptr_c060::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test,
                >::internal_new_7ad7a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_VerifierRejectsBitFieldNameMismatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test_vtable {
        destroy: TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    TestBitFieldStruct(t_2.p(), {
                        <basic_string<i8>>::ctor_0(t_3.p(), c"bar: uint8: 2 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    TestScalarClass(t_4.p(), {
                        <basic_string<i8>>::ctor_0(t_5.p(), c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    });
                    t_4.live()
                },
            );
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_6.p(),
                        {
                            TestBitFieldStorage(t_7.p(), {
                                <basic_string<i8>>::ctor_0(t_8.p(), c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_8.live()
                            });
                            t_7.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_6.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    <basic_string<i8>>::ctor_0(
                        t_9.p(),
                        c"3 bit(s) at 1 in C++, 2 at 1 in Torque".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_9.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test_test_info_() {
    *TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f1ec);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VerifierRejectsBitFieldWidthMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1708,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1708,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1708,
            ),
            unique_ptr_f1ec::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test,
                >::internal_new_dde67());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_VerifierRejectsBitFieldWidthMismatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test_vtable {
        destroy: TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Same size and category, but the Torque field is a plain integer.
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"uint8".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            TestBitFieldStorage(t_4.p(), {
                                <basic_string<i8>>::ctor_0(t_5.p(), c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_5.live()
                            });
                            t_4.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    <basic_string<i8>>::ctor_0(
                        t_6.p(),
                        c"a bit field group in C++, uint8 in Torque".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_6.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test_test_info_() {
    *TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_496f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VerifierRejectsNonBitFieldTorqueType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1716,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1716,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1716,
            ),
            unique_ptr_496f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test,
                >::internal_new_4d8fe());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_VerifierRejectsNonBitFieldTorqueType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test_vtable {
        destroy: TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // The Torque struct is not named after the C++ group (MapBits1 for
        // Map::Bits1).
        let mut source = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            TestBitFieldStruct(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"bar: uint8: 3 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(&raw mut source, t_1.live(), {
                TestScalarClass(t_3.p(), {
                    <basic_string<i8>>::ctor_0(t_4.p(), c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
                t_3.live()
            });
        }
        let _source = rt::guard(&raw mut source);
        let mut pos: usize = 0;
        while {
            pos = <basic_string<i8>>::find_i8_ptr_usize_const(&raw const source, c"TestBitFields".as_ptr(), 0);
            pos
        } != usize::MAX
        {
            {
                rt::temp!(t_5, basic_string<i8>);
                <basic_string<i8>>::replace(
                    &raw mut source,
                    pos,
                    <basic_string<i8>>::__Cr_size_const_a6eef({
                        <basic_string<i8>>::ctor_0(t_5.p(), c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    }),
                    c"OtherBits".as_ptr(),
                );
            }
        }
        {
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            TestScalarJson(
                t_6.p(),
                {
                    TestBitFieldStorage(t_7.p(), {
                        <basic_string<i8>>::ctor_0(t_8.p(), c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_8.live()
                    });
                    t_7.live()
                },
                1,
                std::ptr::null::<i8>(),
            );
            ExpectFailingLayoutCompilation(&raw const source, t_6.live(), /* use_cpp_layouts= */ false, {
                <basic_string<i8>>::ctor_0(
                    t_9.p(),
                    c"the C++ bit field group is Test::BitFields, Torque uses OtherBits".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_9.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test_test_info_() {
    *TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1e64_d1e64);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VerifierRejectsBitFieldStructNameMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1723,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1723,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1723,
            ),
            __Cr_unique_ptr_1e64_d1e64::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test,
                >::internal_new_83d59());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_VerifierRejectsBitFieldStructNameMismatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// The class-scoped enum TestScalar::Mode, named in Torque by dropping the
/// "::".
pub unsafe fn TestModeEnum(ret: *mut basic_string<i8>, name: *const basic_string<i8>) {
    {
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"extern enum ".as_ptr(), name);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            ret,
            t_1.live(),
            c" extends uint8 constexpr 'TestScalar::Mode' { kA, kB }\n".as_ptr(),
        );
    }
}

/// TestBitFieldStorage() with a bit of type TestScalar::Mode in place of bar.
pub unsafe fn TestModeBitFieldStorage(ret: *mut basic_string<i8>) {
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"ModeBit\", \"type\": \"TestScalar::Mode\", \"offset\": 1, \"num_bits\": 1}".as_ptr(), rt::zeroed!(allocator<i8>));
        TestBitFieldStorage(ret, t_1.live());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    TestModeEnum(t_2.p(), {
                        <basic_string<i8>>::ctor_0(t_3.p(), c"TestScalarMode".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    TestScalarClass(t_4.p(), {
                        <basic_string<i8>>::ctor_0(t_5.p(), c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    });
                    t_4.live()
                },
            );
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_6.p(),
                        {
                            TestModeBitFieldStorage(t_7.p());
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test_test_info_() {
    *TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b8d1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterDerivesClassScopedEnumBitFieldType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1753,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1753,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1753,
            ),
            unique_ptr_b8d1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test,
                >::internal_new_84a12());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterDerivesClassScopedEnumBitFieldType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_2.p(),
                        {
                            TestModeEnum(t_3.p(), {
                                <basic_string<i8>>::ctor_0(
                                    t_4.p(),
                                    c"TestScalarMode".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_4.live()
                            });
                            t_3.live()
                        },
                        {
                            TestBitFieldStruct(t_5.p(), {
                                <basic_string<i8>>::ctor_0(
                                    t_6.p(),
                                    c"mode: TestScalarMode: 1 bit;".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_6.live()
                            });
                            t_5.live()
                        },
                    );
                    t_2.live()
                },
                {
                    TestScalarClass(t_7.p(), {
                        <basic_string<i8>>::ctor_0(t_8.p(), c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_8.live()
                    });
                    t_7.live()
                },
            );
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_9.p(),
                        {
                            TestModeBitFieldStorage(t_10.p());
                            t_10.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_9.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test_test_info_() {
    *TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_de7f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterReplacesBitFieldStructWithClassScopedEnum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1760,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1760,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1760,
            ),
            unique_ptr_de7f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test,
                >::internal_new_86650());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterReplacesBitFieldStructWithClassScopedEnum_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    TestModeEnum(t_2.p(), {
                        <basic_string<i8>>::ctor_0(t_3.p(), c"TestMode".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    TestScalarClass(t_4.p(), {
                        <basic_string<i8>>::ctor_0(t_5.p(), c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    });
                    t_4.live()
                },
            );
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_6.p(),
                        {
                            TestModeBitFieldStorage(t_7.p());
                            t_7.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_6.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(
                        t_8.p(),
                        c"cannot find \"TestScalarMode\"".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_8.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test_test_info_() {
    *TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b225_1b225);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterRejectsEnumNotNamedAfterCppType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1768,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1768,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1768,
            ),
            __Cr_unique_ptr_b225_1b225::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test,
                >::internal_new_4f7ac());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterRejectsEnumNotNamedAfterCppType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_AcceptsBitFieldNamedType_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_AcceptsBitFieldNamedType_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_AcceptsBitFieldNamedType_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_AcceptsBitFieldNamedType_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_AcceptsBitFieldNamedType_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_AcceptsBitFieldNamedType_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_AcceptsBitFieldNamedType_Test),
    pub Setup:
        unsafe fn(*mut TorqueLayoutLoader_AcceptsBitFieldNamedType_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_AcceptsBitFieldNamedType_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_AcceptsBitFieldNamedType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_AcceptsBitFieldNamedType_Test_vtable {
        destroy: TorqueLayoutLoader_AcceptsBitFieldNamedType_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_AcceptsBitFieldNamedType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_AcceptsBitFieldNamedType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_AcceptsBitFieldNamedType_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = true;
            *(&raw mut t_1 as *mut bool).add(1) = false;
            let range_1 = initializer_list::<bool> { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for use_cpp_layouts in rt::values(range_1.begin(), range_1.end()) {
                {
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_2.p(),
                        {
                            TestBitFieldStruct(t_3.p(), {
                                <basic_string<i8>>::ctor_0(
                                    t_4.p(),
                                    c"type: uint8: 3 bit;".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_4.live()
                            });
                            t_3.live()
                        },
                        {
                            TestScalarClass(t_5.p(), {
                                <basic_string<i8>>::ctor_0(
                                    t_6.p(),
                                    c"TestBitFields".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_6.live()
                            });
                            t_5.live()
                        },
                    );
                    ExpectSuccessfulLayoutCompilation(
                        t_2.live(),
                        {
                            TestScalarJson(
                                t_7.p(),
                                {
                                    TestBitFieldStorage(t_8.p(), {
                                        <basic_string<i8>>::ctor_0(t_9.p(), c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"TypeBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t_9.live()
                                    });
                                    t_8.live()
                                },
                                1,
                                std::ptr::null::<i8>(),
                            );
                            t_7.live()
                        },
                        use_cpp_layouts,
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_AcceptsBitFieldNamedType_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_AcceptsBitFieldNamedType_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_AcceptsBitFieldNamedType_Test_test_info_() {
    *TorqueLayoutLoader_AcceptsBitFieldNamedType_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9571);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AcceptsBitFieldNamedType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1775,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1775,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1775,
            ),
            unique_ptr_9571::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_AcceptsBitFieldNamedType_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_AcceptsBitFieldNamedType_Test>::internal_new_d27de(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_AcceptsBitFieldNamedType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // TestBase has no Torque declaration. Import its fields into TestScalar,
        // including the bitfield struct used by value_.
        let t = kTaggedSize as usize;
        rt::local!(json, stringstream);
        stringstream::ctor(json);
        let _json = rt::guard(json);
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr((json as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"{\"schema_version\": 1, ".as_ptr()), {
                TestConfig(t_1.p());
                t_1.live()
            }), c"\"classes\": [".as_ptr()), c"{\"cpp_name\": \"v8::internal::TestBase\", ".as_ptr()), c"\"base\": \"v8::internal::HeapObject\", \"base_size\": ".as_ptr()), t), c", \"size\": ".as_ptr()), t + 1), c", \"alignment\": ".as_ptr()), t), c", \"fields\": [{\"cpp_name\": \"value_\", \"offset\": ".as_ptr()), t), c", \"size\": 1, \"storage\": ".as_ptr()), {
                TestBitFieldStorage(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 1, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                });
                t_2.live()
            }), c"}]}, ".as_ptr()), c"{\"cpp_name\": \"v8::internal::TestScalar\", ".as_ptr()), c"\"base\": \"v8::internal::TestBase\", \"base_size\": ".as_ptr()), t + 1), c", \"size\": ".as_ptr()), t + 2), c", \"alignment\": ".as_ptr()), t), c", \"fields\": [{\"cpp_name\": \"other_\", \"offset\": ".as_ptr()), t + 1), c", \"size\": 1, \"storage\": {\"kind\": \"int\", \"width\": 1, ".as_ptr()), c"\"signed\": false}}]}]}".as_ptr());
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_4.p(), c"\n  @cppObjectLayoutDefinition\n  extern class TestScalar extends HeapObject {\n    value: TestBitFields;\n    other: uint8;\n  }\n".as_ptr(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulLayoutCompilation(
                t_4.live(),
                {
                    stringstream::str__const(t_5.p(), json);
                    t_5.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test_test_info_() {
    *TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8eea);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterDeclaresBitFieldStructFromCppOnlyBase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1791,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1791,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1791,
            ),
            unique_ptr_8eea::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test,
                >::internal_new_4a72c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterDeclaresBitFieldStructFromCppOnlyBase_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub unsafe fn TestSmiBitFieldStorage(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor_0(ret, c"{\"kind\": \"smi_bitfield\", \"name\": \"TestFlags\", \"bits\": [{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"CountBits\", \"type\": \"uint32_t\", \"offset\": 1, \"num_bits\": 30}]}".as_ptr(), rt::zeroed!(allocator<i8>));
}

pub unsafe fn TestSmiBitFieldStruct(ret: *mut basic_string<i8>, count: *const basic_string<i8>) {
    {
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"\n  @cppScope('TestScalar::Flags')\n  bitfield struct TestFlags extends uint31 {\n    is_foo: bool: 1 bit;\n    ".as_ptr(), count);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c"\n  }\n".as_ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"SmiTagged<TestFlags>".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            TestSmiBitFieldStorage(t_4.p());
                            t_4.live()
                        },
                        kTaggedSize as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test_test_info_() {
    *TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_89a5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterDeclaresSmiBitFieldStructFromRecord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1839,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1839,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1839,
            ),
            unique_ptr_89a5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test,
                >::internal_new_b4c79());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterDeclaresSmiBitFieldStructFromRecord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    TestSmiBitFieldStruct(t_2.p(), {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"count: uint32: 30 bit;".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    TestScalarClass(t_4.p(), {
                        <basic_string<i8>>::ctor_0(
                            t_5.p(),
                            c"SmiTagged<TestFlags>".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_5.live()
                    });
                    t_4.live()
                },
            );
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_6.p(),
                        {
                            TestSmiBitFieldStorage(t_7.p());
                            t_7.live()
                        },
                        kTaggedSize as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_6.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test_test_info_() {
    *TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e800);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterReplacesMatchingSmiBitFieldStruct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1846,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1846,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1846,
            ),
            unique_ptr_e800::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test,
                >::internal_new_59b96());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterReplacesMatchingSmiBitFieldStruct_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(source, basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"count: uint32: 30 bit;".as_ptr(), rt::zeroed!(allocator<i8>));
            TestSmiBitFieldStruct(source, t_1.live());
        }
        let _source = rt::guard(source);
        let pos = <basic_string<i8>>::find_i8_ptr_usize_const(source, c"uint31".as_ptr(), 0);
        let _cmp = CmpNEImpl_usize_usize(pos, usize::MAX);
        rt::check!(_cmp, V8_Fatal, c"pos != std::string::npos");
        <basic_string<i8>>::replace(source, pos, 6, c"uint32".as_ptr());
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref(t_2.p(), source, {
                TestScalarClass(t_3.p(), {
                    <basic_string<i8>>::ctor_0(t_4.p(), c"SmiTagged<TestFlags>".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
                t_3.live()
            });
            ExpectFailingLayoutCompilation(
                t_2.live(),
                {
                    TestScalarJson(
                        t_5.p(),
                        {
                            TestSmiBitFieldStorage(t_6.p());
                            t_6.live()
                        },
                        kTaggedSize as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_5.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(
                        t_7.p(),
                        c".tq extends uint32, C++ uint31".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_7.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test_test_info_() {
    *TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8c8c_f8c8c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterRejectsSmiBitFieldStructWithWrongParent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1853,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1853,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1853,
            ),
            __Cr_unique_ptr_8c8c_f8c8c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test,
                >::internal_new_ce4ce());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterRejectsSmiBitFieldStructWithWrongParent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test_vtable {
        destroy: TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    TestSmiBitFieldStruct(t_2.p(), {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"count: uint32: 30 bit;".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    TestScalarClass(t_4.p(), {
                        <basic_string<i8>>::ctor_0(
                            t_5.p(),
                            c"SmiTagged<TestFlags>".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_5.live()
                    });
                    t_4.live()
                },
            );
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_6.p(),
                        {
                            TestSmiBitFieldStorage(t_7.p());
                            t_7.live()
                        },
                        kTaggedSize as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_6.live()
                },
                /* use_cpp_layouts= */ false,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test_test_info_() {
    *TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_728c_f728c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VerifierAcceptsMatchingSmiBitFieldStruct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1864,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1864,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1864,
            ),
            __Cr_unique_ptr_728c_f728c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test,
                >::internal_new_2da8b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_VerifierAcceptsMatchingSmiBitFieldStruct_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test_vtable {
        destroy: TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    TestSmiBitFieldStruct(t_2.p(), {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"count: uint32: 29 bit;".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    TestScalarClass(t_4.p(), {
                        <basic_string<i8>>::ctor_0(
                            t_5.p(),
                            c"SmiTagged<TestFlags>".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_5.live()
                    });
                    t_4.live()
                },
            );
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_6.p(),
                        {
                            TestSmiBitFieldStorage(t_7.p());
                            t_7.live()
                        },
                        kTaggedSize as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_6.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    <basic_string<i8>>::ctor_0(
                        t_8.p(),
                        c"30 bit(s) at 1 in C++, 29 at 1 in Torque".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_8.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test_test_info_() {
    *TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9579);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VerifierRejectsSmiBitFieldWidthMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1871,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1871,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1871,
            ),
            unique_ptr_9579::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test,
                >::internal_new_c0ace());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_VerifierRejectsSmiBitFieldWidthMismatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test_vtable {
        destroy: TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    TestSmiBitFieldStruct(t_2.p(), {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"count: uint32: 30 bit;".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    TestScalarClass(t_4.p(), {
                        <basic_string<i8>>::ctor_0(t_5.p(), c"Smi".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    });
                    t_4.live()
                },
            );
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_6.p(),
                        {
                            TestSmiBitFieldStorage(t_7.p());
                            t_7.live()
                        },
                        kTaggedSize as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_6.live()
                },
                /* use_cpp_layouts= */ false,
                {
                    <basic_string<i8>>::ctor_0(
                        t_8.p(),
                        c"a bit field group in a Smi in C++, Smi in Torque".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_8.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test_test_info_() {
    *TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad0d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VerifierRejectsSmiBitFieldWithoutSmiTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1879,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1879,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1879,
            ),
            unique_ptr_ad0d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test,
                >::internal_new_230fd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_VerifierRejectsSmiBitFieldWithoutSmiTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_AcceptsBitFieldGap_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_AcceptsBitFieldGap_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_AcceptsBitFieldGap_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_AcceptsBitFieldGap_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_AcceptsBitFieldGap_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_AcceptsBitFieldGap_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_AcceptsBitFieldGap_Test),
    pub Setup: unsafe fn(*mut TorqueLayoutLoader_AcceptsBitFieldGap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_AcceptsBitFieldGap_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_AcceptsBitFieldGap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_AcceptsBitFieldGap_Test_vtable {
        destroy: TorqueLayoutLoader_AcceptsBitFieldGap_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_AcceptsBitFieldGap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_AcceptsBitFieldGap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_AcceptsBitFieldGap_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            TestBitFieldStorage(t_4.p(), {
                                <basic_string<i8>>::ctor_0(t_5.p(), c"{\"cpp_name\": \"IsFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}, {\"cpp_name\": \"BarBits\", \"type\": \"uint8_t\", \"offset\": 2, \"num_bits\": 3}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_5.live()
                            });
                            t_4.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_AcceptsBitFieldGap_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_AcceptsBitFieldGap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_AcceptsBitFieldGap_Test_test_info_() {
    *TorqueLayoutLoader_AcceptsBitFieldGap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1006_51006);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AcceptsBitFieldGap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1887,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1887,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1887,
            ),
            __Cr_unique_ptr_1006_51006::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_AcceptsBitFieldGap_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_AcceptsBitFieldGap_Test>::internal_new_24e8d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_AcceptsBitFieldGap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test_vtable {
        destroy: TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // The C++ alias name must be one Torque's naming rule can produce.
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            TestBitFieldStorage(t_4.p(), {
                                <basic_string<i8>>::ctor_0(
                                    t_5.p(),
                                    c"{\"cpp_name\": \"isFooBit\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}"
                                        .as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_5.live()
                            });
                            t_4.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(
                        t_6.p(),
                        c"cannot be derived from a Torque field name".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_6.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test_test_info_() {
    *TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7a0a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectsBitFieldNameThatDoesNotRoundTrip".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1899,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1899,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1899,
            ),
            unique_ptr_7a0a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test,
                >::internal_new_6d113());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_RejectsBitFieldNameThatDoesNotRoundTrip_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test_vtable {
        destroy: TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // "Bits" suffix on a single bit.
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"TestBitFields".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            TestBitFieldStorage(t_4.p(), {
                                <basic_string<i8>>::ctor_0(t_5.p(), c"{\"cpp_name\": \"IsFooBits\", \"type\": \"bool\", \"offset\": 0, \"num_bits\": 1}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_5.live()
                            });
                            t_4.live()
                        },
                        1,
                        std::ptr::null::<i8>(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(
                        t_6.p(),
                        c"does not end in \"Bit\"".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_6.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test_test_info_() {
    *TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cf3d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectsBitFieldNameWithoutTheExpectedSuffix".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1910,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1910,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1910,
            ),
            unique_ptr_cf3d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test,
                >::internal_new_fb2f7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_RejectsBitFieldNameWithoutTheExpectedSuffix_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_DerivesWrappedPointerTypes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_DerivesWrappedPointerTypes_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_DerivesWrappedPointerTypes_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_DerivesWrappedPointerTypes_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_DerivesWrappedPointerTypes_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_DerivesWrappedPointerTypes_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_DerivesWrappedPointerTypes_Test),
    pub Setup:
        unsafe fn(*mut TorqueLayoutLoader_DerivesWrappedPointerTypes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_DerivesWrappedPointerTypes_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_DerivesWrappedPointerTypes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_DerivesWrappedPointerTypes_Test_vtable {
        destroy: TorqueLayoutLoader_DerivesWrappedPointerTypes_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_DerivesWrappedPointerTypes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_DerivesWrappedPointerTypes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_DerivesWrappedPointerTypes_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"ExternalPointer".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_4.p(),
                                c"{\"kind\": \"external_pointer\", \"tag\": \"kTestTag\"}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        kExternalPointerSlotSize as usize,
                        std::ptr::null::<i8>(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_DerivesWrappedPointerTypes_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_DerivesWrappedPointerTypes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_DerivesWrappedPointerTypes_Test_test_info_() {
    *TorqueLayoutLoader_DerivesWrappedPointerTypes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d99c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DerivesWrappedPointerTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1921,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1921,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1921,
            ),
            unique_ptr_d99c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_DerivesWrappedPointerTypes_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_DerivesWrappedPointerTypes_Test>::internal_new_dd620(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_DerivesWrappedPointerTypes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsUnknownStorageKind_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsUnknownStorageKind_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_RejectsUnknownStorageKind_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_RejectsUnknownStorageKind_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_RejectsUnknownStorageKind_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_RejectsUnknownStorageKind_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_RejectsUnknownStorageKind_Test),
    pub Setup:
        unsafe fn(*mut TorqueLayoutLoader_RejectsUnknownStorageKind_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_RejectsUnknownStorageKind_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_RejectsUnknownStorageKind_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_RejectsUnknownStorageKind_Test_vtable {
        destroy: TorqueLayoutLoader_RejectsUnknownStorageKind_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_RejectsUnknownStorageKind_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_RejectsUnknownStorageKind_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_RejectsUnknownStorageKind_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"uint32".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_4.p(),
                                c"{\"kind\": \"quantum\"}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        4,
                        std::ptr::null::<i8>(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(t_5.p(), c"unknown storage kind".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_RejectsUnknownStorageKind_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_RejectsUnknownStorageKind_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_RejectsUnknownStorageKind_Test_test_info_() {
    *TorqueLayoutLoader_RejectsUnknownStorageKind_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2e0e_72e0e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectsUnknownStorageKind".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1929,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1929,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1929,
            ),
            __Cr_unique_ptr_2e0e_72e0e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_RejectsUnknownStorageKind_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_RejectsUnknownStorageKind_Test>::internal_new_3b704(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_RejectsUnknownStorageKind_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsUnknownAnnotation_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsUnknownAnnotation_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_RejectsUnknownAnnotation_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_RejectsUnknownAnnotation_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_RejectsUnknownAnnotation_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_RejectsUnknownAnnotation_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_RejectsUnknownAnnotation_Test),
    pub Setup:
        unsafe fn(*mut TorqueLayoutLoader_RejectsUnknownAnnotation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_RejectsUnknownAnnotation_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_RejectsUnknownAnnotation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_RejectsUnknownAnnotation_Test_vtable {
        destroy: TorqueLayoutLoader_RejectsUnknownAnnotation_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_RejectsUnknownAnnotation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_RejectsUnknownAnnotation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_RejectsUnknownAnnotation_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"uint32".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_4.p(),
                                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        4,
                        c"[{\"name\": \"V8_TQ_BOGUS\"}]".as_ptr(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(
                        t_5.p(),
                        c"unknown annotation V8_TQ_BOGUS".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_5.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_RejectsUnknownAnnotation_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_RejectsUnknownAnnotation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_RejectsUnknownAnnotation_Test_test_info_() {
    *TorqueLayoutLoader_RejectsUnknownAnnotation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_35f9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectsUnknownAnnotation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1935,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1935,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1935,
            ),
            unique_ptr_35f9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_RejectsUnknownAnnotation_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_RejectsUnknownAnnotation_Test>::internal_new_f3789(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_RejectsUnknownAnnotation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test_vtable {
        destroy: TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"uint32".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_4.p(),
                                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        4,
                        c"[{\"name\": \"V8_TQ_CONST\", \"arg\": \"x\"}]".as_ptr(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(
                        t_5.p(),
                        c"V8_TQ_CONST takes no argument".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_5.live()
                },
            );
        }
        {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            TestScalarClass(t_6.p(), {
                <basic_string<i8>>::ctor_0(t_7.p(), c"uint32".as_ptr(), rt::zeroed!(allocator<i8>));
                t_7.live()
            });
            ExpectFailingLayoutCompilation(
                t_6.live(),
                {
                    TestScalarJson(
                        t_8.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_9.p(),
                                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_9.live()
                        },
                        4,
                        c"[{\"name\": \"V8_TQ_NAME\"}]".as_ptr(),
                    );
                    t_8.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(
                        t_10.p(),
                        c"V8_TQ_NAME needs an argument".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_10.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test_test_info_() {
    *TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8be2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectsAnnotationWithWrongArity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1943,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1943,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1943,
            ),
            unique_ptr_8be2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test>::internal_new_b6397(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_RejectsAnnotationWithWrongArity_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test_vtable {
        destroy: TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Tail length annotations belong on the class, not on a field.
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"uint32".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_4.p(),
                                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        4,
                        c"[{\"name\": \"V8_TQ_TAIL_LENGTH\", \"arg\": \"length\"}]".as_ptr(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(
                        t_5.p(),
                        c"V8_TQ_TAIL_LENGTH is not allowed here".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_5.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test_test_info_() {
    *TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_671d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectsAnnotationOnTheWrongDeclaration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1956,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1956,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1956,
            ),
            unique_ptr_671d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test,
                >::internal_new_bb80b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_RejectsAnnotationOnTheWrongDeclaration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test),
    pub Setup: unsafe fn(
        *mut TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test_vtable {
        destroy: TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"uint32".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectFailingLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_4.p(),
                                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        4,
                        c"[{\"name\": \"V8_TQ_RELAXED\"}, {\"name\": \"V8_TQ_ACQ_REL\"}]".as_ptr(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
                {
                    <basic_string<i8>>::ctor_0(t_5.p(), c"on the same member".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test_test_info_() {
    *TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_badf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectsConflictingSynchronizationAnnotations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1965,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1965,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1965,
            ),
            unique_ptr_badf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test>,
                >(TestFactoryImpl::<
                    TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test,
                >::internal_new_4dc07());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_RejectsConflictingSynchronizationAnnotations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_AppliesFieldNameAnnotation_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_AppliesFieldNameAnnotation_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_AppliesFieldNameAnnotation_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_AppliesFieldNameAnnotation_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_AppliesFieldNameAnnotation_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_AppliesFieldNameAnnotation_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_AppliesFieldNameAnnotation_Test),
    pub Setup:
        unsafe fn(*mut TorqueLayoutLoader_AppliesFieldNameAnnotation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_AppliesFieldNameAnnotation_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_AppliesFieldNameAnnotation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_AppliesFieldNameAnnotation_Test_vtable {
        destroy: TorqueLayoutLoader_AppliesFieldNameAnnotation_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_AppliesFieldNameAnnotation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_AppliesFieldNameAnnotation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_AppliesFieldNameAnnotation_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            TestScalarClass(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"renamed: uint32".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestScalarJson(
                        t_3.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_4.p(),
                                c"{\"kind\": \"int\", \"width\": 4, \"signed\": false}".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        4,
                        c"[{\"name\": \"V8_TQ_NAME\", \"arg\": \"renamed\"}]".as_ptr(),
                    );
                    t_3.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_AppliesFieldNameAnnotation_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_AppliesFieldNameAnnotation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_AppliesFieldNameAnnotation_Test_test_info_() {
    *TorqueLayoutLoader_AppliesFieldNameAnnotation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6974);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AppliesFieldNameAnnotation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1974,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1974,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1974,
            ),
            unique_ptr_6974::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_AppliesFieldNameAnnotation_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_AppliesFieldNameAnnotation_Test>::internal_new_94c48(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_AppliesFieldNameAnnotation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterAppliesNamedExtent_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueLayoutLoader_ImporterAppliesNamedExtent_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueLayoutLoader_ImporterAppliesNamedExtent_Test),
    pub delete: unsafe fn(*mut TorqueLayoutLoader_ImporterAppliesNamedExtent_Test),
    pub SetUp: unsafe fn(*mut TorqueLayoutLoader_ImporterAppliesNamedExtent_Test),
    pub TearDown: unsafe fn(*mut TorqueLayoutLoader_ImporterAppliesNamedExtent_Test),
    pub TestBody: unsafe fn(*mut TorqueLayoutLoader_ImporterAppliesNamedExtent_Test),
    pub Setup:
        unsafe fn(*mut TorqueLayoutLoader_ImporterAppliesNamedExtent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueLayoutLoader_ImporterAppliesNamedExtent_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueLayoutLoader_ImporterAppliesNamedExtent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueLayoutLoader_ImporterAppliesNamedExtent_Test_vtable {
        destroy: TorqueLayoutLoader_ImporterAppliesNamedExtent_Test::dtor,
        delete: |p0| unsafe {
            TorqueLayoutLoader_ImporterAppliesNamedExtent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueLayoutLoader_ImporterAppliesNamedExtent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueLayoutLoader_ImporterAppliesNamedExtent_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // The extent expression comes from V8_TQ_EXTENT_NAME through the
        // expression parser; the class size stays dynamic in Torque, so the
        // verifier checks that the array spans from the header to sizeof.
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), *kTestLayoutNamedExtentClass.p(), rt::zeroed!(allocator<i8>));
            ExpectSuccessfulLayoutCompilation(
                t_1.live(),
                {
                    TestNamedExtentJson(t_2.p());
                    t_2.live()
                },
                /* use_cpp_layouts= */ true,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const TorqueLayoutLoader_ImporterAppliesNamedExtent_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueLayoutLoader_ImporterAppliesNamedExtent_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TorqueLayoutLoader_ImporterAppliesNamedExtent_Test_test_info_() {
    *TorqueLayoutLoader_ImporterAppliesNamedExtent_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3b91);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TorqueLayoutLoader".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImporterAppliesNamedExtent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1982,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1982,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-unittest.cc".as_ptr(),
                1982,
            ),
            unique_ptr_3b91::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueLayoutLoader_ImporterAppliesNamedExtent_Test>>(
                    TestFactoryImpl::<TorqueLayoutLoader_ImporterAppliesNamedExtent_Test>::internal_new_bd0b9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueLayoutLoader_ImporterAppliesNamedExtent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
