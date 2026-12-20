// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regexp/regexp-unittest.cc

use crate::imports::{
    add, add_i32, closeOver, contains, ctor_i32, ctor_i32_i32, getRoot, icu_78_ctor_UnicodeSet_ref_8a0f8,
    icu_78_ctor_cbc22, op_eq_UnicodeSet_ref, strcmp, toUpper, u_foldCase_78,
};
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_local_handle::{
    HandleScope, Local_Context, Local_Object, Local_RegExp, Local_String_, Local_Value, MaybeLocal_ObjectTemplate,
    MaybeLocal_RegExp, MaybeLocal_String_, MaybeLocal_Value,
};
use crate::include::v8_maybe::{Maybe_bool, Maybe_i32};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{
    Global_Context, PersistentBase_Context, PersistentBase_RegExp, PersistentBase_String_,
};
use crate::include::v8_primitive::{
    String__ExternalOneByteStringResource, String__ExternalStringResource, String__ExternalStringResourceBase,
    String__ExternalStringResourceBase_SharedMemoryUsageRecorder, String__Utf8Value, new_string_type,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::RegisterState;
use crate::include::v8_value::Value;
use crate::lib::__atomic::atomic::{__atomic_base_bool_0, atomic_bool};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uset::USET_SIMPLE_CASE_INSENSITIVE;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_bool_bool, CmpEQImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::platform::platform::{OS, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_vector::SmallVector_CharacterRange_8;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{OneByteVector, Vector_CharacterRange, Vector_const_i8, Vector_const_u16};
use crate::src::codegen::label::Label;
use crate::src::common::globals::{allocation_type, kTaggedAligned, new_js_object_type};
use crate::src::copies::base::flags::{Flags, base_Flags_Flag_u32_bca5a};
use crate::src::copies::base::logging::{
    CmpEQImpl_CodeKind_CodeKind, CmpEQImpl_Tagged_Map_ref_d225, CmpEQImpl_i32_u32, CmpEQImpl_u32_u32, CmpLTImpl_u32_u32,
};
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::execution::frames::{StackFrameIteratorBase, StackFrameIteratorForProfilerForTesting};
use crate::src::execution::isolate::{Isolate, Isolate_PauseApiInterruptScopeForTesting};
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_Code, DirectHandle_JSFunction, DirectHandle_JSRegExp, DirectHandle_Object, DirectHandle_RegExpData,
    DirectHandle_RegExpMatchInfo, DirectHandle_String_, DirectHandle_TrustedByteArray, DirectHandle_TrustedFixedArray,
    Handle_ByteArray, Handle_JSRegExp, Handle_String_,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_JSRegExp_JSObject_Handle, Cast_SeqOneByteString_20ca, Cast_SeqTwoByteString_c239,
    TrustedCast_IrRegExpData_2832, TrustedCast_IrRegExpData_RegExpData_Tagged,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{
    PrimitiveArrayBase_ByteArray_u8, PrimitiveArrayBase_TrustedByteArray_4388,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp};
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::oddball_predicates::IsNull;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString, String_};
use crate::src::objects::tagged::{
    Tagged_IrRegExpData, Tagged_JSRegExp, Tagged_Object, Tagged_String_, Tagged_TrustedByteArray,
};
use crate::src::regexp::regexp::{CompileData, RegExp, compilation_target};
use crate::src::regexp::regexp_ast::{
    CharacterRange, CharacterSet, StandardCharacterSet, Tree, Tree_vtable, standard_character_set,
};
use crate::src::regexp::regexp_bytecode_generator::BytecodeGenerator;
use crate::src::regexp::regexp_bytecodes::{Bytecode, Bytecodes, bytecode};
use crate::src::regexp::regexp_compiler::{Compiler, QuickCheckDetails, UnicodeRangeSplitter};
use crate::src::regexp::regexp_error::{ErrorString, error};
use crate::src::regexp::regexp_flags::flag;
use crate::src::regexp::regexp_interpreter::IrregexpInterpreter;
use crate::src::regexp::regexp_macro_assembler::{
    NativeRegExpMacroAssembler, NativeRegExpMacroAssembler_Result_, RegExpMacroAssembler, RegExpMacroAssembler_vtable,
    reg_exp_macro_assembler_stack_check_flag,
};
use crate::src::regexp::regexp_nodes::{ChoiceNode, EndNode, Node, Node_vtable, SeqNode, TextNode};
use crate::src::regexp::regexp_parser::Parser;
use crate::src::regexp::special_case::{CaseFolding, CaseFolding_Mode, case_folding_mode};
use crate::src::regexp::x64::regexp_macro_assembler_x64::RegExpMacroAssemblerX64;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::char_predicates::{IsRegExpWord, IsWhiteSpaceOrLineTerminator};
use crate::src::strings::unicode::IsLineTerminator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_list::{ZoneList_CharacterRange, ZoneList_GuardedAlternative};
use crate::test_::common::flag_utils::FlagScope_bool;
use crate::test_::shared::copies::include::v8_persistent_handle::Persistent_String_;
use crate::test_::shared::copies::lib::__vector::vector::vector_vector_i32;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_i32_u8;
use crate::test_::unittests::copies::include::v8_persistent_handle::Persistent_RegExp;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_062f_712_9062f, __Cr_make_unique_590d_712_0590d, __Cr_make_unique_938b_712_e938b,
    __Cr_make_unique_97c3_712_797c3, __Cr_make_unique_b448_712_6b448, __Cr_make_unique_bb7b_712_8bb7b,
    __Cr_make_unique_c35f_712_7c35f, __Cr_make_unique_fed0_712_6fed0, __Cr_unique_ptr_6223_36223,
    __Cr_unique_ptr_64d9_964d9, __Cr_unique_ptr_9737_89737, __Cr_unique_ptr_9ec5_89ec5, __Cr_unique_ptr_b731_6b731,
    __Cr_unique_ptr_cf04_9cf04, __Cr_unique_ptr_e415_c643e11f6aa8e415, __Cr_unique_ptr_ec8b_4ec8b, make_unique_0109,
    make_unique_099e, make_unique_0d28, make_unique_19ac, make_unique_1ad3, make_unique_221e, make_unique_2a7c,
    make_unique_39c7, make_unique_4117, make_unique_47b0, make_unique_5348, make_unique_5417, make_unique_541c,
    make_unique_5a19, make_unique_63c1, make_unique_6a50, make_unique_6ff9, make_unique_78c4, make_unique_7a02,
    make_unique_849f, make_unique_8789, make_unique_9ba3, make_unique_add6, make_unique_bab3, make_unique_be30,
    make_unique_c541, make_unique_c606, make_unique_c768, make_unique_c7cf, make_unique_ce6a, make_unique_d683,
    make_unique_d9e4, make_unique_da7e, make_unique_e349, make_unique_e52a, make_unique_e966, make_unique_f3fe,
    make_unique_f4bb, make_unique_f7c0, make_unique_fb6f, unique_ptr_0b20, unique_ptr_3613, unique_ptr_3659,
    unique_ptr_3bb5, unique_ptr_4227, unique_ptr_43b3, unique_ptr_45e0, unique_ptr_4ffc, unique_ptr_5121,
    unique_ptr_56c1, unique_ptr_66a5, unique_ptr_672f, unique_ptr_6f17, unique_ptr_7925, unique_ptr_8048,
    unique_ptr_8148, unique_ptr_84b8, unique_ptr_8a8f, unique_ptr_8e0f, unique_ptr_8e5f, unique_ptr_960a,
    unique_ptr_9cce, unique_ptr_9d79, unique_ptr_a528, unique_ptr_ab51, unique_ptr_b496, unique_ptr_c6bc,
    unique_ptr_ce68, unique_ptr_d367, unique_ptr_d533, unique_ptr_d869, unique_ptr_dad2, unique_ptr_e493,
    unique_ptr_e83c, unique_ptr_ea4d, unique_ptr_eafc, unique_ptr_eb0f, unique_ptr_f4cc, unique_ptr_f9b5,
    unique_ptr_fca9,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_Node_ptr;
use crate::test_::unittests::copies::lib::array::array_CharacterRange_1;
use crate::test_::unittests::copies::lib::initializer_list::{initializer_list_Mode, initializer_list_Node_ptr};
use crate::test_::unittests::copies::lib::set::set_Node_ptr;
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_Bytecode_Bytecode, CmpEQImpl_Error_Error, CmpNEImpl_Error_Error,
    base_CmpEQImpl_Result__Result__Result__Result__424_670ae, base_CmpEQImpl_Result__Result__Result__Result__424_fe045,
};
use crate::test_::unittests::copies::src::objects::casting::{
    CheckedCast_IrRegExpData_RegExpData_Tagged, TrustedCast_Code_Object_DirectHandle, TrustedCast_TrustedByteArray_e741,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_i32_i32, CmpHelperLE_i32_i32, CmpHelperNE_Node_ptr_mutrtcvoid, CmpHelperNE_i32_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithContext, GetTypeId_TestWithNativeContext, SuiteApiResolver_TestWithContext,
    SuiteApiResolver_TestWithNativeContext, internal_GetTypeId_TestWithIsolate_417_06a64,
    internal_SuiteApiResolver_TestWithIsolate_ac8b2,
};
use crate::test_::unittests::heap::heap_utils::InvokeAtomicMajorGC;
use crate::test_::unittests::test_utils::{
    TestWithContext, TestWithNativeContext, internal_TestWithIsolate, v8_TestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub unsafe fn GetBytecode(bytecode_array: DirectHandle_TrustedByteArray, i: i32) -> Bytecode {
    Bytecodes::FromByte(PrimitiveArrayBase_TrustedByteArray_4388::get(
        bytecode_array.op_arrow().op_arrow().op_arrow() as *const PrimitiveArrayBase_TrustedByteArray_4388,
        i,
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_ConvertFlagsToString_Test {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_ConvertFlagsToString_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithNativeContext_ConvertFlagsToString_Test),
    pub delete: unsafe fn(*mut TestWithNativeContext_ConvertFlagsToString_Test),
    pub SetUp: unsafe fn(*mut TestWithNativeContext_ConvertFlagsToString_Test),
    pub TearDown: unsafe fn(*mut TestWithNativeContext_ConvertFlagsToString_Test),
    pub TestBody: unsafe fn(*mut TestWithNativeContext_ConvertFlagsToString_Test),
    pub Setup:
        unsafe fn(*mut TestWithNativeContext_ConvertFlagsToString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithNativeContext_ConvertFlagsToString_Test_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContext_ConvertFlagsToString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithNativeContext_ConvertFlagsToString_Test_vtable {
        destroy: TestWithNativeContext_ConvertFlagsToString_Test::dtor,
        delete: |p0| unsafe {
            TestWithNativeContext_ConvertFlagsToString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestWithNativeContext_ConvertFlagsToString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithNativeContext_ConvertFlagsToString_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TestWithNativeContext::RunJS_Object(
            this as *mut TestWithNativeContext,
            c"let regexp = new RegExp(/ab+c/ig);".as_ptr(),
        );
        let regexp = DirectHandle_JSRegExp::new_JSRegExp(TestWithNativeContext::RunJS_JSRegExp(
            this as *mut TestWithNativeContext,
            c"regexp".as_ptr(),
        ));
        let flags = DirectHandle_String_::new_String_(TestWithNativeContext::RunJS_String_(
            this as *mut TestWithNativeContext,
            c"regexp.flags".as_ptr(),
        ));
        let converted_flags = JSRegExp::StringFromFlags(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            JSRegExp::flags(regexp.op_arrow().op_arrow().op_arrow()),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::Equals_Isolate_ptr(
                    TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                    flags,
                    converted_flags,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size_: 46,
                        },
                        73,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"String::Equals(isolate(), flags, converted_flags)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const TestWithNativeContext_ConvertFlagsToString_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TestWithNativeContext_ConvertFlagsToString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TestWithNativeContext_ConvertFlagsToString_Test_test_info_() {
    *TestWithNativeContext_ConvertFlagsToString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eafc);
        string::ctor_0(t_1.p(), c"TestWithNativeContext".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConvertFlagsToString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    67,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                67,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                67,
            ),
            unique_ptr_eafc::release({
                *t_4.p() = make_unique_bab3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithNativeContext_ConvertFlagsToString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_ConvertFlagsToStringNoFlags_Test {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_ConvertFlagsToStringNoFlags_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithNativeContext_ConvertFlagsToStringNoFlags_Test),
    pub delete: unsafe fn(*mut TestWithNativeContext_ConvertFlagsToStringNoFlags_Test),
    pub SetUp: unsafe fn(*mut TestWithNativeContext_ConvertFlagsToStringNoFlags_Test),
    pub TearDown: unsafe fn(*mut TestWithNativeContext_ConvertFlagsToStringNoFlags_Test),
    pub TestBody: unsafe fn(*mut TestWithNativeContext_ConvertFlagsToStringNoFlags_Test),
    pub Setup: unsafe fn(
        *mut TestWithNativeContext_ConvertFlagsToStringNoFlags_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithNativeContext_ConvertFlagsToStringNoFlags_Test_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContext_ConvertFlagsToStringNoFlags_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithNativeContext_ConvertFlagsToStringNoFlags_Test_vtable {
        destroy: TestWithNativeContext_ConvertFlagsToStringNoFlags_Test::dtor,
        delete: |p0| unsafe {
            TestWithNativeContext_ConvertFlagsToStringNoFlags_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestWithNativeContext_ConvertFlagsToStringNoFlags_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithNativeContext_ConvertFlagsToStringNoFlags_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TestWithNativeContext::RunJS_Object(
            this as *mut TestWithNativeContext,
            c"let regexp = new RegExp(/ab+c/);".as_ptr(),
        );
        let regexp = DirectHandle_JSRegExp::new_JSRegExp(TestWithNativeContext::RunJS_JSRegExp(
            this as *mut TestWithNativeContext,
            c"regexp".as_ptr(),
        ));
        let flags = DirectHandle_String_::new_String_(TestWithNativeContext::RunJS_String_(
            this as *mut TestWithNativeContext,
            c"regexp.flags".as_ptr(),
        ));
        let converted_flags = JSRegExp::StringFromFlags(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            JSRegExp::flags(regexp.op_arrow().op_arrow().op_arrow()),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::Equals_Isolate_ptr(
                    TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                    flags,
                    converted_flags,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size_: 46,
                        },
                        82,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"String::Equals(isolate(), flags, converted_flags)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const TestWithNativeContext_ConvertFlagsToStringNoFlags_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TestWithNativeContext_ConvertFlagsToStringNoFlags_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TestWithNativeContext_ConvertFlagsToStringNoFlags_Test_test_info_() {
    *TestWithNativeContext_ConvertFlagsToStringNoFlags_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ab51);
        string::ctor_0(t_1.p(), c"TestWithNativeContext".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConvertFlagsToStringNoFlags".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    76,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                76,
            ),
            unique_ptr_ab51::release({
                *t_4.p() = make_unique_19ac();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithNativeContext_ConvertFlagsToStringNoFlags_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_ConvertFlagsToStringAllFlags_Test {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_ConvertFlagsToStringAllFlags_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithNativeContext_ConvertFlagsToStringAllFlags_Test),
    pub delete: unsafe fn(*mut TestWithNativeContext_ConvertFlagsToStringAllFlags_Test),
    pub SetUp: unsafe fn(*mut TestWithNativeContext_ConvertFlagsToStringAllFlags_Test),
    pub TearDown: unsafe fn(*mut TestWithNativeContext_ConvertFlagsToStringAllFlags_Test),
    pub TestBody: unsafe fn(*mut TestWithNativeContext_ConvertFlagsToStringAllFlags_Test),
    pub Setup: unsafe fn(
        *mut TestWithNativeContext_ConvertFlagsToStringAllFlags_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithNativeContext_ConvertFlagsToStringAllFlags_Test_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContext_ConvertFlagsToStringAllFlags_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithNativeContext_ConvertFlagsToStringAllFlags_Test_vtable {
        destroy: TestWithNativeContext_ConvertFlagsToStringAllFlags_Test::dtor,
        delete: |p0| unsafe {
            TestWithNativeContext_ConvertFlagsToStringAllFlags_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestWithNativeContext_ConvertFlagsToStringAllFlags_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithNativeContext_ConvertFlagsToStringAllFlags_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TestWithNativeContext::RunJS_Object(
            this as *mut TestWithNativeContext,
            c"let regexp = new RegExp(/ab+c/dgimsuy);".as_ptr(),
        );
        let regexp = DirectHandle_JSRegExp::new_JSRegExp(TestWithNativeContext::RunJS_JSRegExp(
            this as *mut TestWithNativeContext,
            c"regexp".as_ptr(),
        ));
        let flags = DirectHandle_String_::new_String_(TestWithNativeContext::RunJS_String_(
            this as *mut TestWithNativeContext,
            c"regexp.flags".as_ptr(),
        ));
        let converted_flags = JSRegExp::StringFromFlags(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            JSRegExp::flags(regexp.op_arrow().op_arrow().op_arrow()),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::Equals_Isolate_ptr(
                    TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                    flags,
                    converted_flags,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size_: 46,
                        },
                        91,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"String::Equals(isolate(), flags, converted_flags)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const TestWithNativeContext_ConvertFlagsToStringAllFlags_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TestWithNativeContext_ConvertFlagsToStringAllFlags_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TestWithNativeContext_ConvertFlagsToStringAllFlags_Test_test_info_() {
    *TestWithNativeContext_ConvertFlagsToStringAllFlags_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7925);
        string::ctor_0(t_1.p(), c"TestWithNativeContext".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConvertFlagsToStringAllFlags".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                85,
            ),
            unique_ptr_7925::release({
                *t_4.p() = make_unique_add6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithNativeContext_ConvertFlagsToStringAllFlags_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

pub unsafe fn CreateRegExpData(isolate: *mut Isolate, source: DirectHandle_String_) -> DirectHandle_RegExpData {
    // All IrRegExpData field except original_source are unused for these tests.
    let flags = base_Flags_Flag_u32_bca5a { mask_: 0 };
    let capture_count: i32 = 0;
    let backtrack_limit: u32 = JSRegExp::kNoBacktrackLimit;
    let bit_field: u32 = 0;
    Factory::NewIrRegExpData(
        Isolate::factory(isolate),
        source,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        flags,
        capture_count,
        backtrack_limit,
        bit_field,
        DirectHandle_TrustedFixedArray::new(),
    )
}

pub unsafe fn CheckParse(input: *const i8) -> bool {
    let isolate = crate::include::v8_isolate::Isolate::GetCurrent() as *mut Isolate;
    let _scope = rt::scoped(HandleScope::new(crate::include::v8_isolate::Isolate::GetCurrent()));
    let mut zone = rt::room!(Zone);
    Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CheckParse".as_ptr());
    let _zone = rt::guard(&raw mut zone);
    let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        input,
        allocation_type::kYoung,
    ));
    let mut result = CompileData::new();
    let flags = Flags::new();
    Parser::ParseRegExpFromHeapString(isolate, &raw mut zone, str_, flags, &raw mut result)
}

pub unsafe fn CheckParseEq(input: *const i8, expected: *const i8, unicode: bool) {
    let isolate = crate::include::v8_isolate::Isolate::GetCurrent() as *mut Isolate;
    let _scope = rt::scoped(HandleScope::new(crate::include::v8_isolate::Isolate::GetCurrent()));
    let mut zone = rt::room!(Zone);
    Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CheckParseEq".as_ptr());
    let _zone = rt::guard(&raw mut zone);
    let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        input,
        allocation_type::kYoung,
    ));
    let mut result = CompileData::new();
    let mut flags = Flags::new();
    if unicode {
        Flags::op_or_assign(&raw mut flags, flag::kUnicode);
    }
    rt::check!(
        Parser::ParseRegExpFromHeapString(isolate, &raw mut zone, str_, flags, &raw mut result),
        V8_Fatal,
        c"regexp::Parser::ParseRegExpFromHeapString(isolate, &zone, str, flags, &result)"
    );
    rt::check!(!result.tree.is_null(), V8_Fatal, c"(result.tree) != nullptr");
    let _cmp = CmpEQImpl_Error_Error(error::kNone, result.error);
    rt::check!(_cmp, V8_Fatal, c"regexp::Error::kNone == result.error");
}

pub unsafe fn CheckSimple(input: *const i8) -> bool {
    let isolate = crate::include::v8_isolate::Isolate::GetCurrent() as *mut Isolate;
    let _scope = rt::scoped(HandleScope::new(crate::include::v8_isolate::Isolate::GetCurrent()));
    let mut zone = rt::room!(Zone);
    Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CheckSimple".as_ptr());
    let _zone = rt::guard(&raw mut zone);
    let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        input,
        allocation_type::kYoung,
    ));
    let mut result = CompileData::new();
    rt::check!(
        Parser::ParseRegExpFromHeapString(isolate, &raw mut zone, str_, Flags::new(), &raw mut result),
        V8_Fatal,
        c"regexp::Parser::ParseRegExpFromHeapString(isolate, &zone, str, {}, &result)"
    );
    rt::check!(!result.tree.is_null(), V8_Fatal, c"(result.tree) != nullptr");
    let _cmp = CmpEQImpl_Error_Error(error::kNone, result.error);
    rt::check!(_cmp, V8_Fatal, c"regexp::Error::kNone == result.error");
    result.simple
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinMaxPair {
    pub min_match: i32,
    pub max_match: i32,
}

pub unsafe fn CheckMinMaxMatch(input: *const i8) -> MinMaxPair {
    let isolate = crate::include::v8_isolate::Isolate::GetCurrent() as *mut Isolate;
    let _scope = rt::scoped(HandleScope::new(crate::include::v8_isolate::Isolate::GetCurrent()));
    let mut zone = rt::room!(Zone);
    Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CheckMinMaxMatch".as_ptr());
    let _zone = rt::guard(&raw mut zone);
    let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        input,
        allocation_type::kYoung,
    ));
    let mut result = CompileData::new();
    rt::check!(
        Parser::ParseRegExpFromHeapString(isolate, &raw mut zone, str_, Flags::new(), &raw mut result),
        V8_Fatal,
        c"regexp::Parser::ParseRegExpFromHeapString(isolate, &zone, str, {}, &result)"
    );
    rt::check!(!result.tree.is_null(), V8_Fatal, c"(result.tree) != nullptr");
    let _cmp = CmpEQImpl_Error_Error(error::kNone, result.error);
    rt::check!(_cmp, V8_Fatal, c"regexp::Error::kNone == result.error");
    let min_match: i32 = ((**(result.tree as *const *const Tree_vtable)).min_match)(result.tree);
    let max_match: i32 = ((**(result.tree as *const *const Tree_vtable)).max_match)(result.tree);
    let pair = MinMaxPair { min_match, max_match };
    pair
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_Parser_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_Parser_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_Parser_Test),
    pub delete: unsafe fn(*mut RegExpTest_Parser_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_Parser_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_Parser_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_Parser_Test),
    pub Setup: unsafe fn(*mut RegExpTest_Parser_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_Parser_Test_VTABLE: rt::Const<(rt::VTable<RegExpTest_Parser_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTest_Parser_Test_vtable {
            destroy: RegExpTest_Parser_Test::dtor,
            delete: |p0| unsafe {
                RegExpTest_Parser_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RegExpTest_Parser_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RegExpTest_Parser_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const RegExpTest_Parser_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::check!(!CheckParse(c"?".as_ptr()), V8_Fatal, c"!CheckParse(\"?\")");
        CheckParseEq(c"abc".as_ptr(), c"'abc'".as_ptr(), false);
        CheckParseEq(rt::EMPTY.as_ptr(), c"%".as_ptr(), false);
        CheckParseEq(c"abc|def".as_ptr(), c"(| 'abc' 'def')".as_ptr(), false);
        CheckParseEq(c"abc|def|ghi".as_ptr(), c"(| 'abc' 'def' 'ghi')".as_ptr(), false);
        CheckParseEq(c"^xxx$".as_ptr(), c"(: @^i 'xxx' @$i)".as_ptr(), false);
        CheckParseEq(c"ab\\b\\d\\bcd".as_ptr(), c"(: 'ab' @b [0-9] @b 'cd')".as_ptr(), false);
        CheckParseEq(c"\\w|\\d".as_ptr(), c"(| [0-9 A-Z _ a-z] [0-9])".as_ptr(), false);
        CheckParseEq(c"a*".as_ptr(), c"(# 0 - g 'a')".as_ptr(), false);
        CheckParseEq(c"a*?".as_ptr(), c"(# 0 - n 'a')".as_ptr(), false);
        CheckParseEq(c"abc+".as_ptr(), c"(: 'ab' (# 1 - g 'c'))".as_ptr(), false);
        CheckParseEq(c"abc+?".as_ptr(), c"(: 'ab' (# 1 - n 'c'))".as_ptr(), false);
        CheckParseEq(c"xyz?".as_ptr(), c"(: 'xy' (# 0 1 g 'z'))".as_ptr(), false);
        CheckParseEq(c"xyz??".as_ptr(), c"(: 'xy' (# 0 1 n 'z'))".as_ptr(), false);
        CheckParseEq(c"xyz{0,1}".as_ptr(), c"(: 'xy' (# 0 1 g 'z'))".as_ptr(), false);
        CheckParseEq(c"xyz{0,1}?".as_ptr(), c"(: 'xy' (# 0 1 n 'z'))".as_ptr(), false);
        CheckParseEq(c"xyz{93}".as_ptr(), c"(: 'xy' (# 93 93 g 'z'))".as_ptr(), false);
        CheckParseEq(c"xyz{93}?".as_ptr(), c"(: 'xy' (# 93 93 n 'z'))".as_ptr(), false);
        CheckParseEq(c"xyz{1,32}".as_ptr(), c"(: 'xy' (# 1 32 g 'z'))".as_ptr(), false);
        CheckParseEq(c"xyz{1,32}?".as_ptr(), c"(: 'xy' (# 1 32 n 'z'))".as_ptr(), false);
        CheckParseEq(c"xyz{1,}".as_ptr(), c"(: 'xy' (# 1 - g 'z'))".as_ptr(), false);
        CheckParseEq(c"xyz{1,}?".as_ptr(), c"(: 'xy' (# 1 - n 'z'))".as_ptr(), false);
        CheckParseEq(c"a\\fb\\nc\\rd\\te\\vf".as_ptr(), c"'a\\x0cb\\x0ac\\x0dd\\x09e\\x0bf'".as_ptr(), false);
        CheckParseEq(c"a\\nb\\bc".as_ptr(), c"(: 'a\\x0ab' @b 'c')".as_ptr(), false);
        CheckParseEq(c"(?:foo)".as_ptr(), c"(?: 'foo')".as_ptr(), false);
        CheckParseEq(c"(?: foo )".as_ptr(), c"(?: ' foo ')".as_ptr(), false);
        CheckParseEq(c"(foo|bar|baz)".as_ptr(), c"(^ (| 'foo' 'bar' 'baz'))".as_ptr(), false);
        CheckParseEq(c"foo|(bar|baz)|quux".as_ptr(), c"(| 'foo' (^ (| 'bar' 'baz')) 'quux')".as_ptr(), false);
        CheckParseEq(c"foo(?=bar)baz".as_ptr(), c"(: 'foo' (-> + 'bar') 'baz')".as_ptr(), false);
        CheckParseEq(c"foo(?!bar)baz".as_ptr(), c"(: 'foo' (-> - 'bar') 'baz')".as_ptr(), false);
        CheckParseEq(c"foo(?<=bar)baz".as_ptr(), c"(: 'foo' (<- + 'bar') 'baz')".as_ptr(), false);
        CheckParseEq(c"foo(?<!bar)baz".as_ptr(), c"(: 'foo' (<- - 'bar') 'baz')".as_ptr(), false);
        CheckParseEq(c"()".as_ptr(), c"(^ %)".as_ptr(), false);
        CheckParseEq(c"(?=)".as_ptr(), c"(-> + %)".as_ptr(), false);
        CheckParseEq(c"[]".as_ptr(), c"^[\\x00-\\u{10ffff}]".as_ptr(), false);
        CheckParseEq(c"[^]".as_ptr(), c"[\\x00-\\u{10ffff}]".as_ptr(), false);
        CheckParseEq(c"[x]".as_ptr(), c"[x]".as_ptr(), false);
        CheckParseEq(c"[xyz]".as_ptr(), c"[x y z]".as_ptr(), false);
        CheckParseEq(c"[a-zA-Z0-9]".as_ptr(), c"[a-z A-Z 0-9]".as_ptr(), false);
        CheckParseEq(c"[-123]".as_ptr(), c"[- 1 2 3]".as_ptr(), false);
        CheckParseEq(c"[^123]".as_ptr(), c"^[1 2 3]".as_ptr(), false);
        CheckParseEq(c"]".as_ptr(), c"']'".as_ptr(), false);
        CheckParseEq(c"}".as_ptr(), c"'}'".as_ptr(), false);
        CheckParseEq(c"[a-b-c]".as_ptr(), c"[a-b - c]".as_ptr(), false);
        CheckParseEq(c"[\\d]".as_ptr(), c"[0-9]".as_ptr(), false);
        CheckParseEq(c"[x\\dz]".as_ptr(), c"[x 0-9 z]".as_ptr(), false);
        CheckParseEq(c"[\\d-z]".as_ptr(), c"[0-9 - z]".as_ptr(), false);
        CheckParseEq(c"[\\d-\\d]".as_ptr(), c"[0-9 0-9 -]".as_ptr(), false);
        CheckParseEq(c"[z-\\d]".as_ptr(), c"[0-9 z -]".as_ptr(), false);
        // Control character outside character class.
        CheckParseEq(c"\\cj\\cJ\\ci\\cI\\ck\\cK".as_ptr(), c"'\\x0a\\x0a\\x09\\x09\\x0b\\x0b'".as_ptr(), false);
        CheckParseEq(c"\\c!".as_ptr(), c"'\\c!'".as_ptr(), false);
        CheckParseEq(c"\\c_".as_ptr(), c"'\\c_'".as_ptr(), false);
        CheckParseEq(c"\\c~".as_ptr(), c"'\\c~'".as_ptr(), false);
        CheckParseEq(c"\\c1".as_ptr(), c"'\\c1'".as_ptr(), false);
        // Control character inside character class.
        CheckParseEq(c"[\\c!]".as_ptr(), c"[\\ c !]".as_ptr(), false);
        CheckParseEq(c"[\\c_]".as_ptr(), c"[\\x1f]".as_ptr(), false);
        CheckParseEq(c"[\\c~]".as_ptr(), c"[\\ c ~]".as_ptr(), false);
        CheckParseEq(c"[\\ca]".as_ptr(), c"[\\x01]".as_ptr(), false);
        CheckParseEq(c"[\\cz]".as_ptr(), c"[\\x1a]".as_ptr(), false);
        CheckParseEq(c"[\\cA]".as_ptr(), c"[\\x01]".as_ptr(), false);
        CheckParseEq(c"[\\cZ]".as_ptr(), c"[\\x1a]".as_ptr(), false);
        CheckParseEq(c"[\\c1]".as_ptr(), c"[\\x11]".as_ptr(), false);
        CheckParseEq(c"[a\\]c]".as_ptr(), c"[a ] c]".as_ptr(), false);
        CheckParseEq(c"\\[\\]\\{\\}\\(\\)\\%\\^\\#\\ ".as_ptr(), c"'[]{}()%^# '".as_ptr(), false);
        CheckParseEq(c"[\\[\\]\\{\\}\\(\\)\\%\\^\\#\\ ]".as_ptr(), c"[[ ] { } ( ) % ^ #  ]".as_ptr(), false);
        CheckParseEq(c"\\0".as_ptr(), c"'\\x00'".as_ptr(), false);
        CheckParseEq(c"\\8".as_ptr(), c"'8'".as_ptr(), false);
        CheckParseEq(c"\\9".as_ptr(), c"'9'".as_ptr(), false);
        CheckParseEq(c"\\11".as_ptr(), c"'\\x09'".as_ptr(), false);
        CheckParseEq(c"\\11a".as_ptr(), c"'\\x09a'".as_ptr(), false);
        CheckParseEq(c"\\011".as_ptr(), c"'\\x09'".as_ptr(), false);
        CheckParseEq(c"\\00011".as_ptr(), c"'\\x0011'".as_ptr(), false);
        CheckParseEq(c"\\118".as_ptr(), c"'\\x098'".as_ptr(), false);
        CheckParseEq(c"\\111".as_ptr(), c"'I'".as_ptr(), false);
        CheckParseEq(c"\\1111".as_ptr(), c"'I1'".as_ptr(), false);
        CheckParseEq(c"(x)(x)(x)\\1".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 1))".as_ptr(), false);
        CheckParseEq(c"(x)(x)(x)\\2".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 2))".as_ptr(), false);
        CheckParseEq(c"(x)(x)(x)\\3".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 3))".as_ptr(), false);
        CheckParseEq(c"(x)(x)(x)\\4".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') '\\x04')".as_ptr(), false);
        CheckParseEq(c"(x)(x)(x)\\1*".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (# 0 - g (<- 1)))".as_ptr(), false);
        CheckParseEq(c"(x)(x)(x)\\2*".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (# 0 - g (<- 2)))".as_ptr(), false);
        CheckParseEq(c"(x)(x)(x)\\3*".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (# 0 - g (<- 3)))".as_ptr(), false);
        CheckParseEq(c"(x)(x)(x)\\4*".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (# 0 - g '\\x04'))".as_ptr(), false);
        CheckParseEq(
            c"(x)(x)(x)(x)(x)(x)(x)(x)(x)(x)\\10".as_ptr(),
            c"(: (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (<- 10))".as_ptr(),
            false,
        );
        CheckParseEq(
            c"(x)(x)(x)(x)(x)(x)(x)(x)(x)(x)\\11".as_ptr(),
            c"(: (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') (^ 'x') '\\x09')".as_ptr(),
            false,
        );
        CheckParseEq(c"(a)\\1".as_ptr(), c"(: (^ 'a') (<- 1))".as_ptr(), false);
        CheckParseEq(c"(a\\1)".as_ptr(), c"(^ 'a')".as_ptr(), false);
        CheckParseEq(c"(\\1a)".as_ptr(), c"(^ 'a')".as_ptr(), false);
        CheckParseEq(c"(\\2)(\\1)".as_ptr(), c"(: (^ (<- 2)) (^ (<- 1)))".as_ptr(), false);
        CheckParseEq(c"(?=a)?a".as_ptr(), c"'a'".as_ptr(), false);
        CheckParseEq(c"(?=a){0,10}a".as_ptr(), c"'a'".as_ptr(), false);
        CheckParseEq(c"(?=a){1,10}a".as_ptr(), c"(: (-> + 'a') 'a')".as_ptr(), false);
        CheckParseEq(c"(?=a){9,10}a".as_ptr(), c"(: (-> + 'a') 'a')".as_ptr(), false);
        CheckParseEq(c"(?!a)?a".as_ptr(), c"'a'".as_ptr(), false);
        CheckParseEq(c"\\1(a)".as_ptr(), c"(: (<- 1) (^ 'a'))".as_ptr(), false);
        CheckParseEq(c"(?!(a))\\1".as_ptr(), c"(: (-> - (^ 'a')) (<- 1))".as_ptr(), false);
        CheckParseEq(c"(?!\\1(a\\1)\\1)\\1".as_ptr(), c"(: (-> - (: (<- 1) (^ 'a') (<- 1))) (<- 1))".as_ptr(), false);
        CheckParseEq(
            c"\\1\\2(a(?:\\1(b\\1\\2))\\2)\\1".as_ptr(),
            c"(: (<- 1) (<- 2) (^ (: 'a' (?: (^ 'b')) (<- 2))) (<- 1))".as_ptr(),
            false,
        );
        CheckParseEq(
            c"\\1\\2(a(?<=\\1(b\\1\\2))\\2)\\1".as_ptr(),
            c"(: (<- 1) (<- 2) (^ (: 'a' (<- + (^ 'b')) (<- 2))) (<- 1))".as_ptr(),
            false,
        );
        CheckParseEq(c"[\\0]".as_ptr(), c"[\\x00]".as_ptr(), false);
        CheckParseEq(c"[\\11]".as_ptr(), c"[\\x09]".as_ptr(), false);
        CheckParseEq(c"[\\11a]".as_ptr(), c"[\\x09 a]".as_ptr(), false);
        CheckParseEq(c"[\\011]".as_ptr(), c"[\\x09]".as_ptr(), false);
        CheckParseEq(c"[\\00011]".as_ptr(), c"[\\x00 1 1]".as_ptr(), false);
        CheckParseEq(c"[\\118]".as_ptr(), c"[\\x09 8]".as_ptr(), false);
        CheckParseEq(c"[\\111]".as_ptr(), c"[I]".as_ptr(), false);
        CheckParseEq(c"[\\1111]".as_ptr(), c"[I 1]".as_ptr(), false);
        CheckParseEq(c"\\x34".as_ptr(), c"'4'".as_ptr(), false);
        CheckParseEq(c"\\x60".as_ptr(), c"'`'".as_ptr(), false);
        CheckParseEq(c"\\x3z".as_ptr(), c"'x3z'".as_ptr(), false);
        CheckParseEq(c"\\c".as_ptr(), c"'\\c'".as_ptr(), false);
        CheckParseEq(c"\\u0034".as_ptr(), c"'4'".as_ptr(), false);
        CheckParseEq(c"\\u003z".as_ptr(), c"'u003z'".as_ptr(), false);
        CheckParseEq(c"foo[z]*".as_ptr(), c"(: 'foo' (# 0 - g [z]))".as_ptr(), false);
        CheckParseEq(c"^^^$$$\\b\\b\\b\\b".as_ptr(), c"(: @^i @^i @^i @$i @$i @$i @b @b @b @b)".as_ptr(), false);
        CheckParseEq(
            c"\\b\\b\\b\\b\\B\\B\\B\\B\\b\\b\\b\\b".as_ptr(),
            c"(: @b @b @b @b @B @B @B @B @b @b @b @b)".as_ptr(),
            false,
        );
        CheckParseEq(c"\\b\\B\\b".as_ptr(), c"(: @b @B @b)".as_ptr(), false);
        // Lookarounds are not simple Assertions and must not be merged.
        CheckParseEq(c"(?=a)(?=a)".as_ptr(), c"(: (-> + 'a') (-> + 'a'))".as_ptr(), false);
        // Unicode regexps
        CheckParseEq(c"\\u{12345}".as_ptr(), c"'\\ud808\\udf45'".as_ptr(), true);
        CheckParseEq(c"\\u{12345}\\u{23456}".as_ptr(), c"(! '\\ud808\\udf45' '\\ud84d\\udc56')".as_ptr(), true);
        CheckParseEq(c"\\u{12345}|\\u{23456}".as_ptr(), c"(| '\\ud808\\udf45' '\\ud84d\\udc56')".as_ptr(), true);
        CheckParseEq(c"\\u{12345}{3}".as_ptr(), c"(# 3 3 g '\\ud808\\udf45')".as_ptr(), true);
        CheckParseEq(c"\\u{12345}*".as_ptr(), c"(# 0 - g '\\ud808\\udf45')".as_ptr(), true);
        CheckParseEq(c"\\ud808\\udf45*".as_ptr(), c"(# 0 - g '\\ud808\\udf45')".as_ptr(), true);
        CheckParseEq(c"[\\ud808\\udf45-\\ud809\\udccc]".as_ptr(), c"[\\u{012345}-\\u{0124cc}]".as_ptr(), true);
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(rt::EMPTY.as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"\")");
        let _cmp = CmpEQImpl_bool_bool(true, CheckSimple(c"a".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"true == CheckSimple(\"a\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a|b".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a|b\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a\\n".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a\\\\n\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"^a".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"^a\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a$".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a$\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a\\b!".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a\\\\b!\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a\\Bb".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a\\\\Bb\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a*".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a*\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a*?".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a*?\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a?".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a?\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a??".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a??\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a{0,1}?".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a{0,1}?\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a{1,1}?".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a{1,1}?\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a{1,2}?".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a{1,2}?\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a+?".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a+?\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"(a)".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"(a)\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"(a)\\1".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"(a)\\\\1\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"(\\1a)".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"(\\\\1a)\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"\\1(a)".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"\\\\1(a)\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a\\s".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a\\\\s\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a\\S".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a\\\\S\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a\\d".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a\\\\d\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a\\D".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a\\\\D\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a\\w".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a\\\\w\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a\\W".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a\\\\W\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a.".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a.\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a\\q".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a\\\\q\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a[a]".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a[a]\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a[^a]".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a[^a]\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a[a-z]".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a[a-z]\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a[\\q]".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a[\\\\q]\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a(?:b)".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a(?:b)\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a(?=b)".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a(?=b)\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"a(?!b)".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"a(?!b)\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"\\x60".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"\\\\x60\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"\\u0060".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"\\\\u0060\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"\\cA".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"\\\\cA\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"\\q".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"\\\\q\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"\\1112".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"\\\\1112\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"\\0".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"\\\\0\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"(a)\\1".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"(a)\\\\1\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"(?=a)?a".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"(?=a)?a\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"(?!a)?a\\1".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"(?!a)?a\\\\1\")");
        let _cmp = CmpEQImpl_bool_bool(false, CheckSimple(c"(?:(?=a))a\\1".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"false == CheckSimple(\"(?:(?=a))a\\\\1\")");
        CheckParseEq(c"a{}".as_ptr(), c"'a{}'".as_ptr(), false);
        CheckParseEq(c"a{,}".as_ptr(), c"'a{,}'".as_ptr(), false);
        CheckParseEq(c"a{".as_ptr(), c"'a{'".as_ptr(), false);
        CheckParseEq(c"a{z}".as_ptr(), c"'a{z}'".as_ptr(), false);
        CheckParseEq(c"a{1z}".as_ptr(), c"'a{1z}'".as_ptr(), false);
        CheckParseEq(c"a{12z}".as_ptr(), c"'a{12z}'".as_ptr(), false);
        CheckParseEq(c"a{12,".as_ptr(), c"'a{12,'".as_ptr(), false);
        CheckParseEq(c"a{12,3b".as_ptr(), c"'a{12,3b'".as_ptr(), false);
        CheckParseEq(c"{}".as_ptr(), c"'{}'".as_ptr(), false);
        CheckParseEq(c"{,}".as_ptr(), c"'{,}'".as_ptr(), false);
        CheckParseEq(c"{".as_ptr(), c"'{'".as_ptr(), false);
        CheckParseEq(c"{z}".as_ptr(), c"'{z}'".as_ptr(), false);
        CheckParseEq(c"{1z}".as_ptr(), c"'{1z}'".as_ptr(), false);
        CheckParseEq(c"{12z}".as_ptr(), c"'{12z}'".as_ptr(), false);
        CheckParseEq(c"{12,".as_ptr(), c"'{12,'".as_ptr(), false);
        CheckParseEq(c"{12,3b".as_ptr(), c"'{12,3b'".as_ptr(), false);
        let min_max = CheckMinMaxMatch(c"a".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(1, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"1 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(1, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"1 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"abc".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(3, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"3 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(3, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"3 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a[bc]d".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(3, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"3 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(3, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"3 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a|bc".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(1, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"1 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(2, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"ab|c".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(1, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"1 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(2, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a||bc".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(2, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"|".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(0, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:ab)".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(2, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(2, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:ab|cde)".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(2, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(3, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"3 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:ab)|cde".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(2, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(3, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"3 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(ab)".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(2, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(2, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(ab|cde)".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(2, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(3, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"3 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(ab)\\1".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(2, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(ab|cde)\\1".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(2, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:ab)?".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(2, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:ab)*".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:ab)+".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(2, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a?".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(1, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"1 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a*".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a+".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(1, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"1 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a??".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(1, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"1 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a*?".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a+?".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(1, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"1 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:a?)?".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(1, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"1 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:a*)?".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:a+)?".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:a?)+".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:a*)+".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:a+)+".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(1, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"1 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:a?)*".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:a*)*".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:a+)*".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a{0}".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(0, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:a+){0}".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(0, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:a+){0,0}".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(0, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"0 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a*b".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(1, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"1 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a+b".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(2, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a*b|c".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(1, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"1 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a+b|c".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(1, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"1 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:a{5,1000000}){3,1000000}".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(15, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"15 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(Tree::kInfinity, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"regexp::Tree::kInfinity == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"(?:ab){4,7}".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(8, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"8 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(14, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"14 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a\\bc".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(2, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(2, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a\\Bc".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(2, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(2, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a\\sc".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(3, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"3 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(3, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"3 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a\\Sc".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(3, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"3 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(3, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"3 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a(?=b)c".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(2, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(2, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a(?=bbb|bb)c".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(2, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(2, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.max_match");
        let min_max = CheckMinMaxMatch(c"a(?!bbb|bb)c".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(2, min_max.min_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.min_match");
        let _cmp = CmpEQImpl_i32_i32(2, min_max.max_match);
        rt::check!(_cmp, V8_Fatal, c"2 == min_max.max_match");
        CheckParseEq(c"(?<a>x)(?<b>x)(?<c>x)\\k<a>".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 1))".as_ptr(), true);
        CheckParseEq(c"(?<a>x)(?<b>x)(?<c>x)\\k<b>".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 2))".as_ptr(), true);
        CheckParseEq(c"(?<a>x)(?<b>x)(?<c>x)\\k<c>".as_ptr(), c"(: (^ 'x') (^ 'x') (^ 'x') (<- 3))".as_ptr(), true);
        CheckParseEq(c"(?<a>a)\\k<a>".as_ptr(), c"(: (^ 'a') (<- 1))".as_ptr(), true);
        CheckParseEq(c"(?<a>a\\k<a>)".as_ptr(), c"(^ 'a')".as_ptr(), true);
        CheckParseEq(c"(?<a>\\k<a>a)".as_ptr(), c"(^ 'a')".as_ptr(), true);
        CheckParseEq(c"(?<a>\\k<b>)(?<b>\\k<a>)".as_ptr(), c"(: (^ (<- 2)) (^ (<- 1)))".as_ptr(), true);
        CheckParseEq(c"\\k<a>(?<a>a)".as_ptr(), c"(: (<- 1) (^ 'a'))".as_ptr(), true);
        CheckParseEq(c"(?<\\u{03C0}>a)".as_ptr(), c"(^ 'a')".as_ptr(), true);
        CheckParseEq(c"(?<\\u03C0>a)".as_ptr(), c"(^ 'a')".as_ptr(), true);
    }
}

pub static RegExpTest_Parser_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_Parser_Test_test_info_() {
    *RegExpTest_Parser_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eb0f);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Parser".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    194,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                194,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                194,
            ),
            unique_ptr_eb0f::release({
                *t_4.p() = make_unique_c768();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_Parser_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_ParserRegression_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_ParserRegression_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_ParserRegression_Test),
    pub delete: unsafe fn(*mut RegExpTest_ParserRegression_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_ParserRegression_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_ParserRegression_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_ParserRegression_Test),
    pub Setup: unsafe fn(*mut RegExpTest_ParserRegression_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_ParserRegression_Test_VTABLE: rt::Const<(rt::VTable<RegExpTest_ParserRegression_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTest_ParserRegression_Test_vtable {
            destroy: RegExpTest_ParserRegression_Test::dtor,
            delete: |p0| unsafe {
                RegExpTest_ParserRegression_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RegExpTest_ParserRegression_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RegExpTest_ParserRegression_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_ParserRegression_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        CheckParseEq(c"[A-Z$-][x]".as_ptr(), c"(! [A-Z $ -] [x])".as_ptr(), false);
        CheckParseEq(c"a{3,4*}".as_ptr(), c"(: 'a{3,' (# 0 - g '4') '}')".as_ptr(), false);
        CheckParseEq(c"{".as_ptr(), c"'{'".as_ptr(), false);
        CheckParseEq(c"a|".as_ptr(), c"(| 'a' %)".as_ptr(), false);
    }
}

pub static RegExpTest_ParserRegression_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_ParserRegression_Test_test_info_() {
    *RegExpTest_ParserRegression_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_66a5);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ParserRegression".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    477,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                477,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                477,
            ),
            unique_ptr_66a5::release({
                *t_4.p() = make_unique_6a50();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_ParserRegression_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub unsafe fn ExpectError(input: *const i8, expected: *const i8, unicode: bool) {
    let isolate = crate::include::v8_isolate::Isolate::GetCurrent() as *mut Isolate;
    let _scope = rt::scoped(HandleScope::new(crate::include::v8_isolate::Isolate::GetCurrent()));
    let mut zone = rt::room!(Zone);
    Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"ExpectError".as_ptr());
    let _zone = rt::guard(&raw mut zone);
    let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        input,
        allocation_type::kYoung,
    ));
    let mut result = CompileData::new();
    let mut flags = Flags::new();
    if unicode {
        Flags::op_or_assign(&raw mut flags, flag::kUnicode);
    }
    rt::check!(
        !Parser::ParseRegExpFromHeapString(isolate, &raw mut zone, str_, flags, &raw mut result),
        V8_Fatal,
        c"!regexp::Parser::ParseRegExpFromHeapString(isolate, &zone, str, flags, &result)"
    );
    rt::check!(result.tree.is_null(), V8_Fatal, c"(result.tree) == nullptr");
    let _cmp = CmpNEImpl_Error_Error(error::kNone, result.error);
    rt::check!(_cmp, V8_Fatal, c"regexp::Error::kNone != result.error");
    let _cmp = CmpEQImpl_i32_i32(0, strcmp(expected, ErrorString(result.error)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(expected, ErrorString(result.error))");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_Errors_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_Errors_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_Errors_Test),
    pub delete: unsafe fn(*mut RegExpTest_Errors_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_Errors_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_Errors_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_Errors_Test),
    pub Setup: unsafe fn(*mut RegExpTest_Errors_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_Errors_Test_VTABLE: rt::Const<(rt::VTable<RegExpTest_Errors_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTest_Errors_Test_vtable {
            destroy: RegExpTest_Errors_Test::dtor,
            delete: |p0| unsafe {
                RegExpTest_Errors_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RegExpTest_Errors_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RegExpTest_Errors_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const RegExpTest_Errors_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kEndBackslash: *const i8 = c"\\ at end of pattern".as_ptr();
        ExpectError(c"\\".as_ptr(), kEndBackslash, false);
        let kUnterminatedGroup: *const i8 = c"Unterminated group".as_ptr();
        ExpectError(c"(foo".as_ptr(), kUnterminatedGroup, false);
        let kInvalidGroup: *const i8 = c"Invalid group".as_ptr();
        ExpectError(c"(?".as_ptr(), kInvalidGroup, false);
        let kUnterminatedCharacterClass: *const i8 = c"Unterminated character class".as_ptr();
        ExpectError(c"[".as_ptr(), kUnterminatedCharacterClass, false);
        ExpectError(c"[a-".as_ptr(), kUnterminatedCharacterClass, false);
        let kNothingToRepeat: *const i8 = c"Nothing to repeat".as_ptr();
        ExpectError(c"*".as_ptr(), kNothingToRepeat, false);
        ExpectError(c"?".as_ptr(), kNothingToRepeat, false);
        ExpectError(c"+".as_ptr(), kNothingToRepeat, false);
        ExpectError(c"{1}".as_ptr(), kNothingToRepeat, false);
        ExpectError(c"{1,2}".as_ptr(), kNothingToRepeat, false);
        ExpectError(c"{1,}".as_ptr(), kNothingToRepeat, false);
        // Check that we don't allow more than kMaxCapture captures
        let kMaxCaptures: i32 = 1 << 16;
        let kTooManyCaptures: *const i8 = c"Too many captures".as_ptr();
        rt::large!(os, ostringstream);
        ostringstream::ctor(os);
        let _os = rt::guard(os);
        let mut i: i32 = 0;
        while i <= kMaxCaptures {
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"()".as_ptr());
            i = i.wrapping_add(1);
        }
        {
            rt::temp!(t_1, string);
            ostringstream::str__const(t_1.p(), os);
            ExpectError(string::c_str(t_1.live()), kTooManyCaptures, false);
        }
        let kInvalidCaptureName: *const i8 = c"Invalid capture group name".as_ptr();
        ExpectError(c"(?<>.)".as_ptr(), kInvalidCaptureName, true);
        ExpectError(c"(?<1>.)".as_ptr(), kInvalidCaptureName, true);
        ExpectError(c"(?<_%>.)".as_ptr(), kInvalidCaptureName, true);
        ExpectError(c"\\k<a".as_ptr(), kInvalidCaptureName, true);
        let kDuplicateCaptureName: *const i8 = c"Duplicate capture group name".as_ptr();
        ExpectError(c"(?<a>.)(?<a>.)".as_ptr(), kDuplicateCaptureName, true);
        let kInvalidUnicodeEscape: *const i8 = c"Invalid Unicode escape".as_ptr();
        ExpectError(c"(?<\\u{FISK}".as_ptr(), kInvalidUnicodeEscape, true);
        let kInvalidCaptureReferenced: *const i8 = c"Invalid named capture referenced".as_ptr();
        ExpectError(c"\\k<a>".as_ptr(), kInvalidCaptureReferenced, true);
        ExpectError(c"(?<b>)\\k<a>".as_ptr(), kInvalidCaptureReferenced, true);
        let kInvalidNamedReference: *const i8 = c"Invalid named reference".as_ptr();
        ExpectError(c"\\ka".as_ptr(), kInvalidNamedReference, true);
    }
}

pub static RegExpTest_Errors_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_Errors_Test_test_info_() {
    *RegExpTest_Errors_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9d79);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Errors".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                502,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                502,
            ),
            unique_ptr_9d79::release({
                *t_4.p() = make_unique_5417();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_Errors_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub unsafe fn IsDigit(c: u32) -> bool { b'0' as u32 <= c && c <= b'9' as u32 }

pub unsafe fn NotDigit(c: u32) -> bool { !IsDigit(c) }

pub unsafe fn NotWhiteSpaceNorLineTermiantor(c: u32) -> bool { !IsWhiteSpaceOrLineTerminator(c) }

pub unsafe fn NotWord(c: u32) -> bool { !IsRegExpWord(c) }

pub unsafe fn NotLineTerminator(c: u32) -> bool { !IsLineTerminator(c) }

pub unsafe fn TestCharacterClassEscapes(c: StandardCharacterSet, pred: Option<unsafe fn(u32) -> bool>) {
    let mut zone = rt::room!(Zone);
    Zone::ctor(
        &raw mut zone,
        Isolate::allocator(crate::include::v8_isolate::Isolate::GetCurrent() as *mut Isolate),
        c"TestCharacterClassEscapes".as_ptr(),
    );
    let _zone = rt::guard(&raw mut zone);
    let ranges = Zone::New_d63c(&raw mut zone, &mut 2, &mut &raw mut zone);
    CharacterRange::AddClassEscape(c, ranges, false, &raw mut zone);
    for i in 0..(1i32 << 16) as u32 {
        let mut in_class: bool = false;
        let mut j: i32 = 0;
        while !in_class && j < ZoneList_CharacterRange::length(ranges) {
            let range: *mut CharacterRange = ZoneList_CharacterRange::at(ranges, j);
            in_class = (*range).from() <= i && i <= (*range).to();
            j = j.wrapping_add(1);
        }
        let _cmp = CmpEQImpl_bool_bool(rt::known(pred)(i), in_class);
        rt::check!(_cmp, V8_Fatal, c"pred(i) == in_class");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_CharacterClassEscapes_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_CharacterClassEscapes_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_CharacterClassEscapes_Test),
    pub delete: unsafe fn(*mut RegExpTest_CharacterClassEscapes_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_CharacterClassEscapes_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_CharacterClassEscapes_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_CharacterClassEscapes_Test),
    pub Setup: unsafe fn(*mut RegExpTest_CharacterClassEscapes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_CharacterClassEscapes_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_CharacterClassEscapes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_CharacterClassEscapes_Test_vtable {
        destroy: RegExpTest_CharacterClassEscapes_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_CharacterClassEscapes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_CharacterClassEscapes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_CharacterClassEscapes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_CharacterClassEscapes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestCharacterClassEscapes(standard_character_set::kNotLineTerminator, Some(NotLineTerminator));
        TestCharacterClassEscapes(standard_character_set::kDigit, Some(IsDigit));
        TestCharacterClassEscapes(standard_character_set::kNotDigit, Some(NotDigit));
        TestCharacterClassEscapes(standard_character_set::kWhitespace, Some(IsWhiteSpaceOrLineTerminator));
        TestCharacterClassEscapes(standard_character_set::kNotWhitespace, Some(NotWhiteSpaceNorLineTermiantor));
        TestCharacterClassEscapes(standard_character_set::kWord, Some(IsRegExpWord));
        TestCharacterClassEscapes(standard_character_set::kNotWord, Some(NotWord));
    }
}

pub static RegExpTest_CharacterClassEscapes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_CharacterClassEscapes_Test_test_info_() {
    *RegExpTest_CharacterClassEscapes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4227);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CharacterClassEscapes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    577,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                577,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                577,
            ),
            unique_ptr_4227::release({
                *t_4.p() = make_unique_d9e4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_CharacterClassEscapes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub unsafe fn Compile(
    input: *const i8,
    multiline: bool,
    unicode: bool,
    is_one_byte: bool,
    zone: *mut Zone,
) -> *mut Node {
    let isolate = crate::include::v8_isolate::Isolate::GetCurrent() as *mut Isolate;
    let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        input,
        allocation_type::kYoung,
    ));
    let mut compile_data = CompileData::new();
    compile_data.compilation_target = compilation_target::kNative;
    let mut flags = Flags::new();
    if multiline {
        Flags::op_or_assign(&raw mut flags, flag::kMultiline);
    }
    if unicode {
        Flags::op_or_assign(&raw mut flags, flag::kUnicode);
    }
    if !Parser::ParseRegExpFromHeapString(isolate, zone, str_, flags, &raw mut compile_data) {
        return std::ptr::null_mut::<Node>();
    }
    let pattern = DirectHandle_String_::new_String_(
        Factory::NewStringFromUtf8(
            Isolate::factory(isolate),
            string_view::__Cr_new_i8_ptr_1bb49(input),
            allocation_type::kYoung,
        )
        .ToHandleChecked(),
    );
    let sample_subject = DirectHandle_String_::new_String_(
        Factory::NewStringFromUtf8(
            Isolate::factory(isolate),
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
            allocation_type::kYoung,
        )
        .ToHandleChecked(),
    );
    let re_data = TrustedCast_IrRegExpData_2832(
        Factory::NewIrRegExpData(
            Isolate::factory(isolate),
            pattern,
            pattern,
            JSRegExp::AsJSRegExpFlags(flags),
            compile_data.capture_count,
            JSRegExp::kNoBacktrackLimit,
            0,
            DirectHandle_TrustedFixedArray::new(),
        ),
        SourceLocation::CurrentIfDebug(),
    );
    RegExp::CompileForTesting(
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

pub unsafe fn Execute(input: *const i8, multiline: bool, unicode: bool, is_one_byte: bool, dot_output: bool) {
    let _scope = rt::scoped(HandleScope::new(crate::include::v8_isolate::Isolate::GetCurrent()));
    let mut zone = rt::room!(Zone);
    Zone::ctor(
        &raw mut zone,
        Isolate::allocator(crate::include::v8_isolate::Isolate::GetCurrent() as *mut Isolate),
        c"Execute".as_ptr(),
    );
    let _zone = rt::guard(&raw mut zone);
    let node = Compile(input, multiline, unicode, is_one_byte, &raw mut zone);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextInitializer {
    pub scope_: HandleScope,
    pub env_: Local_Context,
}

impl rt::Destroy for ContextInitializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextInitializer) { ContextInitializer::dtor(this) }
}

impl ContextInitializer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).scope_ = HandleScope::new(crate::include::v8_isolate::Isolate::GetCurrent());
        (*this).env_ = Context::New(
            crate::include::v8_isolate::Isolate::GetCurrent(),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local_Context::op_arrow(&raw const (*this).env_));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Context::Exit(Local_Context::op_arrow(&raw const (*this).env_));
        HandleScope::dtor(&raw mut (*this).scope_);
    }
}

// Create new JSRegExp object with only necessary fields (for this tests)
// initialized.
pub unsafe fn CreateJSRegExp(
    source: DirectHandle_String_,
    code: DirectHandle_Code,
    is_unicode: bool,
) -> DirectHandle_JSRegExp {
    let isolate = crate::include::v8_isolate::Isolate::GetCurrent() as *mut Isolate;
    let factory = Isolate::factory(isolate);
    let constructor = DirectHandle_JSFunction::new_JSFunction(Isolate::regexp_function(isolate));
    let regexp = DirectHandle_JSRegExp::new_JSRegExp(Cast_JSRegExp_JSObject_Handle(
        Factory::NewJSObject(
            factory,
            constructor,
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ),
        SourceLocation::CurrentIfDebug(),
    ));
    JSRegExp::set_flags(
        regexp.op_arrow().op_arrow().op_arrow(),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(0).base),
        UPDATE_WRITE_BARRIER,
    );
    Factory::SetRegExpIrregexpData(
        factory,
        regexp,
        source,
        source,
        base_Flags_Flag_u32_bca5a::new(),
        0,
        JSRegExp::kNoBacktrackLimit,
        true as u32,
        DirectHandle_TrustedFixedArray::new(),
    );
    let data = TrustedCast_IrRegExpData_RegExpData_Tagged(
        JSRegExp::data(regexp.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
        SourceLocation::CurrentIfDebug(),
    );
    let is_latin1: bool = !is_unicode;
    IrRegExpData::set_code(data.op_arrow(), is_latin1, code.op_deref());
    regexp
}

pub unsafe fn Execute_Tagged_JSRegExp(
    regexp: Tagged_JSRegExp,
    input: Tagged_String_,
    start_offset: i32,
    input_start: usize,
    input_end: usize,
    captures: *mut i32,
) -> NativeRegExpMacroAssembler_Result_ {
    // For testing, we don't bother to pass in the `captures` size. This is okay
    // as long as the caller knows what they're doing, and avoids having the
    // engine write OOB or exiting a global execution loop early.
    NativeRegExpMacroAssembler::ExecuteForTesting(
        input,
        start_offset,
        input_start as *mut u8,
        input_end as *mut u8,
        captures,
        Execute_kCapturesSize,
        crate::include::v8_isolate::Isolate::GetCurrent() as *mut Isolate,
        regexp,
    )
}

// For testing, we don't bother to pass in the `captures` size. This is okay
// as long as the caller knows what they're doing, and avoids having the
// engine write OOB or exiting a global execution loop early.
pub const Execute_kCapturesSize: i32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeSuccess_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeSuccess_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSuccess_Test),
    pub delete: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSuccess_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSuccess_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSuccess_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSuccess_Test),
    pub Setup: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSuccess_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_MacroAssemblerNativeSuccess_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_MacroAssemblerNativeSuccess_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_MacroAssemblerNativeSuccess_Test_vtable {
        destroy: RegExpTest_MacroAssemblerNativeSuccess_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_MacroAssemblerNativeSuccess_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_MacroAssemblerNativeSuccess_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_MacroAssemblerNativeSuccess_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_MacroAssemblerNativeSuccess_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut initializer = rt::room!(ContextInitializer);
        ContextInitializer::ctor(&raw mut initializer);
        let _initializer = rt::guard(&raw mut initializer);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        rt::large!(m, RegExpMacroAssemblerX64);
        RegExpMacroAssemblerX64::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
            4,
        );
        let _m = rt::guard(m);
        RegExpMacroAssemblerX64::Succeed(m);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_1(
            factory,
            rt::EMPTY.as_ptr() as *const [i8; 1],
            allocation_type::kYoung,
        ));
        let code_object =
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(RegExpMacroAssemblerX64::GetCode(
                m,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ));
        let code = TrustedCast_Code_Object_DirectHandle(code_object, SourceLocation::CurrentIfDebug());
        let regexp = CreateJSRegExp(source, code, false);
        let mut captures: [i32; 4] = [42, 37, 87, 117];
        let input = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_7(
            factory,
            c"foofoo".as_ptr() as *const [i8; 7],
            allocation_type::kYoung,
        ));
        let seq_input = Cast_SeqOneByteString_20ca(input, SourceLocation::CurrentIfDebug());
        let start_adr = SeqOneByteString::GetCharsAddress(seq_input.op_arrow().op_arrow().op_arrow());
        let result = Execute_Tagged_JSRegExp(
            regexp.op_deref(),
            input.op_deref(),
            0,
            start_adr,
            start_adr.wrapping_add(
                String_::length(&raw const (*seq_input.op_arrow().op_arrow().op_arrow()).base.base) as usize
            ),
            &raw mut captures as *mut i32,
        );
        let _cmp =
            base_CmpEQImpl_Result__Result__Result__Result__424_670ae(NativeRegExpMacroAssembler::SUCCESS, result);
        rt::check!(_cmp, V8_Fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        let _cmp = CmpEQImpl_i32_i32(-1, captures[0]);
        rt::check!(_cmp, V8_Fatal, c"-1 == captures[0]");
        let _cmp = CmpEQImpl_i32_i32(-1, captures[1]);
        rt::check!(_cmp, V8_Fatal, c"-1 == captures[1]");
        let _cmp = CmpEQImpl_i32_i32(-1, captures[2]);
        rt::check!(_cmp, V8_Fatal, c"-1 == captures[2]");
        let _cmp = CmpEQImpl_i32_i32(-1, captures[3]);
        rt::check!(_cmp, V8_Fatal, c"-1 == captures[3]");
    }
}

pub static RegExpTest_MacroAssemblerNativeSuccess_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_MacroAssemblerNativeSuccess_Test_test_info_() {
    *RegExpTest_MacroAssemblerNativeSuccess_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ec8b_4ec8b);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MacroAssemblerNativeSuccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    733,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                733,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                733,
            ),
            __Cr_unique_ptr_ec8b_4ec8b::release({
                *t_4.p() = make_unique_c606();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_MacroAssemblerNativeSuccess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeSimple_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeSimple_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSimple_Test),
    pub delete: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSimple_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSimple_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSimple_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSimple_Test),
    pub Setup: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSimple_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_MacroAssemblerNativeSimple_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_MacroAssemblerNativeSimple_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_MacroAssemblerNativeSimple_Test_vtable {
        destroy: RegExpTest_MacroAssemblerNativeSimple_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_MacroAssemblerNativeSimple_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_MacroAssemblerNativeSimple_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_MacroAssemblerNativeSimple_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_MacroAssemblerNativeSimple_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut initializer = rt::room!(ContextInitializer);
        ContextInitializer::ctor(&raw mut initializer);
        let _initializer = rt::guard(&raw mut initializer);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        rt::large!(m, RegExpMacroAssemblerX64);
        RegExpMacroAssemblerX64::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
            4,
        );
        let _m = rt::guard(m);
        let mut fail = Label::new();
        let mut backtrack = Label::new();
        RegExpMacroAssemblerX64::PushBacktrack(m, &raw mut fail);
        RegExpMacroAssemblerX64::CheckNotAtStart(m, 0, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            2,
            std::ptr::null_mut::<Label>(),
            true,
            1,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        RegExpMacroAssemblerX64::CheckNotCharacter(m, b'o' as u32, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            1,
            std::ptr::null_mut::<Label>(),
            false,
            1,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        RegExpMacroAssemblerX64::CheckNotCharacter(m, b'o' as u32, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            0,
            std::ptr::null_mut::<Label>(),
            false,
            1,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        RegExpMacroAssemblerX64::CheckNotCharacter(m, b'f' as u32, std::ptr::null_mut::<Label>());
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 0, 0);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 1, 3);
        RegExpMacroAssemblerX64::AdvanceCurrentPosition(m, 3);
        RegExpMacroAssemblerX64::PushBacktrack(m, &raw mut backtrack);
        RegExpMacroAssemblerX64::Succeed(m);
        RegExpMacroAssemblerX64::BindJumpTarget(m, &raw mut backtrack);
        RegExpMacroAssemblerX64::Backtrack(m);
        RegExpMacroAssemblerX64::BindJumpTarget(m, &raw mut fail);
        RegExpMacroAssemblerX64::Fail(m);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_5(
            factory,
            c"^foo".as_ptr() as *const [i8; 5],
            allocation_type::kYoung,
        ));
        let code_object =
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(RegExpMacroAssemblerX64::GetCode(
                m,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ));
        let code = TrustedCast_Code_Object_DirectHandle(code_object, SourceLocation::CurrentIfDebug());
        let regexp = CreateJSRegExp(source, code, false);
        let mut captures: [i32; 4] = [42, 37, 87, 117];
        let mut input = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_7(
            factory,
            c"foofoo".as_ptr() as *const [i8; 7],
            allocation_type::kYoung,
        ));
        let mut seq_input = Cast_SeqOneByteString_20ca(input, SourceLocation::CurrentIfDebug());
        let mut start_adr = SeqOneByteString::GetCharsAddress(seq_input.op_arrow().op_arrow().op_arrow());
        let mut result = Execute_Tagged_JSRegExp(
            regexp.op_deref(),
            input.op_deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String_::length(input.op_arrow().op_arrow().op_arrow()) as usize),
            &raw mut captures as *mut i32,
        );
        let _cmp =
            base_CmpEQImpl_Result__Result__Result__Result__424_670ae(NativeRegExpMacroAssembler::SUCCESS, result);
        rt::check!(_cmp, V8_Fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        let _cmp = CmpEQImpl_i32_i32(0, captures[0]);
        rt::check!(_cmp, V8_Fatal, c"0 == captures[0]");
        let _cmp = CmpEQImpl_i32_i32(3, captures[1]);
        rt::check!(_cmp, V8_Fatal, c"3 == captures[1]");
        let _cmp = CmpEQImpl_i32_i32(-1, captures[2]);
        rt::check!(_cmp, V8_Fatal, c"-1 == captures[2]");
        let _cmp = CmpEQImpl_i32_i32(-1, captures[3]);
        rt::check!(_cmp, V8_Fatal, c"-1 == captures[3]");
        input = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_10(
            factory,
            c"barbarbar".as_ptr() as *const [i8; 10],
            allocation_type::kYoung,
        ));
        seq_input = Cast_SeqOneByteString_20ca(input, SourceLocation::CurrentIfDebug());
        start_adr = SeqOneByteString::GetCharsAddress(seq_input.op_arrow().op_arrow().op_arrow());
        result = Execute_Tagged_JSRegExp(
            regexp.op_deref(),
            input.op_deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String_::length(input.op_arrow().op_arrow().op_arrow()) as usize),
            &raw mut captures as *mut i32,
        );
        let _cmp =
            base_CmpEQImpl_Result__Result__Result__Result__424_670ae(NativeRegExpMacroAssembler::FAILURE, result);
        rt::check!(_cmp, V8_Fatal, c"regexp::NativeRegExpMacroAssembler::FAILURE == result");
    }
}

pub static RegExpTest_MacroAssemblerNativeSimple_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_MacroAssemblerNativeSimple_Test_test_info_() {
    *RegExpTest_MacroAssemblerNativeSimple_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9737_89737);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MacroAssemblerNativeSimple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    764,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                764,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                764,
            ),
            __Cr_unique_ptr_9737_89737::release({
                *t_4.p() = make_unique_5348();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_MacroAssemblerNativeSimple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeSimpleUC16_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeSimpleUC16_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSimpleUC16_Test),
    pub delete: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSimpleUC16_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSimpleUC16_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSimpleUC16_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_MacroAssemblerNativeSimpleUC16_Test),
    pub Setup:
        unsafe fn(*mut RegExpTest_MacroAssemblerNativeSimpleUC16_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_MacroAssemblerNativeSimpleUC16_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_MacroAssemblerNativeSimpleUC16_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_MacroAssemblerNativeSimpleUC16_Test_vtable {
        destroy: RegExpTest_MacroAssemblerNativeSimpleUC16_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_MacroAssemblerNativeSimpleUC16_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_MacroAssemblerNativeSimpleUC16_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_MacroAssemblerNativeSimpleUC16_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_MacroAssemblerNativeSimpleUC16_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut initializer = rt::room!(ContextInitializer);
        ContextInitializer::ctor(&raw mut initializer);
        let _initializer = rt::guard(&raw mut initializer);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        rt::large!(m, RegExpMacroAssemblerX64);
        RegExpMacroAssemblerX64::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::UC16,
            4,
        );
        let _m = rt::guard(m);
        let mut fail = Label::new();
        let mut backtrack = Label::new();
        RegExpMacroAssemblerX64::PushBacktrack(m, &raw mut fail);
        RegExpMacroAssemblerX64::CheckNotAtStart(m, 0, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            2,
            std::ptr::null_mut::<Label>(),
            true,
            1,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        RegExpMacroAssemblerX64::CheckNotCharacter(m, b'o' as u32, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            1,
            std::ptr::null_mut::<Label>(),
            false,
            1,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        RegExpMacroAssemblerX64::CheckNotCharacter(m, b'o' as u32, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            0,
            std::ptr::null_mut::<Label>(),
            false,
            1,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        RegExpMacroAssemblerX64::CheckNotCharacter(m, b'f' as u32, std::ptr::null_mut::<Label>());
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 0, 0);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 1, 3);
        RegExpMacroAssemblerX64::AdvanceCurrentPosition(m, 3);
        RegExpMacroAssemblerX64::PushBacktrack(m, &raw mut backtrack);
        RegExpMacroAssemblerX64::Succeed(m);
        RegExpMacroAssemblerX64::BindJumpTarget(m, &raw mut backtrack);
        RegExpMacroAssemblerX64::Backtrack(m);
        RegExpMacroAssemblerX64::BindJumpTarget(m, &raw mut fail);
        RegExpMacroAssemblerX64::Fail(m);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_5(
            factory,
            c"^foo".as_ptr() as *const [i8; 5],
            allocation_type::kYoung,
        ));
        let code_object =
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(RegExpMacroAssemblerX64::GetCode(
                m,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ));
        let code = TrustedCast_Code_Object_DirectHandle(code_object, SourceLocation::CurrentIfDebug());
        let regexp = CreateJSRegExp(source, code, true);
        let mut captures: [i32; 4] = [42, 37, 87, 117];
        let mut input = DirectHandle_String_::new_String_(
            Factory::NewStringFromTwoByte(
                factory,
                Vector_const_u16::new_u16_ptr(
                    RegExpTest_MacroAssemblerNativeSimpleUC16_Test_TestBody_input_data.p() as *const u16,
                    6,
                ),
                allocation_type::kYoung,
            )
            .ToHandleChecked(),
        );
        let mut seq_input = Cast_SeqTwoByteString_c239(input, SourceLocation::CurrentIfDebug());
        let mut start_adr = SeqTwoByteString::GetCharsAddress(seq_input.op_arrow().op_arrow().op_arrow());
        let mut result = Execute_Tagged_JSRegExp(
            regexp.op_deref(),
            input.op_deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String_::length(input.op_arrow().op_arrow().op_arrow()) as usize),
            &raw mut captures as *mut i32,
        );
        let _cmp =
            base_CmpEQImpl_Result__Result__Result__Result__424_670ae(NativeRegExpMacroAssembler::SUCCESS, result);
        rt::check!(_cmp, V8_Fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        let _cmp = CmpEQImpl_i32_i32(0, captures[0]);
        rt::check!(_cmp, V8_Fatal, c"0 == captures[0]");
        let _cmp = CmpEQImpl_i32_i32(3, captures[1]);
        rt::check!(_cmp, V8_Fatal, c"3 == captures[1]");
        let _cmp = CmpEQImpl_i32_i32(-1, captures[2]);
        rt::check!(_cmp, V8_Fatal, c"-1 == captures[2]");
        let _cmp = CmpEQImpl_i32_i32(-1, captures[3]);
        rt::check!(_cmp, V8_Fatal, c"-1 == captures[3]");
        input = DirectHandle_String_::new_String_(
            Factory::NewStringFromTwoByte(
                factory,
                Vector_const_u16::new_u16_ptr(
                    RegExpTest_MacroAssemblerNativeSimpleUC16_Test_TestBody_input_data2.p() as *const u16,
                    9,
                ),
                allocation_type::kYoung,
            )
            .ToHandleChecked(),
        );
        seq_input = Cast_SeqTwoByteString_c239(input, SourceLocation::CurrentIfDebug());
        start_adr = SeqTwoByteString::GetCharsAddress(seq_input.op_arrow().op_arrow().op_arrow());
        result = Execute_Tagged_JSRegExp(
            regexp.op_deref(),
            input.op_deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String_::length(input.op_arrow().op_arrow().op_arrow()).wrapping_mul(2) as usize),
            &raw mut captures as *mut i32,
        );
        let _cmp =
            base_CmpEQImpl_Result__Result__Result__Result__424_670ae(NativeRegExpMacroAssembler::FAILURE, result);
        rt::check!(_cmp, V8_Fatal, c"regexp::NativeRegExpMacroAssembler::FAILURE == result");
    }
}

pub static RegExpTest_MacroAssemblerNativeSimpleUC16_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_MacroAssemblerNativeSimpleUC16_Test_test_info_() {
    *RegExpTest_MacroAssemblerNativeSimpleUC16_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ce68);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MacroAssemblerNativeSimpleUC16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    821,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                821,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                821,
            ),
            unique_ptr_ce68::release({
                *t_4.p() = make_unique_63c1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_MacroAssemblerNativeSimpleUC16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub static RegExpTest_MacroAssemblerNativeSimpleUC16_Test_TestBody_input_data: rt::Const<[u16; 6]> =
    rt::Const::new([b'f' as u16, b'o' as u16, b'o' as u16, b'f' as u16, b'o' as u16, 0x2603]);

pub static RegExpTest_MacroAssemblerNativeSimpleUC16_Test_TestBody_input_data2: rt::Const<[u16; 9]> = rt::Const::new([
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeBacktrack_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeBacktrack_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBacktrack_Test),
    pub delete: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBacktrack_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBacktrack_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBacktrack_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBacktrack_Test),
    pub Setup: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBacktrack_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_MacroAssemblerNativeBacktrack_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_MacroAssemblerNativeBacktrack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_MacroAssemblerNativeBacktrack_Test_vtable {
        destroy: RegExpTest_MacroAssemblerNativeBacktrack_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_MacroAssemblerNativeBacktrack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_MacroAssemblerNativeBacktrack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_MacroAssemblerNativeBacktrack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_MacroAssemblerNativeBacktrack_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut initializer = rt::room!(ContextInitializer);
        ContextInitializer::ctor(&raw mut initializer);
        let _initializer = rt::guard(&raw mut initializer);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        rt::large!(m, RegExpMacroAssemblerX64);
        RegExpMacroAssemblerX64::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
            0,
        );
        let _m = rt::guard(m);
        let mut fail = Label::new();
        let mut backtrack = Label::new();
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            10,
            &raw mut fail,
            true,
            1,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        RegExpMacroAssemblerX64::Succeed(m);
        RegExpMacroAssemblerX64::BindJumpTarget(m, &raw mut fail);
        RegExpMacroAssemblerX64::PushBacktrack(m, &raw mut backtrack);
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            10,
            std::ptr::null_mut::<Label>(),
            true,
            1,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        RegExpMacroAssemblerX64::Succeed(m);
        RegExpMacroAssemblerX64::BindJumpTarget(m, &raw mut backtrack);
        RegExpMacroAssemblerX64::Fail(m);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_11(
            factory,
            c"..........".as_ptr() as *const [i8; 11],
            allocation_type::kYoung,
        ));
        let code_object =
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(RegExpMacroAssemblerX64::GetCode(
                m,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ));
        let code = TrustedCast_Code_Object_DirectHandle(code_object, SourceLocation::CurrentIfDebug());
        let regexp = CreateJSRegExp(source, code, false);
        let input = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_7(
            factory,
            c"foofoo".as_ptr() as *const [i8; 7],
            allocation_type::kYoung,
        ));
        let seq_input = Cast_SeqOneByteString_20ca(input, SourceLocation::CurrentIfDebug());
        let start_adr = SeqOneByteString::GetCharsAddress(seq_input.op_arrow().op_arrow().op_arrow());
        let result = Execute_Tagged_JSRegExp(
            regexp.op_deref(),
            input.op_deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String_::length(input.op_arrow().op_arrow().op_arrow()) as usize),
            std::ptr::null_mut::<i32>(),
        );
        let _cmp =
            base_CmpEQImpl_Result__Result__Result__Result__424_670ae(NativeRegExpMacroAssembler::FAILURE, result);
        rt::check!(_cmp, V8_Fatal, c"regexp::NativeRegExpMacroAssembler::FAILURE == result");
    }
}

pub static RegExpTest_MacroAssemblerNativeBacktrack_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_MacroAssemblerNativeBacktrack_Test_test_info_() {
    *RegExpTest_MacroAssemblerNativeBacktrack_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a528);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MacroAssemblerNativeBacktrack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    888,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                888,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                888,
            ),
            unique_ptr_a528::release({
                *t_4.p() = __Cr_make_unique_c35f_712_7c35f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_MacroAssemblerNativeBacktrack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test),
    pub delete: unsafe fn(*mut RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test),
    pub Setup: unsafe fn(
        *mut RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_vtable {
        destroy: RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut initializer = rt::room!(ContextInitializer);
        ContextInitializer::ctor(&raw mut initializer);
        let _initializer = rt::guard(&raw mut initializer);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        rt::large!(m, RegExpMacroAssemblerX64);
        RegExpMacroAssemblerX64::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
            4,
        );
        let _m = rt::guard(m);
        let kMatched: i32 = 1;
        let kLabel: i32 = 2;
        let kBacktrack: i32 = 3;
        let mut on_label = Label::new();
        let mut on_backtrack = Label::new();
        RegExpMacroAssemblerX64::PushBacktrack(m, &raw mut on_backtrack);
        // All four characters as one word: bit 31 is bit 7 of the last character.
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            0,
            std::ptr::null_mut::<Label>(),
            true,
            4,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        RegExpMacroAssemblerX64::CheckCharacterAfterAnd(m, 0x80000000, 0x80000000, &raw mut on_label);
        // Two characters as a half-word: bit 15 is bit 7 of the second character.
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            0,
            std::ptr::null_mut::<Label>(),
            false,
            2,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        RegExpMacroAssemblerX64::CheckNotCharacterAfterAnd(m, 0, 0x8000, std::ptr::null_mut::<Label>());
        // Single characters.
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            0,
            std::ptr::null_mut::<Label>(),
            false,
            1,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        RegExpMacroAssemblerX64::CheckNotCharacterAfterAnd(m, 0, 0x80, std::ptr::null_mut::<Label>());
        RegExpMacroAssemblerX64::CheckNotCharacterAfterAnd(m, 1, 1, &raw mut on_label);
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            1,
            std::ptr::null_mut::<Label>(),
            false,
            1,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        RegExpMacroAssemblerX64::CheckCharacterAfterAnd(m, 0, 0x40, std::ptr::null_mut::<Label>());
        RegExpMacroAssemblerX64::CheckCharacterAfterAnd(m, 0x20, 0x20, &raw mut on_label);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 0, 0);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 1, 4);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 2, kMatched);
        RegExpMacroAssemblerX64::Succeed(m);
        RegExpMacroAssemblerX64::Bind(m, &raw mut on_label);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 2, kLabel);
        RegExpMacroAssemblerX64::Succeed(m);
        RegExpMacroAssemblerX64::BindJumpTarget(m, &raw mut on_backtrack);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 2, kBacktrack);
        RegExpMacroAssemblerX64::Succeed(m);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_5(
            factory,
            c"....".as_ptr() as *const [i8; 5],
            allocation_type::kYoung,
        ));
        let code_object =
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(RegExpMacroAssemblerX64::GetCode(
                m,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ));
        let code = TrustedCast_Code_Object_DirectHandle(code_object, SourceLocation::CurrentIfDebug());
        let regexp = CreateJSRegExp(source, code, false);
        let mut cases: [RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_TestBody_Struct; 7] = [
            RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_TestBody_Struct {
                input: c"aBcD".as_ptr(),
                exit: kMatched,
            },
            RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_TestBody_Struct {
                input: c"aBc\xc4".as_ptr(),
                exit: kLabel,
            },
            RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_TestBody_Struct {
                input: c"a\xc2cD".as_ptr(),
                exit: kBacktrack,
            },
            RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_TestBody_Struct {
                input: c"\xe1BcD".as_ptr(),
                exit: kBacktrack,
            },
            RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_TestBody_Struct {
                input: c"bBcD".as_ptr(),
                exit: kLabel,
            },
            RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_TestBody_Struct {
                input: c"a\x02cD".as_ptr(),
                exit: kBacktrack,
            },
            RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_TestBody_Struct {
                input: c"abcD".as_ptr(),
                exit: kLabel,
            },
        ];
        for c in rt::each_in(&raw mut cases) {
            let input = DirectHandle_String_::new_String_(
                FactoryBase_Factory::NewStringFromOneByte(
                    factory as *mut FactoryBase_Factory,
                    OneByteVector((*c).input),
                    allocation_type::kYoung,
                )
                .ToHandleChecked(),
            );
            let seq_input = Cast_SeqOneByteString_20ca(input, SourceLocation::CurrentIfDebug());
            let start_adr = SeqOneByteString::GetCharsAddress(seq_input.op_arrow().op_arrow().op_arrow());
            let mut captures: [i32; 4] = [42, 37, 87, 117];
            let result = Execute_Tagged_JSRegExp(
                regexp.op_deref(),
                input.op_deref(),
                0,
                start_adr,
                start_adr.wrapping_add(String_::length(input.op_arrow().op_arrow().op_arrow()) as usize),
                &raw mut captures as *mut i32,
            );
            let _cmp =
                base_CmpEQImpl_Result__Result__Result__Result__424_670ae(NativeRegExpMacroAssembler::SUCCESS, result);
            rt::check!(_cmp, V8_Fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
            let _cmp = CmpEQImpl_i32_i32((*c).exit, captures[2]);
            rt::check!(_cmp, V8_Fatal, c"c.exit == captures[2]");
            let _cmp = CmpEQImpl_i32_i32(if (*c).exit == kMatched { 0 } else { -1 }, captures[0]);
            rt::check!(_cmp, V8_Fatal, c"c.exit == kMatched ? 0 : -1 == captures[0]");
            let _cmp = CmpEQImpl_i32_i32(if (*c).exit == kMatched { 4 } else { -1 }, captures[1]);
            rt::check!(_cmp, V8_Fatal, c"c.exit == kMatched ? 4 : -1 == captures[1]");
            let _cmp = CmpEQImpl_i32_i32(-1, captures[3]);
            rt::check!(_cmp, V8_Fatal, c"-1 == captures[3]");
        }
    }
}

pub static RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_test_info_() {
    *RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b496);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MacroAssemblerNativeCheckCharacterAfterAndSingleBit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    929,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                929,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                929,
            ),
            unique_ptr_b496::release({
                *t_4.p() = make_unique_39c7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeCheckCharacterAfterAndSingleBit_Test_TestBody_Struct {
    pub input: *const i8,
    pub exit: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test),
    pub delete: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test),
    pub Setup: unsafe fn(
        *mut RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test_vtable {
        destroy: RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut initializer = rt::room!(ContextInitializer);
        ContextInitializer::ctor(&raw mut initializer);
        let _initializer = rt::guard(&raw mut initializer);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        rt::large!(m, RegExpMacroAssemblerX64);
        RegExpMacroAssemblerX64::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
            4,
        );
        let _m = rt::guard(m);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 0, 0);
        RegExpMacroAssemblerX64::AdvanceCurrentPosition(m, 2);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 1, 0);
        let mut nomatch = Label::new();
        RegExpMacroAssemblerX64::CheckNotBackReference(m, 0, false, &raw mut nomatch);
        RegExpMacroAssemblerX64::Fail(m);
        RegExpMacroAssemblerX64::Bind(m, &raw mut nomatch);
        RegExpMacroAssemblerX64::AdvanceCurrentPosition(m, 2);
        let mut missing_match = Label::new();
        RegExpMacroAssemblerX64::CheckNotBackReference(m, 0, false, &raw mut missing_match);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 2, 0);
        RegExpMacroAssemblerX64::Succeed(m);
        RegExpMacroAssemblerX64::Bind(m, &raw mut missing_match);
        RegExpMacroAssemblerX64::Fail(m);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_9(
            factory,
            c"^(..)..\x01".as_ptr() as *const [i8; 9],
            allocation_type::kYoung,
        ));
        let code_object =
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(RegExpMacroAssemblerX64::GetCode(
                m,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ));
        let code = TrustedCast_Code_Object_DirectHandle(code_object, SourceLocation::CurrentIfDebug());
        let regexp = CreateJSRegExp(source, code, false);
        let input = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_7(
            factory,
            c"fooofo".as_ptr() as *const [i8; 7],
            allocation_type::kYoung,
        ));
        let seq_input = Cast_SeqOneByteString_20ca(input, SourceLocation::CurrentIfDebug());
        let start_adr = SeqOneByteString::GetCharsAddress(seq_input.op_arrow().op_arrow().op_arrow());
        let mut output = rt::room!([i32; 4]);
        let result = Execute_Tagged_JSRegExp(
            regexp.op_deref(),
            input.op_deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String_::length(input.op_arrow().op_arrow().op_arrow()) as usize),
            &raw mut output as *mut i32,
        );
        let _cmp =
            base_CmpEQImpl_Result__Result__Result__Result__424_670ae(NativeRegExpMacroAssembler::SUCCESS, result);
        rt::check!(_cmp, V8_Fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        let _cmp = CmpEQImpl_i32_i32(0, output[0]);
        rt::check!(_cmp, V8_Fatal, c"0 == output[0]");
        let _cmp = CmpEQImpl_i32_i32(2, output[1]);
        rt::check!(_cmp, V8_Fatal, c"2 == output[1]");
        let _cmp = CmpEQImpl_i32_i32(6, output[2]);
        rt::check!(_cmp, V8_Fatal, c"6 == output[2]");
        let _cmp = CmpEQImpl_i32_i32(-1, output[3]);
        rt::check!(_cmp, V8_Fatal, c"-1 == output[3]");
    }
}

pub static RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test_test_info_() {
    *RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4ffc);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MacroAssemblerNativeBackReferenceLATIN1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1012,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1012,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1012,
            ),
            unique_ptr_4ffc::release({
                *t_4.p() = make_unique_c541();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_MacroAssemblerNativeBackReferenceLATIN1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test),
    pub delete: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test),
    pub Setup: unsafe fn(
        *mut RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test_vtable {
        destroy: RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut initializer = rt::room!(ContextInitializer);
        ContextInitializer::ctor(&raw mut initializer);
        let _initializer = rt::guard(&raw mut initializer);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        rt::large!(m, RegExpMacroAssemblerX64);
        RegExpMacroAssemblerX64::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::UC16,
            4,
        );
        let _m = rt::guard(m);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 0, 0);
        RegExpMacroAssemblerX64::AdvanceCurrentPosition(m, 2);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 1, 0);
        let mut nomatch = Label::new();
        RegExpMacroAssemblerX64::CheckNotBackReference(m, 0, false, &raw mut nomatch);
        RegExpMacroAssemblerX64::Fail(m);
        RegExpMacroAssemblerX64::Bind(m, &raw mut nomatch);
        RegExpMacroAssemblerX64::AdvanceCurrentPosition(m, 2);
        let mut missing_match = Label::new();
        RegExpMacroAssemblerX64::CheckNotBackReference(m, 0, false, &raw mut missing_match);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 2, 0);
        RegExpMacroAssemblerX64::Succeed(m);
        RegExpMacroAssemblerX64::Bind(m, &raw mut missing_match);
        RegExpMacroAssemblerX64::Fail(m);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_9(
            factory,
            c"^(..)..\x01".as_ptr() as *const [i8; 9],
            allocation_type::kYoung,
        ));
        let code_object =
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(RegExpMacroAssemblerX64::GetCode(
                m,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ));
        let code = TrustedCast_Code_Object_DirectHandle(code_object, SourceLocation::CurrentIfDebug());
        let regexp = CreateJSRegExp(source, code, true);
        let input = DirectHandle_String_::new_String_(
            Factory::NewStringFromTwoByte(
                factory,
                Vector_const_u16::new_u16_ptr(
                    RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test_TestBody_input_data.p() as *const u16,
                    6,
                ),
                allocation_type::kYoung,
            )
            .ToHandleChecked(),
        );
        let seq_input = Cast_SeqTwoByteString_c239(input, SourceLocation::CurrentIfDebug());
        let start_adr = SeqTwoByteString::GetCharsAddress(seq_input.op_arrow().op_arrow().op_arrow());
        let mut output = rt::room!([i32; 4]);
        let result = Execute_Tagged_JSRegExp(
            regexp.op_deref(),
            input.op_deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String_::length(input.op_arrow().op_arrow().op_arrow()).wrapping_mul(2) as usize),
            &raw mut output as *mut i32,
        );
        let _cmp =
            base_CmpEQImpl_Result__Result__Result__Result__424_670ae(NativeRegExpMacroAssembler::SUCCESS, result);
        rt::check!(_cmp, V8_Fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        let _cmp = CmpEQImpl_i32_i32(0, output[0]);
        rt::check!(_cmp, V8_Fatal, c"0 == output[0]");
        let _cmp = CmpEQImpl_i32_i32(2, output[1]);
        rt::check!(_cmp, V8_Fatal, c"2 == output[1]");
        let _cmp = CmpEQImpl_i32_i32(6, output[2]);
        rt::check!(_cmp, V8_Fatal, c"6 == output[2]");
        let _cmp = CmpEQImpl_i32_i32(-1, output[3]);
        rt::check!(_cmp, V8_Fatal, c"-1 == output[3]");
    }
}

pub static RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test_test_info_() {
    *RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d533);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MacroAssemblerNativeBackReferenceUC16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1056,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1056,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1056,
            ),
            unique_ptr_d533::release({
                *t_4.p() = __Cr_make_unique_b448_712_6b448();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub static RegExpTest_MacroAssemblerNativeBackReferenceUC16_Test_TestBody_input_data: rt::Const<[u16; 6]> =
    rt::Const::new([b'f' as u16, 0x2028, b'o' as u16, b'o' as u16, b'f' as u16, 0x2028]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblernativeAtStart_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblernativeAtStart_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_MacroAssemblernativeAtStart_Test),
    pub delete: unsafe fn(*mut RegExpTest_MacroAssemblernativeAtStart_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_MacroAssemblernativeAtStart_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_MacroAssemblernativeAtStart_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_MacroAssemblernativeAtStart_Test),
    pub Setup: unsafe fn(*mut RegExpTest_MacroAssemblernativeAtStart_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_MacroAssemblernativeAtStart_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_MacroAssemblernativeAtStart_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_MacroAssemblernativeAtStart_Test_vtable {
        destroy: RegExpTest_MacroAssemblernativeAtStart_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_MacroAssemblernativeAtStart_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_MacroAssemblernativeAtStart_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_MacroAssemblernativeAtStart_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_MacroAssemblernativeAtStart_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut initializer = rt::room!(ContextInitializer);
        ContextInitializer::ctor(&raw mut initializer);
        let _initializer = rt::guard(&raw mut initializer);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        rt::large!(m, RegExpMacroAssemblerX64);
        RegExpMacroAssemblerX64::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
            0,
        );
        let _m = rt::guard(m);
        let mut not_at_start = Label::new();
        let mut newline = Label::new();
        let mut fail = Label::new();
        RegExpMacroAssemblerX64::CheckNotAtStart(m, 0, &raw mut not_at_start);
        // Check that prevchar = '\n' and current = 'f'.
        RegExpMacroAssemblerX64::CheckCharacter(m, b'\n' as u32, &raw mut newline);
        RegExpMacroAssemblerX64::BindJumpTarget(m, &raw mut fail);
        RegExpMacroAssemblerX64::Fail(m);
        RegExpMacroAssemblerX64::Bind(m, &raw mut newline);
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            0,
            &raw mut fail,
            true,
            1,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        RegExpMacroAssemblerX64::CheckNotCharacter(m, b'f' as u32, &raw mut fail);
        RegExpMacroAssemblerX64::Succeed(m);
        RegExpMacroAssemblerX64::Bind(m, &raw mut not_at_start);
        // Check that prevchar = 'o' and current = 'b'.
        let mut prevo = Label::new();
        RegExpMacroAssemblerX64::CheckCharacter(m, b'o' as u32, &raw mut prevo);
        RegExpMacroAssemblerX64::Fail(m);
        RegExpMacroAssemblerX64::Bind(m, &raw mut prevo);
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            0,
            &raw mut fail,
            true,
            1,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        RegExpMacroAssemblerX64::CheckNotCharacter(m, b'b' as u32, &raw mut fail);
        RegExpMacroAssemblerX64::Succeed(m);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_8(
            factory,
            c"(^f|ob)".as_ptr() as *const [i8; 8],
            allocation_type::kYoung,
        ));
        let code_object =
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(RegExpMacroAssemblerX64::GetCode(
                m,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ));
        let code = TrustedCast_Code_Object_DirectHandle(code_object, SourceLocation::CurrentIfDebug());
        let regexp = CreateJSRegExp(source, code, false);
        let input = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_7(
            factory,
            c"foobar".as_ptr() as *const [i8; 7],
            allocation_type::kYoung,
        ));
        let seq_input = Cast_SeqOneByteString_20ca(input, SourceLocation::CurrentIfDebug());
        let start_adr = SeqOneByteString::GetCharsAddress(seq_input.op_arrow().op_arrow().op_arrow());
        let mut result = Execute_Tagged_JSRegExp(
            regexp.op_deref(),
            input.op_deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String_::length(input.op_arrow().op_arrow().op_arrow()) as usize),
            std::ptr::null_mut::<i32>(),
        );
        let _cmp =
            base_CmpEQImpl_Result__Result__Result__Result__424_670ae(NativeRegExpMacroAssembler::SUCCESS, result);
        rt::check!(_cmp, V8_Fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        result = Execute_Tagged_JSRegExp(
            regexp.op_deref(),
            input.op_deref(),
            3,
            start_adr.wrapping_add(3),
            start_adr.wrapping_add(String_::length(input.op_arrow().op_arrow().op_arrow()) as usize),
            std::ptr::null_mut::<i32>(),
        );
        let _cmp =
            base_CmpEQImpl_Result__Result__Result__Result__424_670ae(NativeRegExpMacroAssembler::SUCCESS, result);
        rt::check!(_cmp, V8_Fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
    }
}

pub static RegExpTest_MacroAssemblernativeAtStart_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_MacroAssemblernativeAtStart_Test_test_info_() {
    *RegExpTest_MacroAssemblernativeAtStart_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e415_c643e11f6aa8e415);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MacroAssemblernativeAtStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1104,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1104,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1104,
            ),
            __Cr_unique_ptr_e415_c643e11f6aa8e415::release({
                *t_4.p() = make_unique_47b0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_MacroAssemblernativeAtStart_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeBackRefNoCase_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeBackRefNoCase_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBackRefNoCase_Test),
    pub delete: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBackRefNoCase_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBackRefNoCase_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBackRefNoCase_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_MacroAssemblerNativeBackRefNoCase_Test),
    pub Setup:
        unsafe fn(*mut RegExpTest_MacroAssemblerNativeBackRefNoCase_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_MacroAssemblerNativeBackRefNoCase_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_MacroAssemblerNativeBackRefNoCase_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_MacroAssemblerNativeBackRefNoCase_Test_vtable {
        destroy: RegExpTest_MacroAssemblerNativeBackRefNoCase_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_MacroAssemblerNativeBackRefNoCase_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_MacroAssemblerNativeBackRefNoCase_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_MacroAssemblerNativeBackRefNoCase_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_MacroAssemblerNativeBackRefNoCase_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut initializer = rt::room!(ContextInitializer);
        ContextInitializer::ctor(&raw mut initializer);
        let _initializer = rt::guard(&raw mut initializer);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        rt::large!(m, RegExpMacroAssemblerX64);
        RegExpMacroAssemblerX64::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
            4,
        );
        let _m = rt::guard(m);
        let mut fail = Label::new();
        let mut succ = Label::new();
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 0, 0);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 2, 0);
        RegExpMacroAssemblerX64::AdvanceCurrentPosition(m, 3);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 3, 0);
        RegExpMacroAssemblerX64::CheckNotBackReferenceIgnoreCase(m, 2, false, false, &raw mut fail);
        RegExpMacroAssemblerX64::CheckNotBackReferenceIgnoreCase(m, 2, false, false, &raw mut fail);
        let mut expected_fail = Label::new();
        RegExpMacroAssemblerX64::CheckNotBackReferenceIgnoreCase(m, 2, false, false, &raw mut expected_fail);
        RegExpMacroAssemblerX64::BindJumpTarget(m, &raw mut fail);
        RegExpMacroAssemblerX64::Fail(m);
        RegExpMacroAssemblerX64::Bind(m, &raw mut expected_fail);
        RegExpMacroAssemblerX64::AdvanceCurrentPosition(m, 3);
        RegExpMacroAssemblerX64::CheckNotBackReferenceIgnoreCase(m, 2, false, false, &raw mut succ);
        RegExpMacroAssemblerX64::Fail(m);
        RegExpMacroAssemblerX64::Bind(m, &raw mut succ);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 1, 0);
        RegExpMacroAssemblerX64::Succeed(m);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_22(
            factory,
            c"^(abc)\x01\x01(?!\x01)...(?!\x01)".as_ptr() as *const [i8; 22],
            allocation_type::kYoung,
        ));
        let code_object =
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(RegExpMacroAssemblerX64::GetCode(
                m,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ));
        let code = TrustedCast_Code_Object_DirectHandle(code_object, SourceLocation::CurrentIfDebug());
        let regexp = CreateJSRegExp(source, code, false);
        let input = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_15(
            factory,
            c"aBcAbCABCxYzab".as_ptr() as *const [i8; 15],
            allocation_type::kYoung,
        ));
        let seq_input = Cast_SeqOneByteString_20ca(input, SourceLocation::CurrentIfDebug());
        let start_adr = SeqOneByteString::GetCharsAddress(seq_input.op_arrow().op_arrow().op_arrow());
        let mut output = rt::room!([i32; 4]);
        let result = Execute_Tagged_JSRegExp(
            regexp.op_deref(),
            input.op_deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String_::length(input.op_arrow().op_arrow().op_arrow()) as usize),
            &raw mut output as *mut i32,
        );
        let _cmp =
            base_CmpEQImpl_Result__Result__Result__Result__424_670ae(NativeRegExpMacroAssembler::SUCCESS, result);
        rt::check!(_cmp, V8_Fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        let _cmp = CmpEQImpl_i32_i32(0, output[0]);
        rt::check!(_cmp, V8_Fatal, c"0 == output[0]");
        let _cmp = CmpEQImpl_i32_i32(12, output[1]);
        rt::check!(_cmp, V8_Fatal, c"12 == output[1]");
        let _cmp = CmpEQImpl_i32_i32(0, output[2]);
        rt::check!(_cmp, V8_Fatal, c"0 == output[2]");
        let _cmp = CmpEQImpl_i32_i32(3, output[3]);
        rt::check!(_cmp, V8_Fatal, c"3 == output[3]");
    }
}

pub static RegExpTest_MacroAssemblerNativeBackRefNoCase_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_MacroAssemblerNativeBackRefNoCase_Test_test_info_() {
    *RegExpTest_MacroAssemblerNativeBackRefNoCase_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c6bc);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MacroAssemblerNativeBackRefNoCase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1154,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1154,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1154,
            ),
            unique_ptr_c6bc::release({
                *t_4.p() = make_unique_9ba3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_MacroAssemblerNativeBackRefNoCase_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeRegisters_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeRegisters_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_MacroAssemblerNativeRegisters_Test),
    pub delete: unsafe fn(*mut RegExpTest_MacroAssemblerNativeRegisters_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_MacroAssemblerNativeRegisters_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_MacroAssemblerNativeRegisters_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_MacroAssemblerNativeRegisters_Test),
    pub Setup: unsafe fn(*mut RegExpTest_MacroAssemblerNativeRegisters_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_MacroAssemblerNativeRegisters_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_MacroAssemblerNativeRegisters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_MacroAssemblerNativeRegisters_Test_vtable {
        destroy: RegExpTest_MacroAssemblerNativeRegisters_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_MacroAssemblerNativeRegisters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_MacroAssemblerNativeRegisters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_MacroAssemblerNativeRegisters_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_MacroAssemblerNativeRegisters_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut initializer = rt::room!(ContextInitializer);
        ContextInitializer::ctor(&raw mut initializer);
        let _initializer = rt::guard(&raw mut initializer);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        rt::large!(m, RegExpMacroAssemblerX64);
        RegExpMacroAssemblerX64::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
            6,
        );
        let _m = rt::guard(m);
        let mut foo_chars: [u16; 3] = [b'f' as u16, b'o' as u16, b'o' as u16];
        let foo = Vector_const_u16::new_u16_ptr(&raw mut foo_chars as *const u16, 3);
        let mut fail = Label::new();
        let mut backtrack = Label::new();
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, out1 as i32, 0);
        RegExpMacroAssemblerX64::PushRegister(
            m,
            out1 as i32,
            reg_exp_macro_assembler_stack_check_flag::kNoStackLimitCheck,
        );
        RegExpMacroAssemblerX64::PushBacktrack(m, &raw mut backtrack);
        RegExpMacroAssemblerX64::WriteStackPointerToRegister(m, sp as i32);
        // Fill stack and registers
        RegExpMacroAssemblerX64::AdvanceCurrentPosition(m, 2);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, out1 as i32, 0);
        RegExpMacroAssemblerX64::PushRegister(
            m,
            out1 as i32,
            reg_exp_macro_assembler_stack_check_flag::kNoStackLimitCheck,
        );
        RegExpMacroAssemblerX64::PushBacktrack(m, &raw mut fail);
        // Drop backtrack stack frames.
        RegExpMacroAssemblerX64::ReadStackPointerFromRegister(m, sp as i32);
        // And take the first backtrack (to &backtrack)
        RegExpMacroAssemblerX64::Backtrack(m);
        RegExpMacroAssemblerX64::PushCurrentPosition(m);
        RegExpMacroAssemblerX64::AdvanceCurrentPosition(m, 2);
        RegExpMacroAssemblerX64::PopCurrentPosition(m);
        RegExpMacroAssemblerX64::BindJumpTarget(m, &raw mut backtrack);
        RegExpMacroAssemblerX64::PopRegister(m, out1 as i32);
        RegExpMacroAssemblerX64::ReadCurrentPositionFromRegister(m, out1 as i32);
        RegExpMacroAssemblerX64::AdvanceCurrentPosition(m, 3);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, out2 as i32, 0);
        let mut loop_ = Label::new();
        RegExpMacroAssemblerX64::SetRegister(m, loop_cnt as i32, 0);
        RegExpMacroAssemblerX64::Bind(m, &raw mut loop_);
        RegExpMacroAssemblerX64::AdvanceRegister(m, loop_cnt as i32, 1);
        RegExpMacroAssemblerX64::AdvanceCurrentPosition(m, 1);
        RegExpMacroAssemblerX64::IfRegisterLT(m, loop_cnt as i32, 3, &raw mut loop_);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, out3 as i32, 0);
        let mut loop2 = Label::new();
        RegExpMacroAssemblerX64::SetRegister(m, loop_cnt as i32, 2);
        RegExpMacroAssemblerX64::Bind(m, &raw mut loop2);
        RegExpMacroAssemblerX64::AdvanceRegister(m, loop_cnt as i32, -1);
        RegExpMacroAssemblerX64::AdvanceCurrentPosition(m, 1);
        RegExpMacroAssemblerX64::IfRegisterGE(m, loop_cnt as i32, 0, &raw mut loop2);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, out4 as i32, 0);
        let mut loop3 = Label::new();
        let mut exit_loop3 = Label::new();
        RegExpMacroAssemblerX64::PushRegister(
            m,
            out4 as i32,
            reg_exp_macro_assembler_stack_check_flag::kNoStackLimitCheck,
        );
        RegExpMacroAssemblerX64::PushRegister(
            m,
            out4 as i32,
            reg_exp_macro_assembler_stack_check_flag::kNoStackLimitCheck,
        );
        RegExpMacroAssemblerX64::ReadCurrentPositionFromRegister(m, out3 as i32);
        RegExpMacroAssemblerX64::Bind(m, &raw mut loop3);
        RegExpMacroAssemblerX64::AdvanceCurrentPosition(m, 1);
        RegExpMacroAssemblerX64::CheckFixedLengthLoop(m, &raw mut exit_loop3);
        RegExpMacroAssemblerX64::GoTo(m, &raw mut loop3);
        RegExpMacroAssemblerX64::Bind(m, &raw mut exit_loop3);
        RegExpMacroAssemblerX64::PopCurrentPosition(m);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, out5 as i32, 0);
        RegExpMacroAssemblerX64::Succeed(m);
        RegExpMacroAssemblerX64::BindJumpTarget(m, &raw mut fail);
        RegExpMacroAssemblerX64::Fail(m);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_12(
            factory,
            c"<loop test>".as_ptr() as *const [i8; 12],
            allocation_type::kYoung,
        ));
        let code_object =
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(RegExpMacroAssemblerX64::GetCode(
                m,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ));
        let code = TrustedCast_Code_Object_DirectHandle(code_object, SourceLocation::CurrentIfDebug());
        let regexp = CreateJSRegExp(source, code, false);
        // String long enough for test (content doesn't matter).
        let input = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_16(
            factory,
            c"foofoofoofoofoo".as_ptr() as *const [i8; 16],
            allocation_type::kYoung,
        ));
        let seq_input = Cast_SeqOneByteString_20ca(input, SourceLocation::CurrentIfDebug());
        let start_adr = SeqOneByteString::GetCharsAddress(seq_input.op_arrow().op_arrow().op_arrow());
        rt::large!(output, [i32; 6]);
        let result = Execute_Tagged_JSRegExp(
            regexp.op_deref(),
            input.op_deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String_::length(input.op_arrow().op_arrow().op_arrow()) as usize),
            output as *mut i32,
        );
        let _cmp =
            base_CmpEQImpl_Result__Result__Result__Result__424_670ae(NativeRegExpMacroAssembler::SUCCESS, result);
        rt::check!(_cmp, V8_Fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        let _cmp = CmpEQImpl_i32_i32(0, (*output)[0]);
        rt::check!(_cmp, V8_Fatal, c"0 == output[0]");
        let _cmp = CmpEQImpl_i32_i32(3, (*output)[1]);
        rt::check!(_cmp, V8_Fatal, c"3 == output[1]");
        let _cmp = CmpEQImpl_i32_i32(6, (*output)[2]);
        rt::check!(_cmp, V8_Fatal, c"6 == output[2]");
        let _cmp = CmpEQImpl_i32_i32(9, (*output)[3]);
        rt::check!(_cmp, V8_Fatal, c"9 == output[3]");
        let _cmp = CmpEQImpl_i32_i32(9, (*output)[4]);
        rt::check!(_cmp, V8_Fatal, c"9 == output[4]");
        let _cmp = CmpEQImpl_i32_i32(-1, (*output)[5]);
        rt::check!(_cmp, V8_Fatal, c"-1 == output[5]");
    }
}

pub static RegExpTest_MacroAssemblerNativeRegisters_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_MacroAssemblerNativeRegisters_Test_test_info_() {
    *RegExpTest_MacroAssemblerNativeRegisters_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f4cc);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MacroAssemblerNativeRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1207,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1207,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1207,
            ),
            unique_ptr_f4cc::release({
                *t_4.p() = __Cr_make_unique_bb7b_712_8bb7b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_MacroAssemblerNativeRegisters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub type RegExpTest_MacroAssemblerNativeRegisters_Test_TestBody_registers = u32;
pub const out1: RegExpTest_MacroAssemblerNativeRegisters_Test_TestBody_registers = 0;
pub const out2: RegExpTest_MacroAssemblerNativeRegisters_Test_TestBody_registers = 1;
pub const out3: RegExpTest_MacroAssemblerNativeRegisters_Test_TestBody_registers = 2;
pub const out4: RegExpTest_MacroAssemblerNativeRegisters_Test_TestBody_registers = 3;
pub const out5: RegExpTest_MacroAssemblerNativeRegisters_Test_TestBody_registers = 4;
pub const out6: RegExpTest_MacroAssemblerNativeRegisters_Test_TestBody_registers = 5;
pub const sp: RegExpTest_MacroAssemblerNativeRegisters_Test_TestBody_registers = 6;
pub const loop_cnt: RegExpTest_MacroAssemblerNativeRegisters_Test_TestBody_registers = 7;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerStackOverflow_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerStackOverflow_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_MacroAssemblerStackOverflow_Test),
    pub delete: unsafe fn(*mut RegExpTest_MacroAssemblerStackOverflow_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_MacroAssemblerStackOverflow_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_MacroAssemblerStackOverflow_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_MacroAssemblerStackOverflow_Test),
    pub Setup: unsafe fn(*mut RegExpTest_MacroAssemblerStackOverflow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_MacroAssemblerStackOverflow_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_MacroAssemblerStackOverflow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_MacroAssemblerStackOverflow_Test_vtable {
        destroy: RegExpTest_MacroAssemblerStackOverflow_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_MacroAssemblerStackOverflow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_MacroAssemblerStackOverflow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_MacroAssemblerStackOverflow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_MacroAssemblerStackOverflow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut initializer = rt::room!(ContextInitializer);
        ContextInitializer::ctor(&raw mut initializer);
        let _initializer = rt::guard(&raw mut initializer);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        rt::large!(m, RegExpMacroAssemblerX64);
        RegExpMacroAssemblerX64::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
            0,
        );
        let _m = rt::guard(m);
        let mut loop_ = Label::new();
        RegExpMacroAssemblerX64::Bind(m, &raw mut loop_);
        RegExpMacroAssemblerX64::PushBacktrack(m, &raw mut loop_);
        RegExpMacroAssemblerX64::GoTo(m, &raw mut loop_);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_22(
            factory,
            c"<stack overflow test>".as_ptr() as *const [i8; 22],
            allocation_type::kYoung,
        ));
        let code_object =
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(RegExpMacroAssemblerX64::GetCode(
                m,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ));
        let code = TrustedCast_Code_Object_DirectHandle(code_object, SourceLocation::CurrentIfDebug());
        let regexp = CreateJSRegExp(source, code, false);
        // String long enough for test (content doesn't matter).
        let input = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_6(
            factory,
            c"dummy".as_ptr() as *const [i8; 6],
            allocation_type::kYoung,
        ));
        let seq_input = Cast_SeqOneByteString_20ca(input, SourceLocation::CurrentIfDebug());
        let start_adr = SeqOneByteString::GetCharsAddress(seq_input.op_arrow().op_arrow().op_arrow());
        let result = Execute_Tagged_JSRegExp(
            regexp.op_deref(),
            input.op_deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String_::length(input.op_arrow().op_arrow().op_arrow()) as usize),
            std::ptr::null_mut::<i32>(),
        );
        let _cmp =
            base_CmpEQImpl_Result__Result__Result__Result__424_670ae(NativeRegExpMacroAssembler::EXCEPTION, result);
        rt::check!(_cmp, V8_Fatal, c"regexp::NativeRegExpMacroAssembler::EXCEPTION == result");
        rt::check!(
            Isolate::has_exception(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
            V8_Fatal,
            c"isolate()->has_exception()"
        );
        Isolate::clear_exception(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate));
    }
}

pub static RegExpTest_MacroAssemblerStackOverflow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_MacroAssemblerStackOverflow_Test_test_info_() {
    *RegExpTest_MacroAssemblerStackOverflow_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ea4d);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MacroAssemblerStackOverflow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1309,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1309,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1309,
            ),
            unique_ptr_ea4d::release({
                *t_4.p() = make_unique_2a7c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_MacroAssemblerStackOverflow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test),
    pub delete: unsafe fn(*mut RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test),
    pub Setup:
        unsafe fn(*mut RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test_vtable {
        destroy: RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut initializer = rt::room!(ContextInitializer);
        ContextInitializer::ctor(&raw mut initializer);
        let _initializer = rt::guard(&raw mut initializer);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        rt::large!(m, RegExpMacroAssemblerX64);
        RegExpMacroAssemblerX64::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
            2,
        );
        let _m = rt::guard(m);
        // At least 2048, to ensure the allocated space for registers
        // span one full page.
        let large_number: i32 = 8000;
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, large_number, 42);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 0, 0);
        RegExpMacroAssemblerX64::WriteCurrentPositionToRegister(m, 1, 1);
        let mut done = Label::new();
        RegExpMacroAssemblerX64::CheckNotBackReference(m, 0, false, &raw mut done);
        RegExpMacroAssemblerX64::Bind(m, &raw mut done);
        RegExpMacroAssemblerX64::PushRegister(
            m,
            large_number,
            reg_exp_macro_assembler_stack_check_flag::kNoStackLimitCheck,
        );
        RegExpMacroAssemblerX64::PopRegister(m, 1);
        RegExpMacroAssemblerX64::Succeed(m);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_27(
            factory,
            c"<huge register space test>".as_ptr() as *const [i8; 27],
            allocation_type::kYoung,
        ));
        let code_object =
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(RegExpMacroAssemblerX64::GetCode(
                m,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ));
        let code = TrustedCast_Code_Object_DirectHandle(code_object, SourceLocation::CurrentIfDebug());
        let regexp = CreateJSRegExp(source, code, false);
        // String long enough for test (content doesn't matter).
        let input = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_12(
            factory,
            c"sample text".as_ptr() as *const [i8; 12],
            allocation_type::kYoung,
        ));
        let seq_input = Cast_SeqOneByteString_20ca(input, SourceLocation::CurrentIfDebug());
        let start_adr = SeqOneByteString::GetCharsAddress(seq_input.op_arrow().op_arrow().op_arrow());
        let mut captures = rt::room!([i32; 2]);
        let result = Execute_Tagged_JSRegExp(
            regexp.op_deref(),
            input.op_deref(),
            0,
            start_adr,
            start_adr.wrapping_add(String_::length(input.op_arrow().op_arrow().op_arrow()) as usize),
            &raw mut captures as *mut i32,
        );
        let _cmp =
            base_CmpEQImpl_Result__Result__Result__Result__424_670ae(NativeRegExpMacroAssembler::SUCCESS, result);
        rt::check!(_cmp, V8_Fatal, c"regexp::NativeRegExpMacroAssembler::SUCCESS == result");
        let _cmp = CmpEQImpl_i32_i32(0, captures[0]);
        rt::check!(_cmp, V8_Fatal, c"0 == captures[0]");
        let _cmp = CmpEQImpl_i32_i32(42, captures[1]);
        rt::check!(_cmp, V8_Fatal, c"42 == captures[1]");
        Isolate::clear_exception(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate));
    }
}

pub static RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test_test_info_() {
    *RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e83c);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MacroAssemblerNativeLotsOfRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1342,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1342,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1342,
            ),
            unique_ptr_e83c::release({
                *t_4.p() = make_unique_8789();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_MacroAssemblerNativeLotsOfRegisters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssembler_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_MacroAssembler_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_MacroAssembler_Test),
    pub delete: unsafe fn(*mut RegExpTest_MacroAssembler_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_MacroAssembler_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_MacroAssembler_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_MacroAssembler_Test),
    pub Setup: unsafe fn(*mut RegExpTest_MacroAssembler_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_MacroAssembler_Test_VTABLE: rt::Const<(rt::VTable<RegExpTest_MacroAssembler_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTest_MacroAssembler_Test_vtable {
            destroy: RegExpTest_MacroAssembler_Test::dtor,
            delete: |p0| unsafe {
                RegExpTest_MacroAssembler_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RegExpTest_MacroAssembler_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RegExpTest_MacroAssembler_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_MacroAssembler_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        rt::large!(m, BytecodeGenerator);
        BytecodeGenerator::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _m = rt::guard(m);
        // ^f(o)o.
        let mut start = Label::new();
        let mut fail = Label::new();
        let mut backtrack = Label::new();
        BytecodeGenerator::SetRegister(m, 4, 42);
        BytecodeGenerator::PushRegister(m, 4, reg_exp_macro_assembler_stack_check_flag::kNoStackLimitCheck);
        BytecodeGenerator::AdvanceRegister(m, 4, 42);
        BytecodeGenerator::GoTo(m, &raw mut start);
        BytecodeGenerator::Fail(m);
        BytecodeGenerator::Bind(m, &raw mut start);
        BytecodeGenerator::PushBacktrack(m, &raw mut fail);
        BytecodeGenerator::CheckNotAtStart(m, 0, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            0,
            std::ptr::null_mut::<Label>(),
            true,
            1,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        BytecodeGenerator::CheckNotCharacter(m, b'f' as u32, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            1,
            std::ptr::null_mut::<Label>(),
            true,
            1,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        BytecodeGenerator::CheckNotCharacter(m, b'o' as u32, std::ptr::null_mut::<Label>());
        RegExpMacroAssembler::LoadCurrentCharacter(
            m as *mut RegExpMacroAssembler,
            2,
            std::ptr::null_mut::<Label>(),
            true,
            1,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        BytecodeGenerator::CheckNotCharacter(m, b'o' as u32, std::ptr::null_mut::<Label>());
        BytecodeGenerator::WriteCurrentPositionToRegister(m, 0, 0);
        BytecodeGenerator::WriteCurrentPositionToRegister(m, 1, 3);
        BytecodeGenerator::WriteCurrentPositionToRegister(m, 2, 1);
        BytecodeGenerator::WriteCurrentPositionToRegister(m, 3, 2);
        BytecodeGenerator::AdvanceCurrentPosition(m, 3);
        BytecodeGenerator::PushBacktrack(m, &raw mut backtrack);
        BytecodeGenerator::Succeed(m);
        RegExpMacroAssembler::BindJumpTarget(m as *mut RegExpMacroAssembler, &raw mut backtrack);
        BytecodeGenerator::ClearRegisters(m, 2, 3);
        BytecodeGenerator::Backtrack(m);
        RegExpMacroAssembler::BindJumpTarget(m as *mut RegExpMacroAssembler, &raw mut fail);
        BytecodeGenerator::PopRegister(m, 0);
        BytecodeGenerator::Fail(m);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        )));
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_7(
            factory,
            c"^f(o)o".as_ptr() as *const [i8; 7],
            allocation_type::kYoung,
        ));
        let array = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                m,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        rt::large!(captures, [i32; 5]);
        rt::memset_inline(captures as *mut rt::c_void, 0i32, size_of::<[i32; 5]>());
        let f1_16 = DirectHandle_String_::new_String_(
            Factory::NewStringFromTwoByte(
                factory,
                Vector_const_u16::new_u16_ptr(RegExpTest_MacroAssembler_Test_TestBody_str1.p() as *const u16, 6),
                allocation_type::kYoung,
            )
            .ToHandleChecked(),
        );
        let mut array_unhandlified: Tagged_TrustedByteArray = array.op_deref();
        let mut subject_unhandlified: Tagged_String_ = f1_16.op_deref();
        let _cmp = base_CmpEQImpl_Result__Result__Result__Result__424_fe045(
            IrregexpInterpreter::SUCCESS,
            IrregexpInterpreter::MatchInternal(
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                &raw mut array_unhandlified,
                &raw mut subject_unhandlified,
                captures as *mut i32,
                5,
                5,
                0,
                RegExp::kFromRuntime,
                JSRegExp::kNoBacktrackLimit,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"regexp::IrregexpInterpreter::SUCCESS == regexp::IrregexpInterpreter::MatchInternal( isolate(), &array_unhandlified, &subject_unhandlified, captures, 5, 5, 0, RegExp::CallOrigin::kFromRuntime, JSRegExp::kNoBacktrackLimit)");
        let _cmp = CmpEQImpl_i32_i32(0, (*captures)[0]);
        rt::check!(_cmp, V8_Fatal, c"0 == captures[0]");
        let _cmp = CmpEQImpl_i32_i32(3, (*captures)[1]);
        rt::check!(_cmp, V8_Fatal, c"3 == captures[1]");
        let _cmp = CmpEQImpl_i32_i32(1, (*captures)[2]);
        rt::check!(_cmp, V8_Fatal, c"1 == captures[2]");
        let _cmp = CmpEQImpl_i32_i32(2, (*captures)[3]);
        rt::check!(_cmp, V8_Fatal, c"2 == captures[3]");
        let _cmp = CmpEQImpl_i32_i32(84, (*captures)[4]);
        rt::check!(_cmp, V8_Fatal, c"84 == captures[4]");
        let f2_16 = DirectHandle_String_::new_String_(
            Factory::NewStringFromTwoByte(
                factory,
                Vector_const_u16::new_u16_ptr(RegExpTest_MacroAssembler_Test_TestBody_str2.p() as *const u16, 6),
                allocation_type::kYoung,
            )
            .ToHandleChecked(),
        );
        let mut array_unhandlified: Tagged_TrustedByteArray = array.op_deref();
        let mut subject_unhandlified: Tagged_String_ = f2_16.op_deref();
        rt::memset_inline(captures as *mut rt::c_void, 0i32, size_of::<[i32; 5]>());
        let _cmp = base_CmpEQImpl_Result__Result__Result__Result__424_fe045(
            IrregexpInterpreter::FAILURE,
            IrregexpInterpreter::MatchInternal(
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                &raw mut array_unhandlified,
                &raw mut subject_unhandlified,
                captures as *mut i32,
                5,
                5,
                0,
                RegExp::kFromRuntime,
                JSRegExp::kNoBacktrackLimit,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"regexp::IrregexpInterpreter::FAILURE == regexp::IrregexpInterpreter::MatchInternal( isolate(), &array_unhandlified, &subject_unhandlified, captures, 5, 5, 0, RegExp::CallOrigin::kFromRuntime, JSRegExp::kNoBacktrackLimit)");
        let _cmp = CmpEQImpl_i32_i32(0, (*captures)[0]);
        rt::check!(_cmp, V8_Fatal, c"0 == captures[0]");
        let _cmp = CmpEQImpl_i32_i32(0, (*captures)[1]);
        rt::check!(_cmp, V8_Fatal, c"0 == captures[1]");
        let _cmp = CmpEQImpl_i32_i32(0, (*captures)[2]);
        rt::check!(_cmp, V8_Fatal, c"0 == captures[2]");
        let _cmp = CmpEQImpl_i32_i32(0, (*captures)[3]);
        rt::check!(_cmp, V8_Fatal, c"0 == captures[3]");
        let _cmp = CmpEQImpl_i32_i32(0, (*captures)[4]);
        rt::check!(_cmp, V8_Fatal, c"0 == captures[4]");
    }
}

pub static RegExpTest_MacroAssembler_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_MacroAssembler_Test_test_info_() {
    *RegExpTest_MacroAssembler_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9cce);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MacroAssembler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1388,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1388,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1388,
            ),
            unique_ptr_9cce::release({
                *t_4.p() = make_unique_e966();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_MacroAssembler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub static RegExpTest_MacroAssembler_Test_TestBody_str1: rt::Const<[u16; 6]> =
    rt::Const::new([b'f' as u16, b'o' as u16, b'o' as u16, b'b' as u16, b'a' as u16, b'r' as u16]);

pub static RegExpTest_MacroAssembler_Test_TestBody_str2: rt::Const<[u16; 6]> =
    rt::Const::new([b'b' as u16, b'a' as u16, b'r' as u16, b'f' as u16, b'o' as u16, b'o' as u16]);

pub unsafe fn CanonicalizeNonUnicodeForTest(c: i32) -> i32 {
    rt::large!(upper, UnicodeString);
    ctor_i32(upper, c);
    let _upper = rt::guard(upper);
    toUpper(upper, getRoot());
    if UnicodeString::length(upper) != 1 {
        return c;
    }
    let result = UnicodeString::charAt(upper, 0) as i32;
    if c >= 128 && result < 128 { c } else { result }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_NonUnicodeCaseEquivalence_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_NonUnicodeCaseEquivalence_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_NonUnicodeCaseEquivalence_Test),
    pub delete: unsafe fn(*mut RegExpTest_NonUnicodeCaseEquivalence_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_NonUnicodeCaseEquivalence_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_NonUnicodeCaseEquivalence_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_NonUnicodeCaseEquivalence_Test),
    pub Setup: unsafe fn(*mut RegExpTest_NonUnicodeCaseEquivalence_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_NonUnicodeCaseEquivalence_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_NonUnicodeCaseEquivalence_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_NonUnicodeCaseEquivalence_Test_vtable {
        destroy: RegExpTest_NonUnicodeCaseEquivalence_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_NonUnicodeCaseEquivalence_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_NonUnicodeCaseEquivalence_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_NonUnicodeCaseEquivalence_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_NonUnicodeCaseEquivalence_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut canonical = rt::room!(vector_i32);
        vector_i32::ctor(&raw mut canonical, 0x10000);
        let _canonical = rt::guard(&raw mut canonical);
        let mut classes = rt::room!(vector_vector_i32);
        vector_vector_i32::ctor(&raw mut classes, 0x10000);
        let _classes = rt::guard(&raw mut classes);
        let mut c: i32 = 0;
        while c <= 0xffff {
            *vector_i32::op_index(&raw mut canonical, c as usize) = CanonicalizeNonUnicodeForTest(c);
            vector_i32::__Cr_push_back_i32_ref_d2721(
                vector_vector_i32::op_index(
                    &raw mut classes,
                    *vector_i32::op_index(&raw mut canonical, c as usize) as usize,
                ),
                &raw const c,
            );
            c = c.wrapping_add(1);
        }
        let mut canonical_to_key = rt::room!(vector_i32);
        vector_i32::ctor_i32_ref(&raw mut canonical_to_key, 0x10000, &-1);
        let _canonical_to_key = rt::guard(&raw mut canonical_to_key);
        let mut key_to_canonical = rt::room!(vector_i32);
        vector_i32::ctor_i32_ref(&raw mut key_to_canonical, 0x10000, &-1);
        let _key_to_canonical = rt::guard(&raw mut key_to_canonical);
        let mut c: i32 = 0;
        while c <= 0xffff {
            {
                let key = CaseFolding::EquivalenceKey(c, case_folding_mode::kNonUnicode);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    CmpHelperGE_i32_i32(&raw mut gtest_ar, c"key".as_ptr(), c"0".as_ptr(), &raw const key, &0);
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
                                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                1503,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    CmpHelperLE_i32_i32(
                        &raw mut gtest_ar,
                        c"key".as_ptr(),
                        c"0xffff".as_ptr(),
                        &raw const key,
                        &0xffff,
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
                                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                1504,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                        return;
                    }
                }
                if *vector_i32::op_index(
                    &raw mut canonical_to_key,
                    *vector_i32::op_index(&raw mut canonical, c as usize) as usize,
                ) == -1
                {
                    *vector_i32::op_index(
                        &raw mut canonical_to_key,
                        *vector_i32::op_index(&raw mut canonical, c as usize) as usize,
                    ) = key;
                }
                if *vector_i32::op_index(&raw mut key_to_canonical, key as usize) == -1 {
                    *vector_i32::op_index(&raw mut key_to_canonical, key as usize) =
                        *vector_i32::op_index(&raw mut canonical, c as usize);
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"canonical_to_key[canonical[c]]".as_ptr(),
                        c"key".as_ptr(),
                        vector_i32::op_index(
                            &raw mut canonical_to_key,
                            *vector_i32::op_index(&raw mut canonical, c as usize) as usize,
                        ),
                        &raw const key,
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_7, Message);
                            rt::temp!(t_9, AssertHelper);
                            Message::ctor(t_7.p());
                            let a_8 = Message::op_shl_i32(t_7.live(), c) as *const Message;
                            AssertHelper::ctor(
                                t_9.p(),
                                TestPartResult::kFatalFailure,
                                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                1509,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_9.live(), a_8);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"key_to_canonical[key]".as_ptr(),
                        c"canonical[c]".as_ptr(),
                        vector_i32::op_index(&raw mut key_to_canonical, key as usize),
                        vector_i32::op_index(&raw mut canonical, c as usize),
                    );
                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_10, Message);
                            rt::temp!(t_12, AssertHelper);
                            Message::ctor(t_10.p());
                            let a_11 = Message::op_shl_i32(t_10.live(), c) as *const Message;
                            AssertHelper::ctor(
                                t_12.p(),
                                TestPartResult::kFatalFailure,
                                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                1510,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_12.live(), a_11);
                        }
                        return;
                    }
                }
                rt::large!(expected, UnicodeSet);
                icu_78_ctor_cbc22(expected);
                let _expected = rt::guard(expected);
                let range_1: *mut vector_i32 = vector_vector_i32::op_index(
                    &raw mut classes,
                    *vector_i32::op_index(&raw mut canonical, c as usize) as usize,
                );
                for member in rt::values(vector_i32::begin(range_1).__i_, vector_i32::end(range_1).__i_) {
                    add(expected, member);
                }
                rt::large!(actual, UnicodeSet);
                ctor_i32_i32(actual, c, c);
                let _actual = rt::guard(actual);
                CaseFolding::CloseOver(actual, case_folding_mode::kNonUnicode);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_eq_UnicodeSet_ref(expected, actual)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_13, Message);
                            rt::temp!(t_16, string);
                            rt::temp!(t_15, AssertHelper);
                            Message::ctor(t_13.p());
                            let a_14 = Message::op_shl_i32(t_13.live(), c) as *const Message;
                            AssertHelper::ctor_string_view(
                                t_15.p(),
                                TestPartResult::kFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                    __size_: 46,
                                },
                                1516,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_16.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"expected == actual".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_16.live()
                                }),
                            );
                            AssertHelper::op_assign(t_15.live(), a_14);
                        }
                        return;
                    }
                }
            }
            c = c.wrapping_add(1);
        }
    }
}

pub static RegExpTest_NonUnicodeCaseEquivalence_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_NonUnicodeCaseEquivalence_Test_test_info_() {
    *RegExpTest_NonUnicodeCaseEquivalence_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_45e0);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NonUnicodeCaseEquivalence".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1490,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1490,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1490,
            ),
            unique_ptr_45e0::release({
                *t_4.p() = make_unique_541c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_NonUnicodeCaseEquivalence_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_SupplementaryCaseEquivalents_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_SupplementaryCaseEquivalents_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_SupplementaryCaseEquivalents_Test),
    pub delete: unsafe fn(*mut RegExpTest_SupplementaryCaseEquivalents_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_SupplementaryCaseEquivalents_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_SupplementaryCaseEquivalents_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_SupplementaryCaseEquivalents_Test),
    pub Setup: unsafe fn(*mut RegExpTest_SupplementaryCaseEquivalents_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_SupplementaryCaseEquivalents_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_SupplementaryCaseEquivalents_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_SupplementaryCaseEquivalents_Test_vtable {
        destroy: RegExpTest_SupplementaryCaseEquivalents_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_SupplementaryCaseEquivalents_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_SupplementaryCaseEquivalents_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_SupplementaryCaseEquivalents_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_SupplementaryCaseEquivalents_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(expected, UnicodeSet);
        icu_78_ctor_cbc22(expected);
        let _expected = rt::guard(expected);
        let mut c: i32 = 0;
        while c <= 0xffff {
            {
                rt::large!(closure, UnicodeSet);
                ctor_i32_i32(closure, c, c);
                let _closure = rt::guard(closure);
                closeOver(closure, USET_SIMPLE_CASE_INSENSITIVE as i32);
                let has_supplementary: bool = UnicodeSet::containsSome(closure, 0x10000, 0x10ffff) != 0;
                if has_supplementary {
                    add(expected, c);
                }
                let actual = CaseFolding::HasSupplementaryEquivalents(c as u16);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"has_supplementary".as_ptr(),
                        c"actual".as_ptr(),
                        &raw const has_supplementary,
                        &raw const actual,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = Message::op_shl_i32(t_1.live(), c) as *const Message;
                            AssertHelper::ctor(
                                t_3.p(),
                                TestPartResult::kFatalFailure,
                                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                1530,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                        return;
                    }
                }
                // Non-unicode closure must never yield supplementary code points.
                rt::large!(non_unicode, UnicodeSet);
                ctor_i32_i32(non_unicode, c, c);
                let _non_unicode = rt::guard(non_unicode);
                CaseFolding::CloseOver(non_unicode, case_folding_mode::kNonUnicode);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_i8_0(UnicodeSet::containsSome(
                            non_unicode,
                            0x10000,
                            0x10ffff,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_4, Message);
                            rt::temp!(t_7, string);
                            rt::temp!(t_6, AssertHelper);
                            Message::ctor(t_4.p());
                            let a_5 = Message::op_shl_i32(t_4.live(), c) as *const Message;
                            AssertHelper::ctor_string_view(
                                t_6.p(),
                                TestPartResult::kFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                    __size_: 46,
                                },
                                1535,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_7.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"non_unicode.containsSome(0x10000, 0x10ffff)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_7.live()
                                }),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                        return;
                    }
                }
            }
            c = c.wrapping_add(1);
        }
        // U+1DF95 LATIN SMALL LIGATURE LONG S WITH DESCENDER S (Unicode 18)
        // case-folds to U+00DF LATIN SMALL LETTER SHARP S.
        if u_foldCase_78(0x1df95, 0) == 0xdf {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_i8_0(contains(expected, 0xdf)),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                __size_: 46,
                            },
                            1540,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"expected.contains(0xdf)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_i8_0(contains(expected, 0x1e9e)),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_15, string);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                __size_: 46,
                            },
                            1541,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_15.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"expected.contains(0x1e9e)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_15.live()
                            }),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
        }
    }
}

pub static RegExpTest_SupplementaryCaseEquivalents_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_SupplementaryCaseEquivalents_Test_test_info_() {
    *RegExpTest_SupplementaryCaseEquivalents_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3659);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SupplementaryCaseEquivalents".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1520,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1520,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1520,
            ),
            unique_ptr_3659::release({
                *t_4.p() = make_unique_6ff9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_SupplementaryCaseEquivalents_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_CaseClosureMixedSets_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_CaseClosureMixedSets_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_CaseClosureMixedSets_Test),
    pub delete: unsafe fn(*mut RegExpTest_CaseClosureMixedSets_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_CaseClosureMixedSets_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_CaseClosureMixedSets_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_CaseClosureMixedSets_Test),
    pub Setup: unsafe fn(*mut RegExpTest_CaseClosureMixedSets_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_CaseClosureMixedSets_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_CaseClosureMixedSets_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_CaseClosureMixedSets_Test_vtable {
        destroy: RegExpTest_CaseClosureMixedSets_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_CaseClosureMixedSets_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_CaseClosureMixedSets_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_CaseClosureMixedSets_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_CaseClosureMixedSets_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_1 = rt::room!([CaseFolding_Mode; 2]);
            *(&raw mut t_1 as *mut CaseFolding_Mode) = case_folding_mode::kNonUnicode;
            *(&raw mut t_1 as *mut CaseFolding_Mode).add(1) = case_folding_mode::kUnicode;
            let range_1 = initializer_list_Mode { __begin_: &raw mut t_1 as *const CaseFolding_Mode, __size_: 2 };
            for mode in rt::values(range_1.begin(), range_1.end()) {
                rt::large!(actual, UnicodeSet);
                icu_78_ctor_cbc22(actual);
                let _actual = rt::guard(actual);
                add(add(add(add_i32(actual, b'a' as i32, b'c' as i32), b'k' as i32), 0x017f), 0x00df);
                rt::large!(expected, UnicodeSet);
                icu_78_ctor_UnicodeSet_ref_8a0f8(expected, actual);
                let _expected = rt::guard(expected);
                add(add_i32(expected, b'A' as i32, b'C' as i32), b'K' as i32);
                if mode == case_folding_mode::kUnicode {
                    add(add(add(add(expected, b's' as i32), b'S' as i32), 0x212a), 0x1e9e);
                    // Since Unicode 18, U+1DF95 case-folds to U+00DF.
                    if u_foldCase_78(0x1df95, 0) == 0xdf {
                        add(expected, 0x1df95);
                    }
                    add(actual, 0x10400);
                    add(add(expected, 0x10400), 0x10428);
                }
                CaseFolding::CloseOver(actual, mode);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_eq_UnicodeSet_ref(expected, actual)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_5, string);
                            rt::temp!(t_4, AssertHelper);
                            Message::ctor(t_2.p());
                            let a_3 = t_2.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_4.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                    __size_: 46,
                                },
                                1564,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_5.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"expected == actual".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_5.live()
                                }),
                            );
                            AssertHelper::op_assign(t_4.live(), a_3);
                        }
                    }
                }
                CaseFolding::CloseOver(actual, mode);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_eq_UnicodeSet_ref(expected, actual)),
                        expected_result: true,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_6, Message);
                            rt::temp!(t_9, string);
                            rt::temp!(t_8, AssertHelper);
                            Message::ctor(t_6.p());
                            let a_7 = t_6.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_8.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                                    __size_: 46,
                                },
                                1566,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_9.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"expected == actual".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_9.live()
                                }),
                            );
                            AssertHelper::op_assign(t_8.live(), a_7);
                        }
                    }
                }
            }
        }
    }
}

pub static RegExpTest_CaseClosureMixedSets_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_CaseClosureMixedSets_Test_test_info_() {
    *RegExpTest_CaseClosureMixedSets_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fca9);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CaseClosureMixedSets".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1546,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1546,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1546,
            ),
            unique_ptr_fca9::release({
                *t_4.p() = make_unique_7a02();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_CaseClosureMixedSets_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub unsafe fn TestRangeCaseIndependence(isolate: *mut Isolate, input: CharacterRange, expected: Vector_CharacterRange) {
    let mut zone = rt::room!(Zone);
    Zone::ctor(
        &raw mut zone,
        Isolate::allocator(crate::include::v8_isolate::Isolate::GetCurrent() as *mut Isolate),
        c"TestRangeCaseIndependence".as_ptr(),
    );
    let _zone = rt::guard(&raw mut zone);
    let mut count: i32 = expected.length();
    let list = Zone::New_d2c2(&raw mut zone, &raw mut count, &mut &raw mut zone);
    ZoneList_CharacterRange::Add(list, &raw const input, &raw mut zone);
    CharacterRange::AddCaseEquivalents(isolate, &raw mut zone, list, false);
    ZoneList_CharacterRange::Remove(list, 0);
    let _cmp = CmpEQImpl_i32_i32(count, ZoneList_CharacterRange::length(list));
    rt::check!(_cmp, V8_Fatal, c"count == list->length()");
    for i in 0..ZoneList_CharacterRange::length(list) {
        let _cmp =
            CmpEQImpl_u32_u32((*expected.op_index(i as usize)).from(), (*ZoneList_CharacterRange::at(list, i)).from());
        rt::check!(_cmp, V8_Fatal, c"expected[i].from() == list->at(i).from()");
        let _cmp =
            CmpEQImpl_u32_u32((*expected.op_index(i as usize)).to(), (*ZoneList_CharacterRange::at(list, i)).to());
        rt::check!(_cmp, V8_Fatal, c"expected[i].to() == list->at(i).to()");
    }
}

pub unsafe fn TestSimpleRangeCaseIndependence(isolate: *mut Isolate, input: CharacterRange, expected: CharacterRange) {
    let mut vector = array_CharacterRange_1::new();
    *array_CharacterRange_1::op_index(&raw mut vector, 0) = expected;
    TestRangeCaseIndependence(isolate, input, Vector_CharacterRange::new_CharacterRange_1(&raw mut vector));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_CharacterRangeCaseIndependence_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_CharacterRangeCaseIndependence_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_CharacterRangeCaseIndependence_Test),
    pub delete: unsafe fn(*mut RegExpTest_CharacterRangeCaseIndependence_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_CharacterRangeCaseIndependence_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_CharacterRangeCaseIndependence_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_CharacterRangeCaseIndependence_Test),
    pub Setup:
        unsafe fn(*mut RegExpTest_CharacterRangeCaseIndependence_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_CharacterRangeCaseIndependence_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_CharacterRangeCaseIndependence_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_CharacterRangeCaseIndependence_Test_vtable {
        destroy: RegExpTest_CharacterRangeCaseIndependence_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_CharacterRangeCaseIndependence_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_CharacterRangeCaseIndependence_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_CharacterRangeCaseIndependence_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_CharacterRangeCaseIndependence_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestSimpleRangeCaseIndependence(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            CharacterRange::Singleton(b'a' as u32),
            CharacterRange::Singleton(b'A' as u32),
        );
        TestSimpleRangeCaseIndependence(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            CharacterRange::Singleton(b'z' as u32),
            CharacterRange::Singleton(b'Z' as u32),
        );
        TestSimpleRangeCaseIndependence(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            CharacterRange::Range(b'c' as u32, b'f' as u32),
            CharacterRange::Range(b'C' as u32, b'F' as u32),
        );
        TestSimpleRangeCaseIndependence(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            CharacterRange::Range(b'a' as u32, b'b' as u32),
            CharacterRange::Range(b'A' as u32, b'B' as u32),
        );
        TestSimpleRangeCaseIndependence(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            CharacterRange::Range(b'y' as u32, b'z' as u32),
            CharacterRange::Range(b'Y' as u32, b'Z' as u32),
        );
        TestSimpleRangeCaseIndependence(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            CharacterRange::Range(b'C' as u32, b'F' as u32),
            CharacterRange::Range(b'c' as u32, b'f' as u32),
        );
    }
}

pub static RegExpTest_CharacterRangeCaseIndependence_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_CharacterRangeCaseIndependence_Test_test_info_() {
    *RegExpTest_CharacterRangeCaseIndependence_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5121);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CharacterRangeCaseIndependence".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1692,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1692,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1692,
            ),
            unique_ptr_5121::release({
                *t_4.p() = __Cr_make_unique_590d_712_0590d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_CharacterRangeCaseIndependence_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub unsafe fn InClass(c: u32, ranges: *const SmallVector_CharacterRange_8) -> bool {
    if ranges.is_null() {
        return false;
    }
    for i in 0..SmallVector_CharacterRange_8::size(ranges) {
        let range = *SmallVector_CharacterRange_8::at(ranges, i);
        if range.from() <= c && c <= range.to() {
            return true;
        }
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_UnicodeRangeSplitter_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_UnicodeRangeSplitter_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_UnicodeRangeSplitter_Test),
    pub delete: unsafe fn(*mut RegExpTest_UnicodeRangeSplitter_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_UnicodeRangeSplitter_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_UnicodeRangeSplitter_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_UnicodeRangeSplitter_Test),
    pub Setup: unsafe fn(*mut RegExpTest_UnicodeRangeSplitter_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_UnicodeRangeSplitter_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_UnicodeRangeSplitter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_UnicodeRangeSplitter_Test_vtable {
        destroy: RegExpTest_UnicodeRangeSplitter_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_UnicodeRangeSplitter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_UnicodeRangeSplitter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_UnicodeRangeSplitter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_UnicodeRangeSplitter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        let base = Zone::New_d63c(&raw mut zone, &mut 1, &mut &raw mut zone);
        ZoneList_CharacterRange::Add(base, &CharacterRange::Everything(), &raw mut zone);
        rt::large!(splitter, UnicodeRangeSplitter);
        UnicodeRangeSplitter::ctor(splitter, base);
        let _splitter = rt::guard(splitter);
        // BMP
        for c in 0..0xD800u32 {
            rt::check!(InClass(c, UnicodeRangeSplitter::bmp(splitter)), V8_Fatal, c"InClass(c, splitter.bmp())");
            rt::check!(
                !InClass(c, UnicodeRangeSplitter::lead_surrogates(splitter)),
                V8_Fatal,
                c"!InClass(c, splitter.lead_surrogates())"
            );
            rt::check!(
                !InClass(c, UnicodeRangeSplitter::trail_surrogates(splitter)),
                V8_Fatal,
                c"!InClass(c, splitter.trail_surrogates())"
            );
            rt::check!(
                !InClass(c, UnicodeRangeSplitter::non_bmp(splitter)),
                V8_Fatal,
                c"!InClass(c, splitter.non_bmp())"
            );
        }
        // Lead surrogates
        for c in 0xD800..0xDBFFu32 {
            rt::check!(!InClass(c, UnicodeRangeSplitter::bmp(splitter)), V8_Fatal, c"!InClass(c, splitter.bmp())");
            rt::check!(
                InClass(c, UnicodeRangeSplitter::lead_surrogates(splitter)),
                V8_Fatal,
                c"InClass(c, splitter.lead_surrogates())"
            );
            rt::check!(
                !InClass(c, UnicodeRangeSplitter::trail_surrogates(splitter)),
                V8_Fatal,
                c"!InClass(c, splitter.trail_surrogates())"
            );
            rt::check!(
                !InClass(c, UnicodeRangeSplitter::non_bmp(splitter)),
                V8_Fatal,
                c"!InClass(c, splitter.non_bmp())"
            );
        }
        // Trail surrogates
        for c in 0xDC00..0xDFFFu32 {
            rt::check!(!InClass(c, UnicodeRangeSplitter::bmp(splitter)), V8_Fatal, c"!InClass(c, splitter.bmp())");
            rt::check!(
                !InClass(c, UnicodeRangeSplitter::lead_surrogates(splitter)),
                V8_Fatal,
                c"!InClass(c, splitter.lead_surrogates())"
            );
            rt::check!(
                InClass(c, UnicodeRangeSplitter::trail_surrogates(splitter)),
                V8_Fatal,
                c"InClass(c, splitter.trail_surrogates())"
            );
            rt::check!(
                !InClass(c, UnicodeRangeSplitter::non_bmp(splitter)),
                V8_Fatal,
                c"!InClass(c, splitter.non_bmp())"
            );
        }
        // BMP
        for c in 0xE000..0xFFFFu32 {
            rt::check!(InClass(c, UnicodeRangeSplitter::bmp(splitter)), V8_Fatal, c"InClass(c, splitter.bmp())");
            rt::check!(
                !InClass(c, UnicodeRangeSplitter::lead_surrogates(splitter)),
                V8_Fatal,
                c"!InClass(c, splitter.lead_surrogates())"
            );
            rt::check!(
                !InClass(c, UnicodeRangeSplitter::trail_surrogates(splitter)),
                V8_Fatal,
                c"!InClass(c, splitter.trail_surrogates())"
            );
            rt::check!(
                !InClass(c, UnicodeRangeSplitter::non_bmp(splitter)),
                V8_Fatal,
                c"!InClass(c, splitter.non_bmp())"
            );
        }
        // Non-BMP
        for c in 0x10000..0x10FFFFu32 {
            rt::check!(!InClass(c, UnicodeRangeSplitter::bmp(splitter)), V8_Fatal, c"!InClass(c, splitter.bmp())");
            rt::check!(
                !InClass(c, UnicodeRangeSplitter::lead_surrogates(splitter)),
                V8_Fatal,
                c"!InClass(c, splitter.lead_surrogates())"
            );
            rt::check!(
                !InClass(c, UnicodeRangeSplitter::trail_surrogates(splitter)),
                V8_Fatal,
                c"!InClass(c, splitter.trail_surrogates())"
            );
            rt::check!(
                InClass(c, UnicodeRangeSplitter::non_bmp(splitter)),
                V8_Fatal,
                c"InClass(c, splitter.non_bmp())"
            );
        }
    }
}

pub static RegExpTest_UnicodeRangeSplitter_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_UnicodeRangeSplitter_Test_test_info_() {
    *RegExpTest_UnicodeRangeSplitter_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dad2);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnicodeRangeSplitter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1748,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1748,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1748,
            ),
            unique_ptr_dad2::release({
                *t_4.p() = make_unique_5a19();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_UnicodeRangeSplitter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_CanonicalizeCharacterSets_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_CanonicalizeCharacterSets_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_CanonicalizeCharacterSets_Test),
    pub delete: unsafe fn(*mut RegExpTest_CanonicalizeCharacterSets_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_CanonicalizeCharacterSets_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_CanonicalizeCharacterSets_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_CanonicalizeCharacterSets_Test),
    pub Setup: unsafe fn(*mut RegExpTest_CanonicalizeCharacterSets_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_CanonicalizeCharacterSets_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_CanonicalizeCharacterSets_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_CanonicalizeCharacterSets_Test_vtable {
        destroy: RegExpTest_CanonicalizeCharacterSets_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_CanonicalizeCharacterSets_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_CanonicalizeCharacterSets_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_CanonicalizeCharacterSets_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_CanonicalizeCharacterSets_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        let list = Zone::New_d63c(&raw mut zone, &mut 4, &mut &raw mut zone);
        let mut set = CharacterSet::new_ZoneList_CharacterRange_ptr(list);
        ZoneList_CharacterRange::Add(list, &CharacterRange::Range(10, 20), &raw mut zone);
        ZoneList_CharacterRange::Add(list, &CharacterRange::Range(30, 40), &raw mut zone);
        ZoneList_CharacterRange::Add(list, &CharacterRange::Range(50, 60), &raw mut zone);
        CharacterSet::Canonicalize(&raw mut set);
        let _cmp = CmpEQImpl_i32_i32(3, ZoneList_CharacterRange::length(list));
        rt::check!(_cmp, V8_Fatal, c"3 == list->length()");
        let _cmp = CmpEQImpl_i32_u32(10, (*ZoneList_CharacterRange::at(list, 0)).from());
        rt::check!(_cmp, V8_Fatal, c"10 == list->at(0).from()");
        let _cmp = CmpEQImpl_i32_u32(20, (*ZoneList_CharacterRange::at(list, 0)).to());
        rt::check!(_cmp, V8_Fatal, c"20 == list->at(0).to()");
        let _cmp = CmpEQImpl_i32_u32(30, (*ZoneList_CharacterRange::at(list, 1)).from());
        rt::check!(_cmp, V8_Fatal, c"30 == list->at(1).from()");
        let _cmp = CmpEQImpl_i32_u32(40, (*ZoneList_CharacterRange::at(list, 1)).to());
        rt::check!(_cmp, V8_Fatal, c"40 == list->at(1).to()");
        let _cmp = CmpEQImpl_i32_u32(50, (*ZoneList_CharacterRange::at(list, 2)).from());
        rt::check!(_cmp, V8_Fatal, c"50 == list->at(2).from()");
        let _cmp = CmpEQImpl_i32_u32(60, (*ZoneList_CharacterRange::at(list, 2)).to());
        rt::check!(_cmp, V8_Fatal, c"60 == list->at(2).to()");
        ZoneList_CharacterRange::Rewind(list, 0);
        ZoneList_CharacterRange::Add(list, &CharacterRange::Range(10, 20), &raw mut zone);
        ZoneList_CharacterRange::Add(list, &CharacterRange::Range(50, 60), &raw mut zone);
        ZoneList_CharacterRange::Add(list, &CharacterRange::Range(30, 40), &raw mut zone);
        CharacterSet::Canonicalize(&raw mut set);
        let _cmp = CmpEQImpl_i32_i32(3, ZoneList_CharacterRange::length(list));
        rt::check!(_cmp, V8_Fatal, c"3 == list->length()");
        let _cmp = CmpEQImpl_i32_u32(10, (*ZoneList_CharacterRange::at(list, 0)).from());
        rt::check!(_cmp, V8_Fatal, c"10 == list->at(0).from()");
        let _cmp = CmpEQImpl_i32_u32(20, (*ZoneList_CharacterRange::at(list, 0)).to());
        rt::check!(_cmp, V8_Fatal, c"20 == list->at(0).to()");
        let _cmp = CmpEQImpl_i32_u32(30, (*ZoneList_CharacterRange::at(list, 1)).from());
        rt::check!(_cmp, V8_Fatal, c"30 == list->at(1).from()");
        let _cmp = CmpEQImpl_i32_u32(40, (*ZoneList_CharacterRange::at(list, 1)).to());
        rt::check!(_cmp, V8_Fatal, c"40 == list->at(1).to()");
        let _cmp = CmpEQImpl_i32_u32(50, (*ZoneList_CharacterRange::at(list, 2)).from());
        rt::check!(_cmp, V8_Fatal, c"50 == list->at(2).from()");
        let _cmp = CmpEQImpl_i32_u32(60, (*ZoneList_CharacterRange::at(list, 2)).to());
        rt::check!(_cmp, V8_Fatal, c"60 == list->at(2).to()");
        ZoneList_CharacterRange::Rewind(list, 0);
        ZoneList_CharacterRange::Add(list, &CharacterRange::Range(30, 40), &raw mut zone);
        ZoneList_CharacterRange::Add(list, &CharacterRange::Range(10, 20), &raw mut zone);
        ZoneList_CharacterRange::Add(list, &CharacterRange::Range(25, 25), &raw mut zone);
        ZoneList_CharacterRange::Add(list, &CharacterRange::Range(100, 100), &raw mut zone);
        ZoneList_CharacterRange::Add(list, &CharacterRange::Range(1, 1), &raw mut zone);
        CharacterSet::Canonicalize(&raw mut set);
        let _cmp = CmpEQImpl_i32_i32(5, ZoneList_CharacterRange::length(list));
        rt::check!(_cmp, V8_Fatal, c"5 == list->length()");
        let _cmp = CmpEQImpl_i32_u32(1, (*ZoneList_CharacterRange::at(list, 0)).from());
        rt::check!(_cmp, V8_Fatal, c"1 == list->at(0).from()");
        let _cmp = CmpEQImpl_i32_u32(1, (*ZoneList_CharacterRange::at(list, 0)).to());
        rt::check!(_cmp, V8_Fatal, c"1 == list->at(0).to()");
        let _cmp = CmpEQImpl_i32_u32(10, (*ZoneList_CharacterRange::at(list, 1)).from());
        rt::check!(_cmp, V8_Fatal, c"10 == list->at(1).from()");
        let _cmp = CmpEQImpl_i32_u32(20, (*ZoneList_CharacterRange::at(list, 1)).to());
        rt::check!(_cmp, V8_Fatal, c"20 == list->at(1).to()");
        let _cmp = CmpEQImpl_i32_u32(25, (*ZoneList_CharacterRange::at(list, 2)).from());
        rt::check!(_cmp, V8_Fatal, c"25 == list->at(2).from()");
        let _cmp = CmpEQImpl_i32_u32(25, (*ZoneList_CharacterRange::at(list, 2)).to());
        rt::check!(_cmp, V8_Fatal, c"25 == list->at(2).to()");
        let _cmp = CmpEQImpl_i32_u32(30, (*ZoneList_CharacterRange::at(list, 3)).from());
        rt::check!(_cmp, V8_Fatal, c"30 == list->at(3).from()");
        let _cmp = CmpEQImpl_i32_u32(40, (*ZoneList_CharacterRange::at(list, 3)).to());
        rt::check!(_cmp, V8_Fatal, c"40 == list->at(3).to()");
        let _cmp = CmpEQImpl_i32_u32(100, (*ZoneList_CharacterRange::at(list, 4)).from());
        rt::check!(_cmp, V8_Fatal, c"100 == list->at(4).from()");
        let _cmp = CmpEQImpl_i32_u32(100, (*ZoneList_CharacterRange::at(list, 4)).to());
        rt::check!(_cmp, V8_Fatal, c"100 == list->at(4).to()");
        ZoneList_CharacterRange::Rewind(list, 0);
        ZoneList_CharacterRange::Add(list, &CharacterRange::Range(10, 19), &raw mut zone);
        ZoneList_CharacterRange::Add(list, &CharacterRange::Range(21, 30), &raw mut zone);
        ZoneList_CharacterRange::Add(list, &CharacterRange::Range(20, 20), &raw mut zone);
        CharacterSet::Canonicalize(&raw mut set);
        let _cmp = CmpEQImpl_i32_i32(1, ZoneList_CharacterRange::length(list));
        rt::check!(_cmp, V8_Fatal, c"1 == list->length()");
        let _cmp = CmpEQImpl_i32_u32(10, (*ZoneList_CharacterRange::at(list, 0)).from());
        rt::check!(_cmp, V8_Fatal, c"10 == list->at(0).from()");
        let _cmp = CmpEQImpl_i32_u32(30, (*ZoneList_CharacterRange::at(list, 0)).to());
        rt::check!(_cmp, V8_Fatal, c"30 == list->at(0).to()");
    }
}

pub static RegExpTest_CanonicalizeCharacterSets_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_CanonicalizeCharacterSets_Test_test_info_() {
    *RegExpTest_CanonicalizeCharacterSets_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8a8f);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CanonicalizeCharacterSets".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1791,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1791,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1791,
            ),
            unique_ptr_8a8f::release({
                *t_4.p() = make_unique_099e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_CanonicalizeCharacterSets_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_CharacterRangeMerge_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_CharacterRangeMerge_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_CharacterRangeMerge_Test),
    pub delete: unsafe fn(*mut RegExpTest_CharacterRangeMerge_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_CharacterRangeMerge_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_CharacterRangeMerge_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_CharacterRangeMerge_Test),
    pub Setup: unsafe fn(*mut RegExpTest_CharacterRangeMerge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_CharacterRangeMerge_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_CharacterRangeMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_CharacterRangeMerge_Test_vtable {
        destroy: RegExpTest_CharacterRangeMerge_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_CharacterRangeMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_CharacterRangeMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_CharacterRangeMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_CharacterRangeMerge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        let mut l1 = ZoneList_CharacterRange::new(4, &raw mut zone);
        let mut l2 = ZoneList_CharacterRange::new(4, &raw mut zone);
        let mut offset: i32 = 0;
        for i in 0..5i32 {
            ZoneList_CharacterRange::Add(
                &raw mut l1,
                &CharacterRange::Singleton(offset.wrapping_add(2) as u32),
                &raw mut zone,
            );
            ZoneList_CharacterRange::Add(
                &raw mut l2,
                &CharacterRange::Singleton(offset.wrapping_add(i) as u32),
                &raw mut zone,
            );
            offset = offset.wrapping_add(6);
        }
        for i in 0..7i32 {
            ZoneList_CharacterRange::Add(
                &raw mut l1,
                &CharacterRange::Range(offset.wrapping_add(2) as u32, offset.wrapping_add(4) as u32),
                &raw mut zone,
            );
            ZoneList_CharacterRange::Add(
                &raw mut l2,
                &CharacterRange::Singleton(offset.wrapping_add(i) as u32),
                &raw mut zone,
            );
            offset = offset.wrapping_add(8);
        }
        for i in 0..9i32 {
            ZoneList_CharacterRange::Add(
                &raw mut l1,
                &CharacterRange::Range(offset.wrapping_add(6) as u32, offset.wrapping_add(15) as u32),
                &raw mut zone,
            );
            ZoneList_CharacterRange::Add(
                &raw mut l2,
                &CharacterRange::Range(
                    offset.wrapping_add(2i32.wrapping_mul(i)) as u32,
                    offset.wrapping_add(2i32.wrapping_mul(i)).wrapping_add(3) as u32,
                ),
                &raw mut zone,
            );
            offset = offset.wrapping_add(22);
        }
        ZoneList_CharacterRange::Add(
            &raw mut l1,
            &CharacterRange::Range(offset.wrapping_add(6) as u32, offset.wrapping_add(15) as u32),
            &raw mut zone,
        );
        ZoneList_CharacterRange::Add(
            &raw mut l2,
            &CharacterRange::Range(offset.wrapping_add(6) as u32, offset.wrapping_add(15) as u32),
            &raw mut zone,
        );
        offset = offset.wrapping_add(22);
        ZoneList_CharacterRange::Add(
            &raw mut l1,
            &CharacterRange::Range(offset.wrapping_add(6) as u32, offset.wrapping_add(15) as u32),
            &raw mut zone,
        );
        ZoneList_CharacterRange::Add(
            &raw mut l2,
            &CharacterRange::Range(offset.wrapping_add(4) as u32, offset.wrapping_add(17) as u32),
            &raw mut zone,
        );
        offset = offset.wrapping_add(22);
        ZoneList_CharacterRange::Add(
            &raw mut l1,
            &CharacterRange::Range(offset as u32, offset.wrapping_add(21) as u32),
            &raw mut zone,
        );
        ZoneList_CharacterRange::Add(
            &raw mut l1,
            &CharacterRange::Range(offset.wrapping_add(31) as u32, offset.wrapping_add(52) as u32),
            &raw mut zone,
        );
        for _ in 0..6i32 {
            ZoneList_CharacterRange::Add(
                &raw mut l2,
                &CharacterRange::Range(offset.wrapping_add(2) as u32, offset.wrapping_add(5) as u32),
                &raw mut zone,
            );
            ZoneList_CharacterRange::Add(
                &raw mut l2,
                &CharacterRange::Singleton(offset.wrapping_add(8) as u32),
                &raw mut zone,
            );
            offset = offset.wrapping_add(9);
        }
        rt::check!(CharacterRange::IsCanonical(&raw const l1), V8_Fatal, c"regexp::CharacterRange::IsCanonical(&l1)");
        rt::check!(CharacterRange::IsCanonical(&raw const l2), V8_Fatal, c"regexp::CharacterRange::IsCanonical(&l2)");
        let first_only = ZoneList_CharacterRange::new(4, &raw mut zone);
        let second_only = ZoneList_CharacterRange::new(4, &raw mut zone);
        let both = ZoneList_CharacterRange::new(4, &raw mut zone);
    }
}

pub static RegExpTest_CharacterRangeMerge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_CharacterRangeMerge_Test_test_info_() {
    *RegExpTest_CharacterRangeMerge_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d869);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CharacterRangeMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1851,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1851,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1851,
            ),
            unique_ptr_d869::release({
                *t_4.p() = make_unique_c7cf();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_CharacterRangeMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_Graph_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_Graph_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_Graph_Test),
    pub delete: unsafe fn(*mut RegExpTest_Graph_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_Graph_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_Graph_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_Graph_Test),
    pub Setup: unsafe fn(*mut RegExpTest_Graph_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_Graph_Test_VTABLE: rt::Const<(rt::VTable<RegExpTest_Graph_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTest_Graph_Test_vtable {
            destroy: RegExpTest_Graph_Test::dtor,
            delete: |p0| unsafe {
                RegExpTest_Graph_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RegExpTest_Graph_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RegExpTest_Graph_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const RegExpTest_Graph_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { Execute(c"\\b\\w+\\b".as_ptr(), false, true, true, false); }
}

pub static RegExpTest_Graph_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_Graph_Test_test_info_() {
    *RegExpTest_Graph_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8e5f);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Graph".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1939,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1939,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1939,
            ),
            unique_ptr_8e5f::release({
                *t_4.p() = make_unique_4117();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_Graph_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_AssertionMergingToNode_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_AssertionMergingToNode_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_AssertionMergingToNode_Test),
    pub delete: unsafe fn(*mut RegExpTest_AssertionMergingToNode_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_AssertionMergingToNode_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_AssertionMergingToNode_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_AssertionMergingToNode_Test),
    pub Setup: unsafe fn(*mut RegExpTest_AssertionMergingToNode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_AssertionMergingToNode_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_AssertionMergingToNode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_AssertionMergingToNode_Test_vtable {
        destroy: RegExpTest_AssertionMergingToNode_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_AssertionMergingToNode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_AssertionMergingToNode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_AssertionMergingToNode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_AssertionMergingToNode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        let CountAllNodes = RegExpTest_AssertionMergingToNode_Test_TestBody_Lambda { _empty: 0 };
        let g1 = Compile(c"\\b".as_ptr(), false, false, true, &raw mut zone);
        let g2 = Compile(c"\\b\\b".as_ptr(), false, false, true, &raw mut zone);
        let g3 = Compile(c"\\b(?:\\b)".as_ptr(), false, false, true, &raw mut zone);
        let g4 = Compile(c"\\b(?i:\\b)".as_ptr(), false, false, true, &raw mut zone);
        let g5 = Compile(c"\\b(\\b)".as_ptr(), false, false, true, &raw mut zone);
        let g6 = Compile(c"\\b(?=\\b)".as_ptr(), false, false, true, &raw mut zone);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Node_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"g1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const g1,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1972,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Node_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"g2".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const g2,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1973,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Node_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"g3".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const g3,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1974,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Node_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"g4".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const g4,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1975,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Node_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"g5".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const g5,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1976,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Node_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"g6".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const g6,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1977,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
        let c1 = RegExpTest_AssertionMergingToNode_Test_TestBody_Lambda::call(&raw const CountAllNodes, g1);
        let c2 = RegExpTest_AssertionMergingToNode_Test_TestBody_Lambda::call(&raw const CountAllNodes, g2);
        let c3 = RegExpTest_AssertionMergingToNode_Test_TestBody_Lambda::call(&raw const CountAllNodes, g3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"c1".as_ptr(), c"c2".as_ptr(), &raw const c1, &raw const c2);
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1985,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"c1".as_ptr(), c"c3".as_ptr(), &raw const c1, &raw const c3);
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1986,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_i32_i32(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"CountAllNodes(g4)".as_ptr(),
                &raw const c1,
                &RegExpTest_AssertionMergingToNode_Test_TestBody_Lambda::call(&raw const CountAllNodes, g4),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1990,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_i32_i32(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"CountAllNodes(g5)".as_ptr(),
                &raw const c1,
                &RegExpTest_AssertionMergingToNode_Test_TestBody_Lambda::call(&raw const CountAllNodes, g5),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1991,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_i32_i32(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"CountAllNodes(g6)".as_ptr(),
                &raw const c1,
                &RegExpTest_AssertionMergingToNode_Test_TestBody_Lambda::call(&raw const CountAllNodes, g6),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                        1992,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
    }
}

pub static RegExpTest_AssertionMergingToNode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_AssertionMergingToNode_Test_test_info_() {
    *RegExpTest_AssertionMergingToNode_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b731_6b731);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssertionMergingToNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1941,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1941,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                1941,
            ),
            __Cr_unique_ptr_b731_6b731::release({
                *t_4.p() = make_unique_1ad3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_AssertionMergingToNode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_AssertionMergingToNode_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl RegExpTest_AssertionMergingToNode_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, root: *mut Node) -> i32 {
        let mut visited = rt::room!(set_Node_ptr);
        set_Node_ptr::ctor(&raw mut visited);
        let _visited = rt::guard(&raw mut visited);
        let mut worklist = rt::room!(vector_Node_ptr);
        vector_Node_ptr::ctor(
            &raw mut worklist,
            initializer_list_Node_ptr { __begin_: &[root] as *const [*mut Node; 1] as *const *mut Node, __size_: 1 },
        );
        let _worklist = rt::guard(&raw mut worklist);
        while !vector_Node_ptr::empty(&raw const worklist) {
            let curr = *vector_Node_ptr::back(&raw mut worklist);
            vector_Node_ptr::pop_back(&raw mut worklist);
            if curr.is_null() || set_Node_ptr::count(&raw const visited, &raw const curr) != 0 {
                continue;
            }
            set_Node_ptr::insert(&raw mut visited, &raw const curr);
            let choice: *mut ChoiceNode = ((**(curr as *const *const Node_vtable)).AsChoiceNode)(curr);
            if !choice.is_null() {
                let range_1: *mut ZoneList_GuardedAlternative = ChoiceNode::alternatives(choice);
                for alt in
                    rt::each(ZoneList_GuardedAlternative::begin(range_1), ZoneList_GuardedAlternative::end(range_1))
                {
                    vector_Node_ptr::push_back(&raw mut worklist, &mut (*alt).node());
                }
            } else if !((**(curr as *const *const Node_vtable)).AsSeqNode)(curr).is_null() {
                vector_Node_ptr::push_back(
                    &raw mut worklist,
                    &mut SeqNode::on_success(((**(curr as *const *const Node_vtable)).AsSeqNode)(curr)),
                );
            }
        }
        set_Node_ptr::size(&raw const visited) as i32
    }
}

pub static global_use_counts: rt::Global<*mut i32> = rt::Global::new(std::ptr::null_mut::<i32>());

pub unsafe fn MockUseCounterCallback(
    isolate: *mut crate::include::v8_isolate::Isolate,
    feature: Isolate_UseCounterFeature,
) {
    let p_1 = (*global_use_counts.p()).offset(feature as isize);
    *p_1 = (*p_1).wrapping_add(1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_UseCountRegExp_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_UseCountRegExp_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContext_UseCountRegExp_Test),
    pub delete: unsafe fn(*mut RegExpTestWithContext_UseCountRegExp_Test),
    pub SetUp: unsafe fn(*mut RegExpTestWithContext_UseCountRegExp_Test),
    pub TearDown: unsafe fn(*mut RegExpTestWithContext_UseCountRegExp_Test),
    pub TestBody: unsafe fn(*mut RegExpTestWithContext_UseCountRegExp_Test),
    pub Setup: unsafe fn(*mut RegExpTestWithContext_UseCountRegExp_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTestWithContext_UseCountRegExp_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContext_UseCountRegExp_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTestWithContext_UseCountRegExp_Test_vtable {
        destroy: RegExpTestWithContext_UseCountRegExp_Test::dtor,
        delete: |p0| unsafe {
            RegExpTestWithContext_UseCountRegExp_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTestWithContext_UseCountRegExp_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTestWithContext_UseCountRegExp_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTestWithContext_UseCountRegExp_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut use_counts: [i32; 193] = [0; 193];
        *global_use_counts.p() = &raw mut use_counts as *mut i32;
        crate::include::v8_isolate::Isolate::SetUseCounterCallback(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(MockUseCounterCallback),
        );
        // Compat fix: RegExp.prototype.sticky == undefined; UseCounter tracks it
        let resultSticky =
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"RegExp.prototype.sticky".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(1, use_counts[11]);
        rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]");
        let _cmp = CmpEQImpl_i32_i32(0, use_counts[12]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpPrototypeToString]");
        rt::check!(
            Value::IsUndefined(Local_Value::op_arrow(&raw const resultSticky)),
            V8_Fatal,
            c"resultSticky->IsUndefined()"
        );
        // re.sticky has appropriate value and doesn't touch UseCounter
        let resultReSticky = v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"/a/.sticky".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(1, use_counts[11]);
        rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]");
        let _cmp = CmpEQImpl_i32_i32(0, use_counts[12]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpPrototypeToString]");
        rt::check!(
            Value::IsFalse(Local_Value::op_arrow(&raw const resultReSticky)),
            V8_Fatal,
            c"resultReSticky->IsFalse()"
        );
        // When the getter is called on another object, throw an exception
        // and don't increment the UseCounter
        let resultStickyError = v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var exception;try {   Object.getOwnPropertyDescriptor(RegExp.prototype, 'sticky')      .get.call(null);} catch (e) {  exception = e;}exception".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(1, use_counts[11]);
        rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]");
        let _cmp = CmpEQImpl_i32_i32(0, use_counts[12]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpPrototypeToString]");
        rt::check!(
            Value::IsObject(Local_Value::op_arrow(&raw const resultStickyError)),
            V8_Fatal,
            c"resultStickyError->IsObject()"
        );
        // RegExp.prototype.toString() returns '/(?:)/' as a compatibility fix;
        // a UseCounter is incremented to track it.
        let resultToString =
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"RegExp.prototype.toString().length".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(2, use_counts[11]);
        rt::check!(_cmp, V8_Fatal, c"2 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]");
        let _cmp = CmpEQImpl_i32_i32(1, use_counts[12]);
        rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kRegExpPrototypeToString]");
        rt::check!(
            Value::IsInt32(Local_Value::op_arrow(&raw const resultToString)),
            V8_Fatal,
            c"resultToString->IsInt32()"
        );
        let _cmp = CmpEQImpl_i32_i32(
            6,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&raw const resultToString),
                crate::include::v8_isolate::Isolate::GetCurrentContext(v8_TestWithIsolate::isolate(
                    this as *const v8_TestWithIsolate,
                )),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"6 == resultToString->Int32Value(isolate()->GetCurrentContext()).FromJust()");
        // .toString() works on normal RegExps
        let resultReToString =
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"/a/.toString().length".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(2, use_counts[11]);
        rt::check!(_cmp, V8_Fatal, c"2 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]");
        let _cmp = CmpEQImpl_i32_i32(1, use_counts[12]);
        rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kRegExpPrototypeToString]");
        rt::check!(
            Value::IsInt32(Local_Value::op_arrow(&raw const resultReToString)),
            V8_Fatal,
            c"resultReToString->IsInt32()"
        );
        let _cmp = CmpEQImpl_i32_i32(
            3,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&raw const resultReToString),
                crate::include::v8_isolate::Isolate::GetCurrentContext(v8_TestWithIsolate::isolate(
                    this as *const v8_TestWithIsolate,
                )),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == resultReToString->Int32Value(isolate()->GetCurrentContext()).FromJust()");
        // .toString() throws on non-RegExps that aren't RegExp.prototype
        let resultToStringError = v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"var exception;try { RegExp.prototype.toString.call(null) }catch (e) { exception = e; }exception".as_ptr(),
        );
        let _cmp = CmpEQImpl_i32_i32(2, use_counts[11]);
        rt::check!(_cmp, V8_Fatal, c"2 == use_counts[v8::Isolate::kRegExpPrototypeStickyGetter]");
        let _cmp = CmpEQImpl_i32_i32(1, use_counts[12]);
        rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kRegExpPrototypeToString]");
        rt::check!(
            Value::IsObject(Local_Value::op_arrow(&raw const resultToStringError)),
            V8_Fatal,
            c"resultToStringError->IsObject()"
        );
        *global_use_counts.p() = std::ptr::null_mut::<i32>();
    }
}

pub static RegExpTestWithContext_UseCountRegExp_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTestWithContext_UseCountRegExp_Test_test_info_() {
    *RegExpTestWithContext_UseCountRegExp_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_56c1);
        string::ctor_0(t_1.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UseCountRegExp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2009,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2009,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2009,
            ),
            unique_ptr_56c1::release({
                *t_4.p() = make_unique_0109();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContext_UseCountRegExp_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalStringResource {
    pub base: String__ExternalOneByteStringResource,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalStringResource_vtable {
    pub destroy: unsafe fn(*mut UncachedExternalStringResource),
    pub delete: unsafe fn(*mut UncachedExternalStringResource),
    pub IsCacheable: unsafe fn(*const UncachedExternalStringResource) -> bool,
    pub Unaccount: unsafe fn(*mut UncachedExternalStringResource, *mut crate::include::v8_isolate::Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const UncachedExternalStringResource) -> usize,
    pub EstimateSharedMemoryUsage: unsafe fn(
        *const UncachedExternalStringResource,
        *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    ),
    pub Dispose: unsafe fn(*mut UncachedExternalStringResource),
    pub Lock: unsafe fn(*const UncachedExternalStringResource),
    pub Unlock: unsafe fn(*const UncachedExternalStringResource),
    pub data: unsafe fn(*const UncachedExternalStringResource) -> *const i8,
    pub length: unsafe fn(*const UncachedExternalStringResource) -> usize,
}

pub static UncachedExternalStringResource_VTABLE: rt::Const<(rt::VTable<UncachedExternalStringResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UncachedExternalStringResource_vtable {
            destroy: UncachedExternalStringResource::dtor,
            delete: |p0| unsafe {
                UncachedExternalStringResource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: UncachedExternalStringResource::IsCacheable,
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: |p0| unsafe {
                String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
            },
            Lock: |p0| unsafe {
                String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase)
            },
            Unlock: |p0| unsafe {
                String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
            },
            data: UncachedExternalStringResource::data,
            length: UncachedExternalStringResource::length,
        },
    },));

impl UncachedExternalStringResource {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: String__ExternalOneByteStringResource::new() };
        this.base.base.vptr = &raw const UncachedExternalStringResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { c"abcdefghijklmnopqrstuvwxyz".as_ptr() }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { 26 }

    #[inline]
    pub unsafe fn IsCacheable(this: *const Self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_UncachedExternalString_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_UncachedExternalString_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContext_UncachedExternalString_Test),
    pub delete: unsafe fn(*mut RegExpTestWithContext_UncachedExternalString_Test),
    pub SetUp: unsafe fn(*mut RegExpTestWithContext_UncachedExternalString_Test),
    pub TearDown: unsafe fn(*mut RegExpTestWithContext_UncachedExternalString_Test),
    pub TestBody: unsafe fn(*mut RegExpTestWithContext_UncachedExternalString_Test),
    pub Setup:
        unsafe fn(*mut RegExpTestWithContext_UncachedExternalString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTestWithContext_UncachedExternalString_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContext_UncachedExternalString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTestWithContext_UncachedExternalString_Test_vtable {
        destroy: RegExpTestWithContext_UncachedExternalString_Test::dtor,
        delete: |p0| unsafe {
            RegExpTestWithContext_UncachedExternalString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTestWithContext_UncachedExternalString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTestWithContext_UncachedExternalString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTestWithContext_UncachedExternalString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let external =
            MaybeLocal_String_::ToLocalChecked(&mut crate::include::v8_primitive::String_::NewExternalOneByte(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                rt::new_at(
                    rt::operator_new(size_of::<UncachedExternalStringResource>())
                        as *mut UncachedExternalStringResource,
                    UncachedExternalStringResource::new(),
                ) as *mut String__ExternalOneByteStringResource,
            ));
        let _cmp = CmpEQImpl_Tagged_Map_ref_d225(
            HeapObject::map(
                &raw const (*Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const external), false)
                    .op_arrow()
                    .op_arrow()
                    .op_arrow())
                .base
                .base
                .base,
            ),
            ReadOnlyRoots::new_Isolate_ptr(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
                .uncached_external_one_byte_string_map(),
        );
        rt::check!(_cmp, V8_Fatal, c"v8::Utils::OpenDirectHandle(*external)->map() == ReadOnlyRoots(i_isolate()).uncached_external_one_byte_string_map()");
        let global =
            Context::Global(Local_Context::op_arrow(&TestWithContext::context(this as *const TestWithContext)));
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&raw const global),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"external".as_ptr(),
            )),
            Local_Value::new_String_(external),
        ));
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var re = /y(.)/; re.test('ab');".as_ptr());
        // TODO(v8:12781): once IsString matcher is added in
        // gmock-support.h, we could replace this.
        let result =
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"external.substring(1).match(re)[1]".as_ptr());
        rt::check!(Value::IsString(Local_Value::op_arrow(&raw const result)), V8_Fatal, c"result->IsString()");
        let mut utf8 = rt::room!(String__Utf8Value);
        String__Utf8Value::ctor(&raw mut utf8, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), result);
        let _utf8 = rt::guard(&raw mut utf8);
        let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"z".as_ptr(), String__Utf8Value::op_deref(&raw mut utf8)));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"z\", *utf8)");
    }
}

pub static RegExpTestWithContext_UncachedExternalString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTestWithContext_UncachedExternalString_Test_test_info_() {
    *RegExpTestWithContext_UncachedExternalString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f9b5);
        string::ctor_0(t_1.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UncachedExternalString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2082,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2082,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2082,
            ),
            unique_ptr_f9b5::release({
                *t_4.p() = make_unique_e52a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContext_UncachedExternalString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub unsafe fn CreatePeepholeNoChangeBytecode(m: *mut RegExpMacroAssembler) {
    let mut fail = Label::new();
    let mut backtrack = Label::new();
    ((**(m as *const *const RegExpMacroAssembler_vtable)).PushBacktrack)(m, &raw mut fail);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckNotAtStart)(m, 0, std::ptr::null_mut::<Label>());
    RegExpMacroAssembler::LoadCurrentCharacter(
        m,
        2,
        std::ptr::null_mut::<Label>(),
        true,
        1,
        RegExpMacroAssembler::kDefaultBoundsCheckOffset,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckNotCharacter)(
        m,
        b'o' as u32,
        std::ptr::null_mut::<Label>(),
    );
    RegExpMacroAssembler::LoadCurrentCharacter(
        m,
        1,
        std::ptr::null_mut::<Label>(),
        false,
        1,
        RegExpMacroAssembler::kDefaultBoundsCheckOffset,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckNotCharacter)(
        m,
        b'o' as u32,
        std::ptr::null_mut::<Label>(),
    );
    RegExpMacroAssembler::LoadCurrentCharacter(
        m,
        0,
        std::ptr::null_mut::<Label>(),
        false,
        1,
        RegExpMacroAssembler::kDefaultBoundsCheckOffset,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckNotCharacter)(
        m,
        b'f' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).WriteCurrentPositionToRegister)(m, 0, 0);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).WriteCurrentPositionToRegister)(m, 1, 3);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(m, 3);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).PushBacktrack)(m, &raw mut backtrack);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Succeed)(m);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut backtrack);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Backtrack)(m);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut fail);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Fail)(m);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeNoChange_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeNoChange_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_PeepholeNoChange_Test),
    pub delete: unsafe fn(*mut RegExpTest_PeepholeNoChange_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_PeepholeNoChange_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_PeepholeNoChange_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_PeepholeNoChange_Test),
    pub Setup: unsafe fn(*mut RegExpTest_PeepholeNoChange_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_PeepholeNoChange_Test_VTABLE: rt::Const<(rt::VTable<RegExpTest_PeepholeNoChange_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTest_PeepholeNoChange_Test_vtable {
            destroy: RegExpTest_PeepholeNoChange_Test::dtor,
            delete: |p0| unsafe {
                RegExpTest_PeepholeNoChange_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RegExpTest_PeepholeNoChange_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RegExpTest_PeepholeNoChange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_PeepholeNoChange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        )));
        rt::large!(orig, BytecodeGenerator);
        BytecodeGenerator::ctor(
            orig,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _orig = rt::guard(orig);
        rt::large!(opt, BytecodeGenerator);
        BytecodeGenerator::ctor(
            opt,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _opt = rt::guard(opt);
        CreatePeepholeNoChangeBytecode(orig as *mut RegExpMacroAssembler);
        CreatePeepholeNoChangeBytecode(opt as *mut RegExpMacroAssembler);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_5(
            factory,
            c"^foo".as_ptr() as *const [i8; 5],
            allocation_type::kYoung,
        ));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, false);
        let array = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                orig,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let length = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*array.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let byte_array = PrimitiveArrayBase_TrustedByteArray_4388::begin(
            array.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
        );
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, true);
        let array_optimized = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                opt,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let byte_array_optimized = PrimitiveArrayBase_TrustedByteArray_4388::begin(
            array_optimized.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        );
        let _cmp = CmpEQImpl_i32_i32(
            0,
            rt::memcmp(byte_array as *const rt::c_void, byte_array_optimized as *const rt::c_void, length as usize),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == memcmp(byte_array, byte_array_optimized, length)");
    }
}

pub static RegExpTest_PeepholeNoChange_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_PeepholeNoChange_Test_test_info_() {
    *RegExpTest_PeepholeNoChange_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cf04_9cf04);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PeepholeNoChange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2124,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2124,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2124,
            ),
            __Cr_unique_ptr_cf04_9cf04::release({
                *t_4.p() = __Cr_make_unique_97c3_712_797c3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_PeepholeNoChange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub unsafe fn CreatePeepholeSkipUntilBitInTableBytecode(m: *mut RegExpMacroAssembler, factory: *mut Factory) {
    let bit_table = FactoryBase_Factory::NewByteArray(
        factory as *mut FactoryBase_Factory,
        RegExpMacroAssembler::kTableSize as u32,
        allocation_type::kOld,
        kTaggedAligned,
    );
    for i in 0..RegExpMacroAssembler::kTableSize as u32 {
        PrimitiveArrayBase_ByteArray_u8::set(
            bit_table.op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8,
            i as i32,
            0,
        );
    }
    let mut start = Label::new();
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut start);
    RegExpMacroAssembler::LoadCurrentCharacter(
        m,
        0,
        std::ptr::null_mut::<Label>(),
        true,
        1,
        RegExpMacroAssembler::kDefaultBoundsCheckOffset,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckBitInTable)(
        m,
        rt::same_bytes(bit_table),
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(m, 1);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).GoTo)(m, &raw mut start);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeSkipUntilBitInTable_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeSkipUntilBitInTable_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_PeepholeSkipUntilBitInTable_Test),
    pub delete: unsafe fn(*mut RegExpTest_PeepholeSkipUntilBitInTable_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_PeepholeSkipUntilBitInTable_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_PeepholeSkipUntilBitInTable_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_PeepholeSkipUntilBitInTable_Test),
    pub Setup: unsafe fn(*mut RegExpTest_PeepholeSkipUntilBitInTable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_PeepholeSkipUntilBitInTable_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_PeepholeSkipUntilBitInTable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_PeepholeSkipUntilBitInTable_Test_vtable {
        destroy: RegExpTest_PeepholeSkipUntilBitInTable_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_PeepholeSkipUntilBitInTable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_PeepholeSkipUntilBitInTable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_PeepholeSkipUntilBitInTable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_PeepholeSkipUntilBitInTable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        )));
        rt::large!(orig, BytecodeGenerator);
        BytecodeGenerator::ctor(
            orig,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _orig = rt::guard(orig);
        rt::large!(opt, BytecodeGenerator);
        BytecodeGenerator::ctor(
            opt,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _opt = rt::guard(opt);
        CreatePeepholeSkipUntilBitInTableBytecode(orig as *mut RegExpMacroAssembler, factory);
        CreatePeepholeSkipUntilBitInTableBytecode(opt as *mut RegExpMacroAssembler, factory);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_6(
            factory,
            c"dummy".as_ptr() as *const [i8; 6],
            allocation_type::kYoung,
        ));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, false);
        let array = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                orig,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let length = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*array.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, true);
        let array_optimized = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                opt,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let length_optimized = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*array_optimized.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let length_expected: u32 = 48;
        let length_optimized_expected: u32 = 40;
        let _cmp = CmpEQImpl_u32_u32(length, length_expected);
        rt::check!(_cmp, V8_Fatal, c"length == length_expected");
        let _cmp = CmpEQImpl_u32_u32(length_optimized, length_optimized_expected);
        rt::check!(_cmp, V8_Fatal, c"length_optimized == length_optimized_expected");
        let _cmp = CmpEQImpl_Bytecode_Bytecode(bytecode::kSkipUntilBitInTable, GetBytecode(array_optimized, 0));
        rt::check!(_cmp, V8_Fatal, c"REB::kSkipUntilBitInTable == GetBytecode(array_optimized, 0)");
        let _cmp = CmpEQImpl_Bytecode_Bytecode(
            bytecode::kBacktrack,
            GetBytecode(array_optimized, Bytecodes::Size_Bytecode(bytecode::kSkipUntilBitInTable) as i32),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"REB::kBacktrack == GetBytecode(array_optimized, regexp::Bytecodes::Size(REB::kSkipUntilBitInTable))"
        );
    }
}

pub static RegExpTest_PeepholeSkipUntilBitInTable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_PeepholeSkipUntilBitInTable_Test_test_info_() {
    *RegExpTest_PeepholeSkipUntilBitInTable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8e0f);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PeepholeSkipUntilBitInTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2170,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2170,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2170,
            ),
            unique_ptr_8e0f::release({
                *t_4.p() = make_unique_fb6f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_PeepholeSkipUntilBitInTable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub unsafe fn CreatePeepholeSkipUntilCharBytecode(m: *mut RegExpMacroAssembler) {
    let mut start = Label::new();
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut start);
    RegExpMacroAssembler::LoadCurrentCharacter(m, 0, std::ptr::null_mut::<Label>(), true, 1, 2);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(
        m,
        b'x' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(m, 1);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).GoTo)(m, &raw mut start);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeSkipUntilChar_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeSkipUntilChar_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_PeepholeSkipUntilChar_Test),
    pub delete: unsafe fn(*mut RegExpTest_PeepholeSkipUntilChar_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_PeepholeSkipUntilChar_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_PeepholeSkipUntilChar_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_PeepholeSkipUntilChar_Test),
    pub Setup: unsafe fn(*mut RegExpTest_PeepholeSkipUntilChar_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_PeepholeSkipUntilChar_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_PeepholeSkipUntilChar_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_PeepholeSkipUntilChar_Test_vtable {
        destroy: RegExpTest_PeepholeSkipUntilChar_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_PeepholeSkipUntilChar_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_PeepholeSkipUntilChar_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_PeepholeSkipUntilChar_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_PeepholeSkipUntilChar_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        )));
        rt::large!(orig, BytecodeGenerator);
        BytecodeGenerator::ctor(
            orig,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _orig = rt::guard(orig);
        rt::large!(opt, BytecodeGenerator);
        BytecodeGenerator::ctor(
            opt,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _opt = rt::guard(opt);
        CreatePeepholeSkipUntilCharBytecode(orig as *mut RegExpMacroAssembler);
        CreatePeepholeSkipUntilCharBytecode(opt as *mut RegExpMacroAssembler);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_6(
            factory,
            c"dummy".as_ptr() as *const [i8; 6],
            allocation_type::kYoung,
        ));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, false);
        let array = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                orig,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let length = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*array.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, true);
        let array_optimized = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                opt,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let length_optimized = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*array_optimized.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let length_expected: u32 = 32;
        let length_optimized_expected: u32 = 24;
        let _cmp = CmpEQImpl_u32_u32(length, length_expected);
        rt::check!(_cmp, V8_Fatal, c"length == length_expected");
        let _cmp = CmpEQImpl_u32_u32(length_optimized, length_optimized_expected);
        rt::check!(_cmp, V8_Fatal, c"length_optimized == length_optimized_expected");
        let _cmp = CmpEQImpl_Bytecode_Bytecode(bytecode::kSkipUntilChar, GetBytecode(array_optimized, 0));
        rt::check!(_cmp, V8_Fatal, c"REB::kSkipUntilChar == GetBytecode(array_optimized, 0)");
        let _cmp = CmpEQImpl_Bytecode_Bytecode(
            bytecode::kBacktrack,
            GetBytecode(array_optimized, Bytecodes::Size_Bytecode(bytecode::kSkipUntilChar) as i32),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"REB::kBacktrack == GetBytecode(array_optimized, regexp::Bytecodes::Size(REB::kSkipUntilChar))"
        );
    }
}

pub static RegExpTest_PeepholeSkipUntilChar_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_PeepholeSkipUntilChar_Test_test_info_() {
    *RegExpTest_PeepholeSkipUntilChar_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6f17);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PeepholeSkipUntilChar".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2223,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2223,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2223,
            ),
            unique_ptr_6f17::release({
                *t_4.p() = make_unique_221e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_PeepholeSkipUntilChar_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub unsafe fn CreatePeepholeSkipUntilCharAndBytecode(m: *mut RegExpMacroAssembler) {
    let mut start = Label::new();
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut start);
    RegExpMacroAssembler::LoadCurrentCharacter(m, 0, std::ptr::null_mut::<Label>(), true, 1, 2);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
        m,
        b'x' as u32,
        0xFF,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(m, 1);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).GoTo)(m, &raw mut start);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeSkipUntilCharAnd_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeSkipUntilCharAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_PeepholeSkipUntilCharAnd_Test),
    pub delete: unsafe fn(*mut RegExpTest_PeepholeSkipUntilCharAnd_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_PeepholeSkipUntilCharAnd_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_PeepholeSkipUntilCharAnd_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_PeepholeSkipUntilCharAnd_Test),
    pub Setup: unsafe fn(*mut RegExpTest_PeepholeSkipUntilCharAnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_PeepholeSkipUntilCharAnd_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_PeepholeSkipUntilCharAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_PeepholeSkipUntilCharAnd_Test_vtable {
        destroy: RegExpTest_PeepholeSkipUntilCharAnd_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_PeepholeSkipUntilCharAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_PeepholeSkipUntilCharAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_PeepholeSkipUntilCharAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_PeepholeSkipUntilCharAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        )));
        rt::large!(orig, BytecodeGenerator);
        BytecodeGenerator::ctor(
            orig,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _orig = rt::guard(orig);
        rt::large!(opt, BytecodeGenerator);
        BytecodeGenerator::ctor(
            opt,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _opt = rt::guard(opt);
        CreatePeepholeSkipUntilCharAndBytecode(orig as *mut RegExpMacroAssembler);
        CreatePeepholeSkipUntilCharAndBytecode(opt as *mut RegExpMacroAssembler);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_6(
            factory,
            c"dummy".as_ptr() as *const [i8; 6],
            allocation_type::kYoung,
        ));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, false);
        let array = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                orig,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let length = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*array.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, true);
        let array_optimized = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                opt,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let length_optimized = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*array_optimized.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let length_expected: u32 = 36;
        let length_optimized_expected: u32 = 28;
        let _cmp = CmpEQImpl_u32_u32(length, length_expected);
        rt::check!(_cmp, V8_Fatal, c"length == length_expected");
        let _cmp = CmpEQImpl_u32_u32(length_optimized, length_optimized_expected);
        rt::check!(_cmp, V8_Fatal, c"length_optimized == length_optimized_expected");
        let _cmp = CmpEQImpl_Bytecode_Bytecode(bytecode::kSkipUntilCharAnd, GetBytecode(array_optimized, 0));
        rt::check!(_cmp, V8_Fatal, c"REB::kSkipUntilCharAnd == GetBytecode(array_optimized, 0)");
        let _cmp = CmpEQImpl_Bytecode_Bytecode(
            bytecode::kBacktrack,
            GetBytecode(array_optimized, Bytecodes::Size_Bytecode(bytecode::kSkipUntilCharAnd) as i32),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"REB::kBacktrack == GetBytecode(array_optimized, regexp::Bytecodes::Size(REB::kSkipUntilCharAnd))"
        );
    }
}

pub static RegExpTest_PeepholeSkipUntilCharAnd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_PeepholeSkipUntilCharAnd_Test_test_info_() {
    *RegExpTest_PeepholeSkipUntilCharAnd_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e493);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PeepholeSkipUntilCharAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2276,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2276,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2276,
            ),
            unique_ptr_e493::release({
                *t_4.p() = make_unique_f3fe();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_PeepholeSkipUntilCharAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub unsafe fn CreatePeepholeSkipUntilCharOrCharBytecode(m: *mut RegExpMacroAssembler) {
    let mut start = Label::new();
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut start);
    RegExpMacroAssembler::LoadCurrentCharacter(
        m,
        0,
        std::ptr::null_mut::<Label>(),
        true,
        1,
        RegExpMacroAssembler::kDefaultBoundsCheckOffset,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(
        m,
        b'x' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(
        m,
        b'y' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(m, 1);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).GoTo)(m, &raw mut start);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeSkipUntilCharOrChar_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeSkipUntilCharOrChar_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_PeepholeSkipUntilCharOrChar_Test),
    pub delete: unsafe fn(*mut RegExpTest_PeepholeSkipUntilCharOrChar_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_PeepholeSkipUntilCharOrChar_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_PeepholeSkipUntilCharOrChar_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_PeepholeSkipUntilCharOrChar_Test),
    pub Setup: unsafe fn(*mut RegExpTest_PeepholeSkipUntilCharOrChar_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_PeepholeSkipUntilCharOrChar_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_PeepholeSkipUntilCharOrChar_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_PeepholeSkipUntilCharOrChar_Test_vtable {
        destroy: RegExpTest_PeepholeSkipUntilCharOrChar_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_PeepholeSkipUntilCharOrChar_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_PeepholeSkipUntilCharOrChar_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_PeepholeSkipUntilCharOrChar_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_PeepholeSkipUntilCharOrChar_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        )));
        rt::large!(orig, BytecodeGenerator);
        BytecodeGenerator::ctor(
            orig,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _orig = rt::guard(orig);
        rt::large!(opt, BytecodeGenerator);
        BytecodeGenerator::ctor(
            opt,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _opt = rt::guard(opt);
        CreatePeepholeSkipUntilCharOrCharBytecode(orig as *mut RegExpMacroAssembler);
        CreatePeepholeSkipUntilCharOrCharBytecode(opt as *mut RegExpMacroAssembler);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_6(
            factory,
            c"dummy".as_ptr() as *const [i8; 6],
            allocation_type::kYoung,
        ));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, false);
        let array = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                orig,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let length = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*array.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, true);
        let array_optimized = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                opt,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let length_optimized = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*array_optimized.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let length_expected: u32 = 40;
        let length_optimized_expected: u32 = 28;
        let _cmp = CmpEQImpl_u32_u32(length, length_expected);
        rt::check!(_cmp, V8_Fatal, c"length == length_expected");
        let _cmp = CmpEQImpl_u32_u32(length_optimized, length_optimized_expected);
        rt::check!(_cmp, V8_Fatal, c"length_optimized == length_optimized_expected");
        let _cmp = CmpEQImpl_Bytecode_Bytecode(bytecode::kSkipUntilCharOrChar, GetBytecode(array_optimized, 0));
        rt::check!(_cmp, V8_Fatal, c"REB::kSkipUntilCharOrChar == GetBytecode(array_optimized, 0)");
        let _cmp = CmpEQImpl_Bytecode_Bytecode(
            bytecode::kBacktrack,
            GetBytecode(array_optimized, Bytecodes::Size_Bytecode(bytecode::kSkipUntilCharOrChar) as i32),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"REB::kBacktrack == GetBytecode(array_optimized, (regexp::Bytecodes::Size(REB::kSkipUntilCharOrChar)))"
        );
    }
}

pub static RegExpTest_PeepholeSkipUntilCharOrChar_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_PeepholeSkipUntilCharOrChar_Test_test_info_() {
    *RegExpTest_PeepholeSkipUntilCharOrChar_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_84b8);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PeepholeSkipUntilCharOrChar".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2331,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2331,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2331,
            ),
            unique_ptr_84b8::release({
                *t_4.p() = __Cr_make_unique_fed0_712_6fed0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_PeepholeSkipUntilCharOrChar_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub unsafe fn CreatePeepholeSkipUntilGtOrNotBitInTableBytecode(m: *mut RegExpMacroAssembler, factory: *mut Factory) {
    let bit_table = FactoryBase_Factory::NewByteArray(
        factory as *mut FactoryBase_Factory,
        RegExpMacroAssembler::kTableSize as u32,
        allocation_type::kOld,
        kTaggedAligned,
    );
    for i in 0..RegExpMacroAssembler::kTableSize as u32 {
        PrimitiveArrayBase_ByteArray_u8::set(
            bit_table.op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8,
            i as i32,
            0,
        );
    }
    let mut start = Label::new();
    let mut end = Label::new();
    let mut advance = Label::new();
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut start);
    RegExpMacroAssembler::LoadCurrentCharacter(
        m,
        0,
        std::ptr::null_mut::<Label>(),
        true,
        1,
        RegExpMacroAssembler::kDefaultBoundsCheckOffset,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacterGT)(
        m,
        b'x' as u16,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckBitInTable)(
        m,
        rt::same_bytes(bit_table),
        &raw mut advance,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).GoTo)(m, &raw mut end);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut advance);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(m, 1);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).GoTo)(m, &raw mut start);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut end);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test),
    pub delete: unsafe fn(*mut RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test),
    pub Setup:
        unsafe fn(*mut RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test_vtable {
        destroy: RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        )));
        rt::large!(orig, BytecodeGenerator);
        BytecodeGenerator::ctor(
            orig,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _orig = rt::guard(orig);
        rt::large!(opt, BytecodeGenerator);
        BytecodeGenerator::ctor(
            opt,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _opt = rt::guard(opt);
        CreatePeepholeSkipUntilGtOrNotBitInTableBytecode(orig as *mut RegExpMacroAssembler, factory);
        CreatePeepholeSkipUntilGtOrNotBitInTableBytecode(opt as *mut RegExpMacroAssembler, factory);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_6(
            factory,
            c"dummy".as_ptr() as *const [i8; 6],
            allocation_type::kYoung,
        ));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, false);
        let array = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                orig,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let length = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*array.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, true);
        let array_optimized = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                opt,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let length_optimized = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*array_optimized.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let length_expected: u32 = 64;
        let length_optimized_expected: u32 = 40;
        let _cmp = CmpEQImpl_u32_u32(length, length_expected);
        rt::check!(_cmp, V8_Fatal, c"length == length_expected");
        let _cmp = CmpEQImpl_u32_u32(length_optimized, length_optimized_expected);
        rt::check!(_cmp, V8_Fatal, c"length_optimized == length_optimized_expected");
        let _cmp = CmpEQImpl_Bytecode_Bytecode(bytecode::kSkipUntilGtOrNotBitInTable, GetBytecode(array_optimized, 0));
        rt::check!(_cmp, V8_Fatal, c"REB::kSkipUntilGtOrNotBitInTable == GetBytecode(array_optimized, 0)");
        let _cmp = CmpEQImpl_Bytecode_Bytecode(
            bytecode::kBacktrack,
            GetBytecode(array_optimized, Bytecodes::Size_Bytecode(bytecode::kSkipUntilGtOrNotBitInTable) as i32),
        );
        rt::check!(_cmp, V8_Fatal, c"REB::kBacktrack == GetBytecode(array_optimized, regexp::Bytecodes::Size( REB::kSkipUntilGtOrNotBitInTable))");
    }
}

pub static RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test_test_info_() {
    *RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3bb5);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PeepholeSkipUntilGtOrNotBitInTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2396,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2396,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2396,
            ),
            unique_ptr_3bb5::release({
                *t_4.p() = make_unique_be30();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_PeepholeSkipUntilGtOrNotBitInTable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub unsafe fn CreatePeepholeLabelFixupsInsideBytecode(
    m: *mut RegExpMacroAssembler,
    dummy_before: *mut Label,
    dummy_after: *mut Label,
    dummy_inside: *mut Label,
) {
    let mut loop_ = Label::new();
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, dummy_before);
    RegExpMacroAssembler::LoadCurrentCharacter(
        m,
        0,
        dummy_before,
        true,
        1,
        RegExpMacroAssembler::kDefaultBoundsCheckOffset,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(m, b'a' as u32, dummy_after);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(m, b'b' as u32, dummy_inside);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut loop_);
    RegExpMacroAssembler::LoadCurrentCharacter(
        m,
        0,
        std::ptr::null_mut::<Label>(),
        true,
        1,
        RegExpMacroAssembler::kDefaultBoundsCheckOffset,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(
        m,
        b'x' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, dummy_inside);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(
        m,
        b'y' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(m, 1);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).GoTo)(m, &raw mut loop_);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, dummy_after);
    RegExpMacroAssembler::LoadCurrentCharacter(
        m,
        0,
        dummy_before,
        true,
        1,
        RegExpMacroAssembler::kDefaultBoundsCheckOffset,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(m, b'a' as u32, dummy_after);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(m, b'b' as u32, dummy_inside);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeLabelFixupsInside_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeLabelFixupsInside_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_PeepholeLabelFixupsInside_Test),
    pub delete: unsafe fn(*mut RegExpTest_PeepholeLabelFixupsInside_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_PeepholeLabelFixupsInside_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_PeepholeLabelFixupsInside_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_PeepholeLabelFixupsInside_Test),
    pub Setup: unsafe fn(*mut RegExpTest_PeepholeLabelFixupsInside_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_PeepholeLabelFixupsInside_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_PeepholeLabelFixupsInside_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_PeepholeLabelFixupsInside_Test_vtable {
        destroy: RegExpTest_PeepholeLabelFixupsInside_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_PeepholeLabelFixupsInside_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_PeepholeLabelFixupsInside_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_PeepholeLabelFixupsInside_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_PeepholeLabelFixupsInside_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        )));
        rt::large!(orig, BytecodeGenerator);
        BytecodeGenerator::ctor(
            orig,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _orig = rt::guard(orig);
        rt::large!(opt, BytecodeGenerator);
        BytecodeGenerator::ctor(
            opt,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _opt = rt::guard(opt);
        let mut dummy_before = Label::new();
        let mut dummy_after = Label::new();
        let mut dummy_inside = Label::new();
        CreatePeepholeLabelFixupsInsideBytecode(
            opt as *mut RegExpMacroAssembler,
            &raw mut dummy_before,
            &raw mut dummy_after,
            &raw mut dummy_inside,
        );
        let mut dummy_before = Label::new();
        let mut dummy_after = Label::new();
        let mut dummy_inside = Label::new();
        CreatePeepholeLabelFixupsInsideBytecode(
            orig as *mut RegExpMacroAssembler,
            &raw mut dummy_before,
            &raw mut dummy_after,
            &raw mut dummy_inside,
        );
        let _cmp = CmpEQImpl_i32_i32(0, dummy_before.pos());
        rt::check!(_cmp, V8_Fatal, c"0x00 == dummy_before.pos()");
        let _cmp = CmpEQImpl_i32_i32(0x30, dummy_inside.pos());
        rt::check!(_cmp, V8_Fatal, c"0x30 == dummy_inside.pos()");
        let _cmp = CmpEQImpl_i32_i32(0x40, dummy_after.pos());
        rt::check!(_cmp, V8_Fatal, c"0x40 == dummy_after.pos()");
        let mut labels: [*const Label; 3] = [&raw const dummy_before, &raw const dummy_after, &raw const dummy_inside];
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_6(
            factory,
            c"dummy".as_ptr() as *const [i8; 6],
            allocation_type::kYoung,
        ));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, false);
        let array = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                orig,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        for label_idx in 0..3i32 {
            for pos_idx in 0..2i32 {
                let _cmp = CmpEQImpl_i32_u8(
                    (**(&raw mut labels as *mut *const Label).offset(label_idx as isize)).pos(),
                    PrimitiveArrayBase_TrustedByteArray_4388::get(
                        array.op_arrow().op_arrow().op_arrow() as *const PrimitiveArrayBase_TrustedByteArray_4388,
                        *((RegExpTest_PeepholeLabelFixupsInside_Test_TestBody_label_positions.p() as *const [i32; 3])
                            .offset(label_idx as isize) as *const i32)
                            .offset(pos_idx as isize),
                    ),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"labels[label_idx]->pos() == array->get(label_positions[label_idx][pos_idx])"
                );
            }
        }
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, true);
        let array_optimized = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                opt,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        for label_idx in 0..3i32 {
            for pos_idx in 0..2i32 {
                let label_pos: i32 = (*((RegExpTest_PeepholeLabelFixupsInside_Test_TestBody_label_positions.p()
                    as *const [i32; 3])
                    .offset(label_idx as isize) as *const i32)
                    .offset(pos_idx as isize))
                .wrapping_add(
                    *(RegExpTest_PeepholeLabelFixupsInside_Test_TestBody_pos_fixups.p() as *const i32)
                        .offset(pos_idx as isize),
                );
                let jump_address =
                    *(PrimitiveArrayBase_TrustedByteArray_4388::begin(array_optimized.op_arrow().op_arrow().op_arrow()
                        as *mut PrimitiveArrayBase_TrustedByteArray_4388)
                    .offset(label_pos as isize) as *mut u32) as i32;
                let expected_jump_address: i32 =
                    (**(&raw mut labels as *mut *const Label).offset(label_idx as isize)).pos().wrapping_add(
                        *(RegExpTest_PeepholeLabelFixupsInside_Test_TestBody_target_fixups.p() as *const i32)
                            .offset(label_idx as isize),
                    );
                let _cmp = CmpEQImpl_i32_i32(expected_jump_address, jump_address);
                rt::check!(_cmp, V8_Fatal, c"expected_jump_address == jump_address");
            }
        }
    }
}

pub static RegExpTest_PeepholeLabelFixupsInside_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_PeepholeLabelFixupsInside_Test_test_info_() {
    *RegExpTest_PeepholeLabelFixupsInside_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_672f);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PeepholeLabelFixupsInside".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2464,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2464,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2464,
            ),
            unique_ptr_672f::release({
                *t_4.p() = make_unique_d683();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_PeepholeLabelFixupsInside_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub static RegExpTest_PeepholeLabelFixupsInside_Test_TestBody_label_positions: rt::Const<[[i32; 3]; 4]> =
    rt::Const::new([[8, 0x48, 0], [0x10, 0x50, 0], [0x18, 0x58, 0], [0; 3]]);

pub static RegExpTest_PeepholeLabelFixupsInside_Test_TestBody_pos_fixups: rt::Const<[i32; 2]> = rt::Const::new([0, 4]);

pub static RegExpTest_PeepholeLabelFixupsInside_Test_TestBody_target_fixups: rt::Const<[i32; 3]> =
    rt::Const::new([0, 4, 4]);

pub unsafe fn CreatePeepholeLabelFixupsComplexBytecode(
    m: *mut RegExpMacroAssembler,
    dummy_before: *mut Label,
    dummy_between: *mut Label,
    dummy_after: *mut Label,
    dummy_inside: *mut Label,
) {
    let mut loop1 = Label::new();
    let mut loop2 = Label::new();
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, dummy_before);
    RegExpMacroAssembler::LoadCurrentCharacter(
        m,
        0,
        dummy_before,
        true,
        1,
        RegExpMacroAssembler::kDefaultBoundsCheckOffset,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(m, b'a' as u32, dummy_between);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(m, b'b' as u32, dummy_after);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(m, b'c' as u32, dummy_inside);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut loop1);
    RegExpMacroAssembler::LoadCurrentCharacter(
        m,
        0,
        std::ptr::null_mut::<Label>(),
        true,
        1,
        RegExpMacroAssembler::kDefaultBoundsCheckOffset,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(
        m,
        b'x' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(
        m,
        b'y' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(m, 1);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).GoTo)(m, &raw mut loop1);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, dummy_between);
    RegExpMacroAssembler::LoadCurrentCharacter(
        m,
        0,
        dummy_before,
        true,
        1,
        RegExpMacroAssembler::kDefaultBoundsCheckOffset,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(m, b'a' as u32, dummy_between);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(m, b'b' as u32, dummy_after);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(m, b'c' as u32, dummy_inside);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut loop2);
    RegExpMacroAssembler::LoadCurrentCharacter(
        m,
        0,
        std::ptr::null_mut::<Label>(),
        true,
        1,
        RegExpMacroAssembler::kDefaultBoundsCheckOffset,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(
        m,
        b'x' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, dummy_inside);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(
        m,
        b'y' as u32,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(m, 1);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).GoTo)(m, &raw mut loop2);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, dummy_after);
    RegExpMacroAssembler::LoadCurrentCharacter(
        m,
        0,
        dummy_before,
        true,
        1,
        RegExpMacroAssembler::kDefaultBoundsCheckOffset,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(m, b'a' as u32, dummy_between);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(m, b'b' as u32, dummy_after);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(m, b'c' as u32, dummy_inside);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeLabelFixupsComplex_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeLabelFixupsComplex_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_PeepholeLabelFixupsComplex_Test),
    pub delete: unsafe fn(*mut RegExpTest_PeepholeLabelFixupsComplex_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_PeepholeLabelFixupsComplex_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_PeepholeLabelFixupsComplex_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_PeepholeLabelFixupsComplex_Test),
    pub Setup: unsafe fn(*mut RegExpTest_PeepholeLabelFixupsComplex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_PeepholeLabelFixupsComplex_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_PeepholeLabelFixupsComplex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_PeepholeLabelFixupsComplex_Test_vtable {
        destroy: RegExpTest_PeepholeLabelFixupsComplex_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_PeepholeLabelFixupsComplex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_PeepholeLabelFixupsComplex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_PeepholeLabelFixupsComplex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_PeepholeLabelFixupsComplex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        )));
        rt::large!(orig, BytecodeGenerator);
        BytecodeGenerator::ctor(
            orig,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _orig = rt::guard(orig);
        rt::large!(opt, BytecodeGenerator);
        BytecodeGenerator::ctor(
            opt,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _opt = rt::guard(opt);
        let mut dummy_before = Label::new();
        let mut dummy_between = Label::new();
        let mut dummy_after = Label::new();
        let mut dummy_inside = Label::new();
        CreatePeepholeLabelFixupsComplexBytecode(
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
        CreatePeepholeLabelFixupsComplexBytecode(
            orig as *mut RegExpMacroAssembler,
            &raw mut dummy_before,
            &raw mut dummy_between,
            &raw mut dummy_after,
            &raw mut dummy_inside,
        );
        let _cmp = CmpEQImpl_i32_i32(0, dummy_before.pos());
        rt::check!(_cmp, V8_Fatal, c"0x00 == dummy_before.pos()");
        let _cmp = CmpEQImpl_i32_i32(0x48, dummy_between.pos());
        rt::check!(_cmp, V8_Fatal, c"0x48 == dummy_between.pos()");
        let _cmp = CmpEQImpl_i32_i32(0x80, dummy_inside.pos());
        rt::check!(_cmp, V8_Fatal, c"0x80 == dummy_inside.pos()");
        let _cmp = CmpEQImpl_i32_i32(0x90, dummy_after.pos());
        rt::check!(_cmp, V8_Fatal, c"0x90 == dummy_after.pos()");
        let mut labels: [*const Label; 4] =
            [&raw const dummy_before, &raw const dummy_between, &raw const dummy_after, &raw const dummy_inside];
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_6(
            factory,
            c"dummy".as_ptr() as *const [i8; 6],
            allocation_type::kYoung,
        ));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, false);
        let array = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                orig,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        for label_idx in 0..4i32 {
            for pos_idx in 0..3i32 {
                let _cmp = CmpEQImpl_i32_u8(
                    (**(&raw mut labels as *mut *const Label).offset(label_idx as isize)).pos(),
                    PrimitiveArrayBase_TrustedByteArray_4388::get(
                        array.op_arrow().op_arrow().op_arrow() as *const PrimitiveArrayBase_TrustedByteArray_4388,
                        *((RegExpTest_PeepholeLabelFixupsComplex_Test_TestBody_label_positions.p() as *const [i32; 3])
                            .offset(label_idx as isize) as *const i32)
                            .offset(pos_idx as isize),
                    ),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"labels[label_idx]->pos() == array->get(label_positions[label_idx][pos_idx])"
                );
            }
        }
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, true);
        let array_optimized = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                opt,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        for label_idx in 0..4i32 {
            for pos_idx in 0..3i32 {
                let label_pos: i32 = (*((RegExpTest_PeepholeLabelFixupsComplex_Test_TestBody_label_positions.p()
                    as *const [i32; 3])
                    .offset(label_idx as isize) as *const i32)
                    .offset(pos_idx as isize))
                .wrapping_add(
                    *(RegExpTest_PeepholeLabelFixupsComplex_Test_TestBody_pos_fixups.p() as *const i32)
                        .offset(pos_idx as isize),
                );
                let jump_address =
                    *(PrimitiveArrayBase_TrustedByteArray_4388::begin(array_optimized.op_arrow().op_arrow().op_arrow()
                        as *mut PrimitiveArrayBase_TrustedByteArray_4388)
                    .offset(label_pos as isize) as *mut u32) as i32;
                let expected_jump_address: i32 =
                    (**(&raw mut labels as *mut *const Label).offset(label_idx as isize)).pos().wrapping_add(
                        *(RegExpTest_PeepholeLabelFixupsComplex_Test_TestBody_target_fixups.p() as *const i32)
                            .offset(label_idx as isize),
                    );
                let _cmp = CmpEQImpl_i32_i32(expected_jump_address, jump_address);
                rt::check!(_cmp, V8_Fatal, c"expected_jump_address == jump_address");
            }
        }
    }
}

pub static RegExpTest_PeepholeLabelFixupsComplex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_PeepholeLabelFixupsComplex_Test_test_info_() {
    *RegExpTest_PeepholeLabelFixupsComplex_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6223_36223);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PeepholeLabelFixupsComplex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2571,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2571,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2571,
            ),
            __Cr_unique_ptr_6223_36223::release({
                *t_4.p() = __Cr_make_unique_938b_712_e938b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_PeepholeLabelFixupsComplex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub static RegExpTest_PeepholeLabelFixupsComplex_Test_TestBody_label_positions: rt::Const<[[i32; 3]; 4]> =
    rt::Const::new([[8, 0x50, 0x98], [0x10, 0x58, 0xa0], [0x18, 0x60, 0xa8], [0x20, 0x68, 0xb0]]);

pub static RegExpTest_PeepholeLabelFixupsComplex_Test_TestBody_pos_fixups: rt::Const<[i32; 3]> =
    rt::Const::new([0, -12, -8]);

pub static RegExpTest_PeepholeLabelFixupsComplex_Test_TestBody_target_fixups: rt::Const<[i32; 4]> =
    rt::Const::new([0, -12, -8, -8]);

pub unsafe fn EmitMasked3PrecursorRegion(m: *mut RegExpMacroAssembler, bit_table: Handle_ByteArray) {
    // Region A precursor for SkipUntilOneOfMasked3. The SkipUntilBitInTable
    // header is itself peephole-derived (LCC+CBIT+ACAG) so that the Masked3 fold
    // is delayed to pass 3.
    let mut start = Label::new();
    let mut after_loop = Label::new();
    let mut bc4 = Label::new();
    let mut bc5 = Label::new();
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut start);
    RegExpMacroAssembler::LoadCurrentCharacter(
        m,
        0,
        &raw mut after_loop,
        true,
        1,
        RegExpMacroAssembler::kDefaultBoundsCheckOffset,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckBitInTable)(
        m,
        rt::same_bytes(bit_table),
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(m, 1);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).GoTo)(m, &raw mut start);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut after_loop);
    RegExpMacroAssembler::LoadCurrentCharacter(m, 0, std::ptr::null_mut::<Label>(), true, 4, 4);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
        m,
        0x61626364,
        0xffffffff,
        &raw mut bc5,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut bc4);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(m, 1);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).GoTo)(m, &raw mut start);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut bc5);
    RegExpMacroAssembler::LoadCurrentCharacter(
        m,
        0,
        &raw mut bc4,
        true,
        4,
        RegExpMacroAssembler::kDefaultBoundsCheckOffset,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
        m,
        0x65666768,
        0xffffffff,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
        m,
        0x696a6b6c,
        0xffffffff,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckNotCharacterAfterAnd)(
        m,
        0x6d6e6f70,
        0xffffffff,
        &raw mut bc4,
    );
}

pub unsafe fn EmitMaskedPrecursorRegion(m: *mut RegExpMacroAssembler) {
    // Region B precursor for SkipUntilOneOfMasked. Folds in pass 2 and emits
    // on_match2 via kOffsetAfterSequence.
    let mut start = Label::new();
    let mut second = Label::new();
    let mut adv = Label::new();
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut start);
    RegExpMacroAssembler::LoadCurrentCharacter(m, 0, std::ptr::null_mut::<Label>(), true, 4, 4);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
        m,
        0x61616161,
        0xffffffff,
        &raw mut second,
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut adv);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(m, 1);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).GoTo)(m, &raw mut start);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).Bind)(m, &raw mut second);
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
        m,
        0x62626262,
        0xffffffff,
        std::ptr::null_mut::<Label>(),
    );
    ((**(m as *const *const RegExpMacroAssembler_vtable)).CheckNotCharacterAfterAnd)(
        m,
        0x63636363,
        0xffffffff,
        &raw mut adv,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test),
    pub delete: unsafe fn(*mut RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test),
    pub Setup: unsafe fn(
        *mut RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test_vtable {
        destroy: RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        )));
        rt::large!(opt, BytecodeGenerator);
        BytecodeGenerator::ctor(
            opt,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            RegExpMacroAssembler::LATIN1,
        );
        let _opt = rt::guard(opt);
        let bit_table = FactoryBase_Factory::NewByteArray(
            factory as *mut FactoryBase_Factory,
            RegExpMacroAssembler::kTableSize as u32,
            allocation_type::kOld,
            kTaggedAligned,
        );
        for i in 0..RegExpMacroAssembler::kTableSize as u32 {
            PrimitiveArrayBase_ByteArray_u8::set(
                bit_table.op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8,
                i as i32,
                0,
            );
        }
        EmitMasked3PrecursorRegion(opt as *mut RegExpMacroAssembler, bit_table);
        EmitMasked3PrecursorRegion(opt as *mut RegExpMacroAssembler, bit_table);
        EmitMaskedPrecursorRegion(opt as *mut RegExpMacroAssembler);
        let source = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_6(
            factory,
            c"dummy".as_ptr() as *const [i8; 6],
            allocation_type::kYoung,
        ));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_peephole_optimization, true);
        let array_optimized = TrustedCast_TrustedByteArray_e741(
            BytecodeGenerator::GetCode(
                opt,
                CreateRegExpData(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), source),
                Flags::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let length_optimized = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*array_optimized.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        // Find the SkipUntilOneOfMasked emitted by pass 2 and verify its on_match2
        // operand was properly remapped through the pass-3 shrink. A stale offset
        // would point past the end of the buffer and trigger an OOB write in
        // CodeGenerator::PreVisitBytecodes during tier-up.
        let mut pc: u32 = 0;
        let mut found: bool = false;
        while pc < length_optimized {
            let bc = GetBytecode(array_optimized, pc as i32);
            if bc == bytecode::kSkipUntilOneOfMasked {
                let kOnMatch2Off: i32 = 40;
                let on_match2 =
                    *(PrimitiveArrayBase_TrustedByteArray_4388::begin(array_optimized.op_arrow().op_arrow().op_arrow()
                        as *mut PrimitiveArrayBase_TrustedByteArray_4388)
                    .offset(pc as isize)
                    .offset(kOnMatch2Off as isize) as *mut u32);
                let _cmp = CmpLTImpl_u32_u32(on_match2, length_optimized);
                rt::check!(_cmp, V8_Fatal, c"on_match2 < length_optimized");
                rt::check!(
                    Bytecodes::IsValidJumpTarget(
                        *PrimitiveArrayBase_TrustedByteArray_4388::begin(
                            array_optimized.op_arrow().op_arrow().op_arrow()
                                as *mut PrimitiveArrayBase_TrustedByteArray_4388
                        )
                        .offset(on_match2 as isize)
                    ),
                    V8_Fatal,
                    c"regexp::Bytecodes::IsValidJumpTarget( array_optimized->begin()[on_match2])"
                );
                found = true;
            }
            pc = pc.wrapping_add(Bytecodes::Size_Bytecode(bc) as u32);
        }
        rt::check!(found, V8_Fatal, c"found");
    }
}

pub static RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test_test_info_() {
    *RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3613);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PeepholeOffsetAfterSequenceTrackedAcrossPasses".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2708,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2708,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2708,
            ),
            unique_ptr_3613::release({
                *t_4.p() = make_unique_849f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_PeepholeOffsetAfterSequenceTrackedAcrossPasses_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test),
    pub delete: unsafe fn(*mut RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test),
    pub SetUp: unsafe fn(*mut RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test),
    pub TearDown: unsafe fn(*mut RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test),
    pub TestBody: unsafe fn(*mut RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test),
    pub Setup: unsafe fn(
        *mut RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test_vtable {
        destroy: RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test::dtor,
        delete: |p0| unsafe {
            RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut f = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut f, &raw mut (*v8_flags.p()).regexp_tier_up, false);
        let _f = rt::guard(&raw mut f);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let re = Utils::OpenDirectHandle_RegExp_ptr(
            Local_RegExp::op_deref(
                &v8_TestWithIsolate::RunJS(
                    this as *mut v8_TestWithIsolate,
                    c"const r = /\\p{L}\\p{L}\\p{L}/u; r.exec('\\u200b'); r;".as_ptr(),
                )
                .As_RegExp(),
            ),
            false,
        );
        let data = JSRegExp::data(
            re.op_arrow().op_arrow().op_arrow(),
            IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
        );
        let re_data = TrustedCast_IrRegExpData_RegExpData_Tagged(data, SourceLocation::CurrentIfDebug());
        if IrRegExpData::has_bytecode(
            re_data.op_arrow(),
            RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test_TestBody_kIsNotLatin1,
        ) {
            let _cmp = CmpLTImpl_i32_i32(
                PrimitiveArrayBase_TrustedByteArray_4388::AllocatedSize(
                    IrRegExpData::bytecode(
                        re_data.op_arrow(),
                        RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test_TestBody_kIsNotLatin1,
                    )
                    .op_arrow() as *const PrimitiveArrayBase_TrustedByteArray_4388,
                ),
                RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test_TestBody_kMaxSize,
            );
            rt::check!(_cmp, V8_Fatal, c"re_data->bytecode(kIsNotLatin1)->AllocatedSize() < kMaxSize");
        } else if IrRegExpData::has_code(
            re_data.op_arrow(),
            RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test_TestBody_kIsNotLatin1,
        ) {
            let code = IrRegExpData::code(
                re_data.op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
                RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test_TestBody_kIsNotLatin1,
            );
            let _cmp = CmpLTImpl_i32_i32(
                HeapObject::Size(&raw const (*code.op_arrow()).base.base.base),
                RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test_TestBody_kMaxSize,
            );
            rt::check!(_cmp, V8_Fatal, c"code->Size() < kMaxSize");
            let _cmp = CmpEQImpl_CodeKind_CodeKind(Code::kind(code.op_arrow()), code_kind::REGEXP);
            rt::check!(_cmp, V8_Fatal, c"code->kind() == CodeKind::REGEXP");
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}

pub static RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test_test_info_() {
    *RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9ec5_89ec5);
        string::ctor_0(t_1.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnicodePropertyEscapeCodeSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2755,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2755,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2755,
            ),
            __Cr_unique_ptr_9ec5_89ec5::release({
                *t_4.p() = make_unique_ce6a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub const RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test_TestBody_kMaxSize: i32 = 200 * KB;

pub const RegExpTestWithContext_UnicodePropertyEscapeCodeSize_Test_TestBody_kIsNotLatin1: bool = false;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpExecData {
    pub isolate: *mut Isolate,
    pub regexp: Handle_JSRegExp,
    pub subject: Handle_String_,
}

impl RegExpExecData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            isolate: std::ptr::null_mut::<Isolate>(),
            regexp: Handle_JSRegExp::new(),
            subject: Handle_String_::new(),
        }
    }
}

pub unsafe fn RegExpExec(d: *const RegExpExecData) -> DirectHandle_Object {
    RegExp::Exec_Single(
        (*d).isolate,
        DirectHandle_JSRegExp::new_JSRegExp((*d).regexp),
        DirectHandle_String_::new_String_((*d).subject),
        0,
        DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info((*d).isolate)),
    )
    .ToHandleChecked()
}

pub unsafe fn ReenterRegExp(isolate: *mut crate::include::v8_isolate::Isolate, data: *mut rt::c_void) {
    let d = data as *mut RegExpExecData;
    let result = RegExpExec(d);
    rt::check!(IsNull(result.op_deref()), V8_Fatal, c"IsNull(*result)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_RegExpInterruptReentrantExecution_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_RegExpInterruptReentrantExecution_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContext_RegExpInterruptReentrantExecution_Test),
    pub delete: unsafe fn(*mut RegExpTestWithContext_RegExpInterruptReentrantExecution_Test),
    pub SetUp: unsafe fn(*mut RegExpTestWithContext_RegExpInterruptReentrantExecution_Test),
    pub TearDown: unsafe fn(*mut RegExpTestWithContext_RegExpInterruptReentrantExecution_Test),
    pub TestBody: unsafe fn(*mut RegExpTestWithContext_RegExpInterruptReentrantExecution_Test),
    pub Setup: unsafe fn(
        *mut RegExpTestWithContext_RegExpInterruptReentrantExecution_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTestWithContext_RegExpInterruptReentrantExecution_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContext_RegExpInterruptReentrantExecution_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTestWithContext_RegExpInterruptReentrantExecution_Test_vtable {
        destroy: RegExpTestWithContext_RegExpInterruptReentrantExecution_Test::dtor,
        delete: |p0| unsafe {
            RegExpTestWithContext_RegExpInterruptReentrantExecution_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTestWithContext_RegExpInterruptReentrantExecution_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTestWithContext_RegExpInterruptReentrantExecution_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTestWithContext_RegExpInterruptReentrantExecution_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::check!(!(*v8_flags.p()).jitless.to_bool(), V8_Fatal, c"!v8_flags.jitless");
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).regexp_tier_up, false);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut d = RegExpExecData::new();
        d.isolate = v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate) as *mut Isolate;
        d.regexp = Utils::OpenHandle_RegExp_ptr(
            Local_RegExp::op_deref(&MaybeLocal_RegExp::ToLocalChecked(&mut crate::include::v8_regexp::RegExp::New(
                TestWithContext::context(this as *const TestWithContext),
                v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"(a*)*x".as_ptr()),
                crate::include::v8_regexp::RegExp::kNone,
            ))),
            false,
        );
        d.subject = Utils::OpenHandle_String__ptr(
            Local_String_::op_deref(&v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"aaaa".as_ptr())),
            false,
        );
        crate::include::v8_isolate::Isolate::RequestInterrupt(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(ReenterRegExp),
            &raw mut d as *mut rt::c_void,
        );
        let result = RegExpExec(&raw const d);
        rt::check!(IsNull(result.op_deref()), V8_Fatal, c"IsNull(*result)");
    }
}

pub static RegExpTestWithContext_RegExpInterruptReentrantExecution_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegExpTestWithContext_RegExpInterruptReentrantExecution_Test_test_info_() {
    *RegExpTestWithContext_RegExpInterruptReentrantExecution_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8048);
        string::ctor_0(t_1.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegExpInterruptReentrantExecution".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2805,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2805,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2805,
            ),
            unique_ptr_8048::release({
                *t_4.p() = make_unique_f4bb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContext_RegExpInterruptReentrantExecution_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_QuickCheckDeterminesPerfectly_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_QuickCheckDeterminesPerfectly_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTest_QuickCheckDeterminesPerfectly_Test),
    pub delete: unsafe fn(*mut RegExpTest_QuickCheckDeterminesPerfectly_Test),
    pub SetUp: unsafe fn(*mut RegExpTest_QuickCheckDeterminesPerfectly_Test),
    pub TearDown: unsafe fn(*mut RegExpTest_QuickCheckDeterminesPerfectly_Test),
    pub TestBody: unsafe fn(*mut RegExpTest_QuickCheckDeterminesPerfectly_Test),
    pub Setup: unsafe fn(*mut RegExpTest_QuickCheckDeterminesPerfectly_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTest_QuickCheckDeterminesPerfectly_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTest_QuickCheckDeterminesPerfectly_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTest_QuickCheckDeterminesPerfectly_Test_vtable {
        destroy: RegExpTest_QuickCheckDeterminesPerfectly_Test::dtor,
        delete: |p0| unsafe {
            RegExpTest_QuickCheckDeterminesPerfectly_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTest_QuickCheckDeterminesPerfectly_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTest_QuickCheckDeterminesPerfectly_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTest_QuickCheckDeterminesPerfectly_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        // Create an EndNode to serve as the successor.
        let mut accept = Zone::New_EndNode_Action_Flags_Zone_ptr(
            &raw mut zone,
            &mut EndNode::ACCEPT,
            &mut Flags::new(),
            &mut &raw mut zone,
        );
        let check_determines_perfectly = RegExpTest_QuickCheckDeterminesPerfectly_Test_TestBody_Lambda {
            zone: &raw mut zone,
            accept: &raw mut accept,
            this_: this,
        };
        // 1. Singleton range 'a' (always perfect)
        let ranges = Zone::New_d63c(&raw mut zone, &mut 1, &mut &raw mut zone);
        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(b'a' as u32), &raw mut zone);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    RegExpTest_QuickCheckDeterminesPerfectly_Test_TestBody_Lambda::call(
                        &raw const check_determines_perfectly,
                        ranges,
                        true,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size_: 46,
                        },
                        2848,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"check_determines_perfectly(ranges, true)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // 2. Disjoint ranges containing 'a' and 'A' (perfect, differing in 1 bit:
        // 0x20)
        let ranges = Zone::New_d63c(&raw mut zone, &mut 2, &mut &raw mut zone);
        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(b'a' as u32), &raw mut zone);
        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(b'A' as u32), &raw mut zone);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    RegExpTest_QuickCheckDeterminesPerfectly_Test_TestBody_Lambda::call(
                        &raw const check_determines_perfectly,
                        ranges,
                        true,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size_: 46,
                        },
                        2858,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"check_determines_perfectly(ranges, true)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        // 3. Disjoint ranges 'a', 'A', 'b', 'B' (not perfect, zero bits = 3 (0x20,
        // 0x02, 0x01), combinations = 8, total = 4)
        let ranges = Zone::New_d63c(&raw mut zone, &mut 4, &mut &raw mut zone);
        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(b'a' as u32), &raw mut zone);
        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(b'A' as u32), &raw mut zone);
        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(b'b' as u32), &raw mut zone);
        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(b'B' as u32), &raw mut zone);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    RegExpTest_QuickCheckDeterminesPerfectly_Test_TestBody_Lambda::call(
                        &raw const check_determines_perfectly,
                        ranges,
                        true,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size_: 46,
                        },
                        2870,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"check_determines_perfectly(ranges, true)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        // 4. Non-canonical ranges that overlap but can be canonicalized into a
        // perfect check. E.g., 'a' and 'a' (redundant), or overlapping ranges like
        // [0, 2] and [1, 3] which canonicalize to [0, 3] (perfect, zero bits = 2)
        let ranges = Zone::New_d63c(&raw mut zone, &mut 2, &mut &raw mut zone);
        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Range(0, 2), &raw mut zone);
        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Range(1, 3), &raw mut zone);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    RegExpTest_QuickCheckDeterminesPerfectly_Test_TestBody_Lambda::call(
                        &raw const check_determines_perfectly,
                        ranges,
                        true,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size_: 46,
                        },
                        2884,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"check_determines_perfectly(ranges, true)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        // 5. Perfect single range [\x60-\x63] (diff = 3, contiguous block of trailing
        // 1s, starts at boundary)
        let ranges = Zone::New_d63c(&raw mut zone, &mut 1, &mut &raw mut zone);
        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Range(0x60, 0x63), &raw mut zone);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    RegExpTest_QuickCheckDeterminesPerfectly_Test_TestBody_Lambda::call(
                        &raw const check_determines_perfectly,
                        ranges,
                        true,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size_: 46,
                        },
                        2893,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"check_determines_perfectly(ranges, true)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        // 6. Imperfect single range [\x61-\x62] (diff = 3, starts at incorrect
        // boundary, e.g. not aligned with block of 4)
        let ranges = Zone::New_d63c(&raw mut zone, &mut 1, &mut &raw mut zone);
        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Range(0x61, 0x62), &raw mut zone);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    RegExpTest_QuickCheckDeterminesPerfectly_Test_TestBody_Lambda::call(
                        &raw const check_determines_perfectly,
                        ranges,
                        true,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size_: 46,
                        },
                        2902,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"check_determines_perfectly(ranges, true)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        // 7. Imperfect single range [\x60-\x62] (diff = 2, non-contiguous block of
        // trailing 1s, i.e. bit 0 is fixed)
        let ranges = Zone::New_d63c(&raw mut zone, &mut 1, &mut &raw mut zone);
        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Range(0x60, 0x62), &raw mut zone);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    RegExpTest_QuickCheckDeterminesPerfectly_Test_TestBody_Lambda::call(
                        &raw const check_determines_perfectly,
                        ranges,
                        true,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            __size_: 46,
                        },
                        2911,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"check_determines_perfectly(ranges, true)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
    }
}

pub static RegExpTest_QuickCheckDeterminesPerfectly_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTest_QuickCheckDeterminesPerfectly_Test_test_info_() {
    *RegExpTest_QuickCheckDeterminesPerfectly_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0b20);
        string::ctor_0(t_1.p(), c"RegExpTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"QuickCheckDeterminesPerfectly".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2824,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2824,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                2824,
            ),
            unique_ptr_0b20::release({
                *t_4.p() = make_unique_f7c0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTest_QuickCheckDeterminesPerfectly_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_QuickCheckDeterminesPerfectly_Test_TestBody_Lambda {
    pub zone: *mut Zone,
    pub accept: *mut *mut EndNode,
    pub this_: *mut RegExpTest_QuickCheckDeterminesPerfectly_Test,
}

impl RegExpTest_QuickCheckDeterminesPerfectly_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ranges: *mut ZoneList_CharacterRange, is_one_byte: bool) -> bool {
        let node =
            TextNode::CreateForCharacterRanges((*this).zone, ranges, false, *(*this).accept as *mut Node, Flags::new());
        rt::large!(compiler, Compiler);
        Compiler::ctor(
            compiler,
            v8_TestWithIsolate::i_isolate((*this).this_ as *const v8_TestWithIsolate),
            (*this).zone,
            0,
            Flags::new(),
            is_one_byte,
        );
        let mut details = rt::room!(QuickCheckDetails);
        QuickCheckDetails::ctor(&raw mut details, 1);
        TextNode::GetQuickCheckDetails(node, &raw mut details, compiler, 0, false, Node::kRecursionBudget);
        (*QuickCheckDetails::positions(&raw mut details, 0)).determines_perfectly
    }
}

pub static kOneByteSubjectString: rt::Const<[i8; 36]> =
    rt::Const::new(rt::chars(b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"));

pub static kTwoByteSubjectString: rt::Const<[u16; 36]> = rt::Const::new([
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

pub const kSubjectStringLength: i32 = (size_of::<[i8; 36]>() - 1) as i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteVectorResource {
    pub base: String__ExternalOneByteStringResource,
    pub data_: Vector_const_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteVectorResource_vtable {
    pub destroy: unsafe fn(*mut OneByteVectorResource),
    pub delete: unsafe fn(*mut OneByteVectorResource),
    pub IsCacheable: unsafe fn(*const OneByteVectorResource) -> bool,
    pub Unaccount: unsafe fn(*mut OneByteVectorResource, *mut crate::include::v8_isolate::Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const OneByteVectorResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const OneByteVectorResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut OneByteVectorResource),
    pub Lock: unsafe fn(*const OneByteVectorResource),
    pub Unlock: unsafe fn(*const OneByteVectorResource),
    pub data: unsafe fn(*const OneByteVectorResource) -> *const i8,
    pub length: unsafe fn(*const OneByteVectorResource) -> usize,
}

pub static OneByteVectorResource_VTABLE: rt::Const<(rt::VTable<OneByteVectorResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OneByteVectorResource_vtable {
            destroy: OneByteVectorResource::dtor,
            delete: |p0| unsafe {
                OneByteVectorResource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: |p0| unsafe {
                String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
            },
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: OneByteVectorResource::Dispose,
            Lock: |p0| unsafe {
                String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase)
            },
            Unlock: |p0| unsafe {
                String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
            },
            data: OneByteVectorResource::data,
            length: OneByteVectorResource::length,
        },
    },));

impl OneByteVectorResource {
    #[inline]
    pub unsafe fn new(vector: Vector_const_i8) -> Self {
        let mut this = Self { base: String__ExternalOneByteStringResource::new(), data_: vector };
        this.base.base.vptr = &raw const OneByteVectorResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).data_.length() as usize }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data_.begin() }

    #[inline]
    pub unsafe fn Dispose(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UC16VectorResource {
    pub base: String__ExternalStringResource,
    pub data_: Vector_const_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UC16VectorResource_vtable {
    pub destroy: unsafe fn(*mut UC16VectorResource),
    pub delete: unsafe fn(*mut UC16VectorResource),
    pub IsCacheable: unsafe fn(*const UC16VectorResource) -> bool,
    pub Unaccount: unsafe fn(*mut UC16VectorResource, *mut crate::include::v8_isolate::Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const UC16VectorResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const UC16VectorResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut UC16VectorResource),
    pub Lock: unsafe fn(*const UC16VectorResource),
    pub Unlock: unsafe fn(*const UC16VectorResource),
    pub data: unsafe fn(*const UC16VectorResource) -> *const u16,
    pub length: unsafe fn(*const UC16VectorResource) -> usize,
}

pub static UC16VectorResource_VTABLE: rt::Const<(rt::VTable<UC16VectorResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UC16VectorResource_vtable {
            destroy: UC16VectorResource::dtor,
            delete: |p0| unsafe {
                UC16VectorResource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: |p0| unsafe {
                String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
            },
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: UC16VectorResource::Dispose,
            Lock: |p0| unsafe {
                String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase)
            },
            Unlock: |p0| unsafe {
                String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
            },
            data: UC16VectorResource::data,
            length: UC16VectorResource::length,
        },
    },));

impl UC16VectorResource {
    #[inline]
    pub unsafe fn new(vector: Vector_const_u16) -> Self {
        let mut this = Self { base: String__ExternalStringResource::new(), data_: vector };
        this.base.base.vptr = &raw const UC16VectorResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalStringResource::dtor(this as *mut String__ExternalStringResource);
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).data_.length() as usize }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (*this).data_.begin() }

    #[inline]
    pub unsafe fn Dispose(this: *mut Self) {}
}

pub static one_byte_string_resource: rt::Global<OneByteVectorResource> = rt::Global::zeroed();

pub unsafe fn start_one_byte_string_resource() {
    *one_byte_string_resource.p() = OneByteVectorResource::new(Vector_const_i8::new(
        &raw const (*kOneByteSubjectString.p())[0],
        kSubjectStringLength as usize,
    ));
}

pub static two_byte_string_resource: rt::Global<UC16VectorResource> = rt::Global::zeroed();

pub unsafe fn start_two_byte_string_resource() {
    *two_byte_string_resource.p() = UC16VectorResource::new(Vector_const_u16::new_u16_ptr(
        &raw const (*kTwoByteSubjectString.p())[0],
        kSubjectStringLength as usize,
    ));
}

// A regexp variant is compiled either to native code (the single-tier or
// tiered-up pipeline) or to bytecode (--regexp-interpret-all, or before
// tier-up in the two-tier pipeline). The transition test only cares whether a
// variant of the given encoding exists, so accept either form.
pub unsafe fn HasCompiledLatin1Variant(data: Tagged_IrRegExpData) -> bool {
    IrRegExpData::has_latin1_code(data.op_arrow()) || IrRegExpData::has_latin1_bytecode(data.op_arrow())
}

pub unsafe fn HasCompiledUc16Variant(data: Tagged_IrRegExpData) -> bool {
    IrRegExpData::has_uc16_code(data.op_arrow()) || IrRegExpData::has_uc16_bytecode(data.op_arrow())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptTest {
    // Interrupt tests rely on quirks of the backtracking engine to trigger
    // pattern execution long enough s.t. we can reliably trigger an interrupt
    // while the regexp code is still executing.
    pub fallback_flag_: FlagScope_bool,
    pub i_thread: InterruptTest_InterruptThread,
    pub isolate_: *mut crate::include::v8_isolate::Isolate,
    pub context_: Global_Context,
    pub sem_: Semaphore,
    pub subject_string_handle_: Persistent_String_,
    pub regexp_handle_: Persistent_RegExp,
    pub ran_test_body_: atomic_bool,
    pub ran_to_completion_: atomic_bool,
}

impl rt::Destroy for InterruptTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterruptTest) { InterruptTest::dtor(this) }
}

impl InterruptTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Persistent_RegExp::dtor(&raw mut (*this).regexp_handle_);
        Persistent_String_::dtor(&raw mut (*this).subject_string_handle_);
        Semaphore::dtor(&raw mut (*this).sem_);
        Global_Context::dtor(&raw mut (*this).context_);
        InterruptTest_InterruptThread::dtor(&raw mut (*this).i_thread);
        FlagScope_bool::dtor(&raw mut (*this).fallback_flag_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut crate::include::v8_isolate::Isolate, context: Local_Context) {
        FlagScope_bool::ctor(
            &raw mut (*this).fallback_flag_,
            &raw mut (*v8_flags.p()).enable_experimental_regexp_engine_on_excessive_backtracks,
            false,
        );
        InterruptTest_InterruptThread::ctor(&raw mut (*this).i_thread, this);
        (*this).isolate_ = isolate;
        (*this).context_ = Global_Context::new_Context(isolate, context);
        Semaphore::ctor(&raw mut (*this).sem_, 0);
        (*this).subject_string_handle_ = Persistent_String_::new();
        (*this).regexp_handle_ = Persistent_RegExp::new();
        (*this).ran_test_body_ = atomic_bool::new_bool(false);
        (*this).ran_to_completion_ = atomic_bool::new_bool(false);
    }

    #[inline]
    pub unsafe fn RunTest(
        this: *mut Self,
        test_body_fn: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *mut rt::c_void)>,
    ) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        let re = MaybeLocal_RegExp::ToLocalChecked(&mut crate::include::v8_regexp::RegExp::New(
            PersistentBase_Context::Get(&raw const (*this).context_.base, (*this).isolate_),
            crate::include::v8_primitive::String_::NewFromUtf8Literal_10(
                (*this).isolate_,
                c"((a*)*)*b".as_ptr() as *const [i8; 10],
                new_string_type::kNormal,
            ),
            crate::include::v8_regexp::RegExp::kNone,
        ));
        PersistentBase_RegExp::Reset_RegExp(&raw mut (*this).regexp_handle_.base, (*this).isolate_, &raw const re);
        InterruptTest_InterruptThread::SetTestBody(&raw mut (*this).i_thread, test_body_fn);
        rt::check!(Thread::Start(&raw mut (*this).i_thread.base), V8_Fatal, c"i_thread.Start()");
        Self::TestBody(this);
        Thread::Join(&raw mut (*this).i_thread.base);
    }

    #[inline]
    pub unsafe fn InvokeMajorGC(isolate: *mut crate::include::v8_isolate::Isolate, data: *mut rt::c_void) {
        let i_isolate = isolate as *mut Isolate;
        InvokeAtomicMajorGC(i_isolate);
    }

    #[inline]
    pub unsafe fn MakeSubjectOneByteExternal(isolate: *mut crate::include::v8_isolate::Isolate, data: *mut rt::c_void) {
        let instance = data as *mut Self;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let string =
            Local_String_::New_PersistentBase_String__ref(isolate, &raw const (*instance).subject_string_handle_.base);
        rt::check!(
            !crate::include::v8_primitive::String_::CanMakeExternal(
                Local_String_::op_arrow(&raw const string),
                crate::include::v8_primitive::String_::ONE_BYTE_ENCODING
            ),
            V8_Fatal,
            c"!string->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
        rt::check!(
            !crate::include::v8_primitive::String_::MakeExternal_Isolate_ptr_ExternalOneByteStringResource_ptr(
                Local_String_::op_arrow(&raw const string),
                isolate,
                one_byte_string_resource.p() as *mut String__ExternalOneByteStringResource
            ),
            V8_Fatal,
            c"!string->MakeExternal(isolate, &one_byte_string_resource)"
        );
        let _pause_interrupt = rt::scoped(Isolate_PauseApiInterruptScopeForTesting::new(Self::i_isolate(instance)));
        rt::check!(
            crate::include::v8_primitive::String_::CanMakeExternal(
                Local_String_::op_arrow(&raw const string),
                crate::include::v8_primitive::String_::ONE_BYTE_ENCODING
            ),
            V8_Fatal,
            c"string->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
        rt::check!(
            crate::include::v8_primitive::String_::MakeExternal_Isolate_ptr_ExternalOneByteStringResource_ptr(
                Local_String_::op_arrow(&raw const string),
                isolate,
                one_byte_string_resource.p() as *mut String__ExternalOneByteStringResource
            ),
            V8_Fatal,
            c"string->MakeExternal(isolate, &one_byte_string_resource)"
        );
    }

    #[inline]
    pub unsafe fn MakeSubjectTwoByteExternal(isolate: *mut crate::include::v8_isolate::Isolate, data: *mut rt::c_void) {
        let instance = data as *mut Self;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let string =
            Local_String_::New_PersistentBase_String__ref(isolate, &raw const (*instance).subject_string_handle_.base);
        rt::check!(
            !crate::include::v8_primitive::String_::CanMakeExternal(
                Local_String_::op_arrow(&raw const string),
                crate::include::v8_primitive::String_::TWO_BYTE_ENCODING
            ),
            V8_Fatal,
            c"!string->CanMakeExternal(v8::String::Encoding::TWO_BYTE_ENCODING)"
        );
        rt::check!(
            !crate::include::v8_primitive::String_::MakeExternal_Isolate_ptr_ExternalStringResource_ptr(
                Local_String_::op_arrow(&raw const string),
                isolate,
                two_byte_string_resource.p() as *mut String__ExternalStringResource
            ),
            V8_Fatal,
            c"!string->MakeExternal(isolate, &two_byte_string_resource)"
        );
        let _pause_interrupt = rt::scoped(Isolate_PauseApiInterruptScopeForTesting::new(Self::i_isolate(instance)));
        rt::check!(
            crate::include::v8_primitive::String_::CanMakeExternal(
                Local_String_::op_arrow(&raw const string),
                crate::include::v8_primitive::String_::TWO_BYTE_ENCODING
            ),
            V8_Fatal,
            c"string->CanMakeExternal(v8::String::Encoding::TWO_BYTE_ENCODING)"
        );
        rt::check!(
            crate::include::v8_primitive::String_::MakeExternal_Isolate_ptr_ExternalStringResource_ptr(
                Local_String_::op_arrow(&raw const string),
                isolate,
                two_byte_string_resource.p() as *mut String__ExternalStringResource
            ),
            V8_Fatal,
            c"string->MakeExternal(isolate, &two_byte_string_resource)"
        );
    }

    #[inline]
    pub unsafe fn TwoByteSubjectToOneByte(isolate: *mut crate::include::v8_isolate::Isolate, data: *mut rt::c_void) {
        let instance = data as *mut Self;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let i_isolate = isolate as *mut Isolate;
        let re = PersistentBase_RegExp::Get(&raw const (*instance).regexp_handle_.base, isolate);
        let regexp = Utils::OpenDirectHandle_RegExp_ptr(Local_RegExp::op_deref(&raw const re), false);
        // We executed on a two-byte subject so far, so we expect only a two-byte
        // variant to be present.
        let re_data = CheckedCast_IrRegExpData_RegExpData_Tagged(
            JSRegExp::data(regexp.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(i_isolate)),
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(!HasCompiledLatin1Variant(re_data), V8_Fatal, c"!HasCompiledLatin1Variant(re_data)");
        rt::check!(HasCompiledUc16Variant(re_data), V8_Fatal, c"HasCompiledUc16Variant(re_data)");
        // Transition the subject string to one-byte by internalizing it.
        // It already contains only one-byte characters.
        let string = Self::GetSubjectString(instance);
        rt::check!(
            !crate::include::v8_primitive::String_::IsOneByte(Local_String_::op_arrow(&raw const string)),
            V8_Fatal,
            c"!string->IsOneByte()"
        );
        rt::check!(
            crate::include::v8_primitive::String_::ContainsOnlyOneByte(Local_String_::op_arrow(&raw const string)),
            V8_Fatal,
            c"string->ContainsOnlyOneByte()"
        );
        // MakeThin is skipped during API interrupts, leaving the subject two-byte.
        crate::include::v8_primitive::String_::InternalizeString(Local_String_::op_arrow(&raw const string), isolate);
        rt::check!(
            !crate::include::v8_primitive::String_::IsOneByte(Local_String_::op_arrow(&raw const string)),
            V8_Fatal,
            c"!string->IsOneByte()"
        );
        // Simulate a ThinString transition to keep testing irregexp's encoding
        // change recovery path.
        {
            let _pause_interrupt = rt::scoped(Isolate_PauseApiInterruptScopeForTesting::new(i_isolate));
            crate::include::v8_primitive::String_::InternalizeString(
                Local_String_::op_arrow(&raw const string),
                isolate,
            );
        }
        rt::check!(
            crate::include::v8_primitive::String_::IsOneByte(Local_String_::op_arrow(&raw const string)),
            V8_Fatal,
            c"string->IsOneByte()"
        );
    }

    #[inline]
    pub unsafe fn IterateStack(isolate: *mut crate::include::v8_isolate::Isolate, data: *mut rt::c_void) {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let i_isolate = isolate as *mut Isolate;
        let mut state = rt::room!(RegisterState);
        RegisterState::ctor(&raw mut state);
        let _state = rt::guard(&raw mut state);
        state.pc = std::ptr::null_mut::<rt::c_void>();
        state.fp = &raw mut state as *mut rt::c_void;
        state.sp = &raw mut state as *mut rt::c_void;
        rt::large!(it, StackFrameIteratorForProfilerForTesting);
        StackFrameIteratorForProfilerForTesting::ctor(
            it,
            i_isolate,
            state.pc as usize,
            state.fp as usize,
            state.sp as usize,
            state.lr as usize,
            Isolate::js_entry_sp(i_isolate),
        );
        while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            StackFrameIteratorForProfilerForTesting::Advance(it);
        }
    }

    #[inline]
    pub unsafe fn SetOneByteSubjectString(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        let i_isolate = Self::i_isolate(this);
        // The string must be in old space to support externalization.
        let i_one_byte_string = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(i_isolate) as *mut FactoryBase_Factory,
            &raw const (*kOneByteSubjectString.p())[0],
            allocation_type::kOld,
        ));
        Self::SetSubjectString(this, Utils::ToLocal_DirectHandle_String_(i_one_byte_string));
    }

    #[inline]
    pub unsafe fn SetTwoByteSubjectString(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        let i_isolate = Self::i_isolate(this);
        // The string must be in old space to support externalization.
        let i_two_byte_string = DirectHandle_String_::new_String_(
            Factory::NewStringFromTwoByte(
                Isolate::factory(i_isolate),
                Vector_const_u16::new_u16_ptr(
                    &raw const (*kTwoByteSubjectString.p())[0],
                    kSubjectStringLength as usize,
                ),
                allocation_type::kOld,
            )
            .ToHandleChecked(),
        );
        Self::SetSubjectString(this, Utils::ToLocal_DirectHandle_String_(i_two_byte_string));
    }

    #[inline]
    pub unsafe fn SetSubjectString(this: *mut Self, subject: Local_String_) {
        let context = PersistentBase_Context::Get(&raw const (*this).context_.base, (*this).isolate_);
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
            context,
            Local_Value::new_String_(crate::include::v8_primitive::String_::NewFromUtf8Literal_15(
                (*this).isolate_,
                c"subject_string".as_ptr() as *const [i8; 15],
                new_string_type::kNormal,
            )),
            Local_Value::new_String_(subject),
        ));
        PersistentBase_String_::Reset_String_(
            &raw mut (*this).subject_string_handle_.base,
            (*this).isolate_,
            &raw const subject,
        );
    }

    #[inline]
    pub unsafe fn GetSubjectString(this: *const Self) -> Local_String_ {
        PersistentBase_String_::Get(&raw const (*this).subject_string_handle_.base, (*this).isolate_)
    }

    #[inline]
    pub unsafe fn GetRegExp(this: *const Self) -> Local_RegExp {
        PersistentBase_RegExp::Get(&raw const (*this).regexp_handle_.base, (*this).isolate_)
    }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ as *mut Isolate }

    #[inline]
    pub unsafe fn SignalSemaphore(isolate: *mut crate::include::v8_isolate::Isolate, data: *mut rt::c_void) {
        Semaphore::Signal(&raw mut (*(data as *mut Self)).sem_);
    }

    #[inline]
    pub unsafe fn TestBody(this: *mut Self) {
        rt::check!(
            !__atomic_base_bool_0::load(&raw const (*this).ran_test_body_.base, memory_order_seq_cst),
            V8_Fatal,
            c"!ran_test_body_.load()"
        );
        rt::check!(
            !__atomic_base_bool_0::load(&raw const (*this).ran_to_completion_.base, memory_order_seq_cst),
            V8_Fatal,
            c"!ran_to_completion_.load()"
        );
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, (*this).isolate_);
        let _try_catch = rt::guard(&raw mut try_catch);
        crate::include::v8_isolate::Isolate::RequestInterrupt(
            (*this).isolate_,
            Some(Self::SignalSemaphore),
            this as *mut rt::c_void,
        );
        let result = crate::include::v8_regexp::RegExp::ExecV2(
            Local_RegExp::op_arrow(&PersistentBase_RegExp::Get(
                &raw const (*this).regexp_handle_.base,
                (*this).isolate_,
            )),
            PersistentBase_Context::Get(&raw const (*this).context_.base, (*this).isolate_),
            PersistentBase_String_::Get(&raw const (*this).subject_string_handle_.base, (*this).isolate_),
        );
        rt::check!(result.IsEmpty(), V8_Fatal, c"result.IsEmpty()");
        rt::check!(TryCatch::HasTerminated(&raw const try_catch), V8_Fatal, c"try_catch.HasTerminated()");
        rt::check!(
            __atomic_base_bool_0::load(&raw const (*this).ran_test_body_.base, memory_order_seq_cst),
            V8_Fatal,
            c"ran_test_body_.load()"
        );
        rt::check!(
            __atomic_base_bool_0::load(&raw const (*this).ran_to_completion_.base, memory_order_seq_cst),
            V8_Fatal,
            c"ran_to_completion_.load()"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptTest_InterruptThread {
    pub base: Thread,
    pub test_body_fn_: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *mut rt::c_void)>,
    pub test_: *mut InterruptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptTest_InterruptThread_vtable {
    pub destroy: unsafe fn(*mut InterruptTest_InterruptThread),
    pub delete: unsafe fn(*mut InterruptTest_InterruptThread),
    pub Run: unsafe fn(*mut InterruptTest_InterruptThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut InterruptTest_InterruptThread),
    pub Dispatch: unsafe fn(*mut InterruptTest_InterruptThread),
}

pub static InterruptTest_InterruptThread_VTABLE: rt::Const<(rt::VTable<InterruptTest_InterruptThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InterruptTest_InterruptThread_vtable {
            destroy: InterruptTest_InterruptThread::dtor,
            delete: |p0| unsafe {
                InterruptTest_InterruptThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: InterruptTest_InterruptThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl InterruptTest_InterruptThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, test: *mut InterruptTest) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"InterruptTest".as_ptr(), 0));
        (*this).base.vptr = &raw const InterruptTest_InterruptThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_ = test;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::check!(!(*this).test_body_fn_.is_none(), V8_Fatal, c"(test_body_fn_) != nullptr");
        // Wait for JS execution to start.
        Semaphore::Wait(&raw mut (*(*this).test_).sem_);
        // Sleep for a bit to allow irregexp execution to start up, then run the
        // test body.
        OS::Sleep(TimeDelta::FromMilliseconds(50));
        crate::include::v8_isolate::Isolate::RequestInterrupt(
            (*(*this).test_).isolate_,
            Some(Self::RunTestBody),
            (*this).test_ as *mut rt::c_void,
        );
        crate::include::v8_isolate::Isolate::RequestInterrupt(
            (*(*this).test_).isolate_,
            Some(InterruptTest::SignalSemaphore),
            (*this).test_ as *mut rt::c_void,
        );
        // Wait for the scheduled interrupt to signal.
        Semaphore::Wait(&raw mut (*(*this).test_).sem_);
        // Sleep again to resume irregexp execution, then terminate.
        OS::Sleep(TimeDelta::FromMilliseconds(50));
        __atomic_base_bool_0::store(&raw mut (*(*this).test_).ran_to_completion_.base, true, memory_order_seq_cst);
        crate::include::v8_isolate::Isolate::TerminateExecution((*(*this).test_).isolate_);
    }

    #[inline]
    pub unsafe fn RunTestBody(isolate: *mut crate::include::v8_isolate::Isolate, data: *mut rt::c_void) {
        let instance = data as *mut InterruptTest;
        rt::known((*instance).i_thread.test_body_fn_)(isolate, data);
        __atomic_base_bool_0::store(&raw mut (*instance).ran_test_body_.base, true, memory_order_seq_cst);
    }

    #[inline]
    pub unsafe fn SetTestBody(
        this: *mut Self,
        callback: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *mut rt::c_void)>,
    ) {
        (*this).test_body_fn_ = callback;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_InterruptAndInvokeMajorGC_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_InterruptAndInvokeMajorGC_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContext_InterruptAndInvokeMajorGC_Test),
    pub delete: unsafe fn(*mut RegExpTestWithContext_InterruptAndInvokeMajorGC_Test),
    pub SetUp: unsafe fn(*mut RegExpTestWithContext_InterruptAndInvokeMajorGC_Test),
    pub TearDown: unsafe fn(*mut RegExpTestWithContext_InterruptAndInvokeMajorGC_Test),
    pub TestBody: unsafe fn(*mut RegExpTestWithContext_InterruptAndInvokeMajorGC_Test),
    pub Setup:
        unsafe fn(*mut RegExpTestWithContext_InterruptAndInvokeMajorGC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTestWithContext_InterruptAndInvokeMajorGC_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContext_InterruptAndInvokeMajorGC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTestWithContext_InterruptAndInvokeMajorGC_Test_vtable {
        destroy: RegExpTestWithContext_InterruptAndInvokeMajorGC_Test::dtor,
        delete: |p0| unsafe {
            RegExpTestWithContext_InterruptAndInvokeMajorGC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTestWithContext_InterruptAndInvokeMajorGC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTestWithContext_InterruptAndInvokeMajorGC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTestWithContext_InterruptAndInvokeMajorGC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Move all movable objects on GC.
        let mut compact_flag = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut compact_flag, &raw mut (*v8_flags.p()).compact_on_every_full_gc, true);
        let _compact_flag = rt::guard(&raw mut compact_flag);
        rt::large!(test, InterruptTest);
        InterruptTest::ctor(
            test,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            TestWithContext::context(this as *const TestWithContext),
        );
        let _test = rt::guard(test);
        InterruptTest::SetOneByteSubjectString(test);
        InterruptTest::RunTest(test, Some(InterruptTest::InvokeMajorGC));
    }
}

pub static RegExpTestWithContext_InterruptAndInvokeMajorGC_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegExpTestWithContext_InterruptAndInvokeMajorGC_Test_test_info_() {
    *RegExpTestWithContext_InterruptAndInvokeMajorGC_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8148);
        string::ctor_0(t_1.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InterruptAndInvokeMajorGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    3283,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3283,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3283,
            ),
            unique_ptr_8148::release({
                *t_4.p() = make_unique_da7e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContext_InterruptAndInvokeMajorGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test),
    pub delete: unsafe fn(*mut RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test),
    pub SetUp: unsafe fn(*mut RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test),
    pub TearDown: unsafe fn(*mut RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test),
    pub TestBody: unsafe fn(*mut RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test),
    pub Setup: unsafe fn(
        *mut RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test_vtable {
        destroy: RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test::dtor,
        delete: |p0| unsafe {
            RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, InterruptTest);
        InterruptTest::ctor(
            test,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            TestWithContext::context(this as *const TestWithContext),
        );
        let _test = rt::guard(test);
        InterruptTest::SetOneByteSubjectString(test);
        InterruptTest::RunTest(test, Some(InterruptTest::MakeSubjectOneByteExternal));
    }
}

pub static RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test_test_info_() {
    *RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_43b3);
        string::ctor_0(t_1.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InterruptAndMakeSubjectOneByteExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    3291,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3291,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3291,
            ),
            unique_ptr_43b3::release({
                *t_4.p() = make_unique_0d28();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContext_InterruptAndMakeSubjectOneByteExternal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test),
    pub delete: unsafe fn(*mut RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test),
    pub SetUp: unsafe fn(*mut RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test),
    pub TearDown: unsafe fn(*mut RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test),
    pub TestBody: unsafe fn(*mut RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test),
    pub Setup: unsafe fn(
        *mut RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test_vtable {
        destroy: RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test::dtor,
        delete: |p0| unsafe {
            RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, InterruptTest);
        InterruptTest::ctor(
            test,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            TestWithContext::context(this as *const TestWithContext),
        );
        let _test = rt::guard(test);
        InterruptTest::SetTwoByteSubjectString(test);
        InterruptTest::RunTest(test, Some(InterruptTest::MakeSubjectTwoByteExternal));
    }
}

pub static RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test_test_info_() {
    *RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d367);
        string::ctor_0(t_1.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InterruptAndMakeSubjectTwoByteExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    3297,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3297,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3297,
            ),
            unique_ptr_d367::release({
                *t_4.p() = make_unique_78c4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContext_InterruptAndMakeSubjectTwoByteExternal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_InterruptAndIterateStack_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_InterruptAndIterateStack_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContext_InterruptAndIterateStack_Test),
    pub delete: unsafe fn(*mut RegExpTestWithContext_InterruptAndIterateStack_Test),
    pub SetUp: unsafe fn(*mut RegExpTestWithContext_InterruptAndIterateStack_Test),
    pub TearDown: unsafe fn(*mut RegExpTestWithContext_InterruptAndIterateStack_Test),
    pub TestBody: unsafe fn(*mut RegExpTestWithContext_InterruptAndIterateStack_Test),
    pub Setup:
        unsafe fn(*mut RegExpTestWithContext_InterruptAndIterateStack_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTestWithContext_InterruptAndIterateStack_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContext_InterruptAndIterateStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTestWithContext_InterruptAndIterateStack_Test_vtable {
        destroy: RegExpTestWithContext_InterruptAndIterateStack_Test::dtor,
        delete: |p0| unsafe {
            RegExpTestWithContext_InterruptAndIterateStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTestWithContext_InterruptAndIterateStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTestWithContext_InterruptAndIterateStack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTestWithContext_InterruptAndIterateStack_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut tier_up_flag = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut tier_up_flag, &raw mut (*v8_flags.p()).regexp_tier_up, false);
        let _tier_up_flag = rt::guard(&raw mut tier_up_flag);
        rt::large!(test, InterruptTest);
        InterruptTest::ctor(
            test,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            TestWithContext::context(this as *const TestWithContext),
        );
        let _test = rt::guard(test);
        InterruptTest::SetOneByteSubjectString(test);
        InterruptTest::RunTest(test, Some(InterruptTest::IterateStack));
    }
}

pub static RegExpTestWithContext_InterruptAndIterateStack_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegExpTestWithContext_InterruptAndIterateStack_Test_test_info_() {
    *RegExpTestWithContext_InterruptAndIterateStack_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_64d9_964d9);
        string::ctor_0(t_1.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InterruptAndIterateStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    3303,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3303,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3303,
            ),
            __Cr_unique_ptr_64d9_964d9::release({
                *t_4.p() = __Cr_make_unique_062f_712_9062f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContext_InterruptAndIterateStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test_vtable {
    pub destroy: unsafe fn(*mut RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test),
    pub delete: unsafe fn(*mut RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test),
    pub SetUp: unsafe fn(*mut RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test),
    pub TearDown: unsafe fn(*mut RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test),
    pub TestBody: unsafe fn(*mut RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test),
    pub Setup: unsafe fn(
        *mut RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test_VTABLE: rt::Const<(
    rt::VTable<RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test_vtable {
        destroy: RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test::dtor,
        delete: |p0| unsafe {
            RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, InterruptTest);
        InterruptTest::ctor(
            test,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            TestWithContext::context(this as *const TestWithContext),
        );
        let _test = rt::guard(test);
        let i_iso = InterruptTest::i_isolate(test);
        let _handle_scope = rt::scoped(crate::src::handles::handles::HandleScope::new(i_iso));
        // Internalize a one-byte copy of the two-byte string we are going to
        // internalize during the interrupt. This ensures that the two-byte string
        // transitions to a ThinString pointing to a one-byte string.
        let internalized_string =
            MaybeLocal_String_::ToLocalChecked(&mut crate::include::v8_primitive::String_::NewFromUtf8(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw const (*kOneByteSubjectString.p())[1],
                new_string_type::kInternalized,
                kSubjectStringLength - 1,
            ));
        rt::check!(
            crate::include::v8_primitive::String_::IsOneByte(Local_String_::op_arrow(&raw const internalized_string)),
            V8_Fatal,
            c"internalized_string->IsOneByte()"
        );
        InterruptTest::SetTwoByteSubjectString(test);
        let string = InterruptTest::GetSubjectString(test);
        rt::check!(
            !crate::include::v8_primitive::String_::IsOneByte(Local_String_::op_arrow(&raw const string)),
            V8_Fatal,
            c"!string->IsOneByte()"
        );
        // Set the subject string as a substring of the original subject (containing
        // only one-byte characters).
        let value = v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"subject_string = subject_string.substring(1)".as_ptr(),
        );
        InterruptTest::SetSubjectString(test, value.As_String_());
        rt::check!(
            crate::include::v8_primitive::String_::ContainsOnlyOneByte(Local_String_::op_arrow(
                &InterruptTest::GetSubjectString(test)
            )),
            V8_Fatal,
            c"test.GetSubjectString()->ContainsOnlyOneByte()"
        );
        InterruptTest::RunTest(test, Some(InterruptTest::TwoByteSubjectToOneByte));
        // After the test, we expect that a one-byte variant has been installed
        // during the interrupt.
        let regexp = Utils::OpenDirectHandle_RegExp_ptr(Local_RegExp::op_deref(&InterruptTest::GetRegExp(test)), false);
        let data = CheckedCast_IrRegExpData_RegExpData_Tagged(
            JSRegExp::data(regexp.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(i_iso)),
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(HasCompiledLatin1Variant(data), V8_Fatal, c"HasCompiledLatin1Variant(data)");
    }
}

pub static RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test_test_info_() {
    *RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_960a);
        string::ctor_0(t_1.p(), c"RegExpTestWithContext".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InterruptAndTransitionSubjectFromTwoByteToOneByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    3311,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3311,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/regexp/regexp-unittest.cc".as_ptr(),
                3311,
            ),
            unique_ptr_960a::release({
                *t_4.p() = make_unique_e349();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegExpTestWithContext_InterruptAndTransitionSubjectFromTwoByteToOneByte_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}
