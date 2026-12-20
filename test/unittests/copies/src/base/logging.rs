// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_inspector::V8InspectorSession_EvaluateResult_ResultType;
use crate::include::v8_isolate::Isolate_Priority;
use crate::include::v8_local_handle::{
    Local_Data, Local_Integer, Local_Object, Local_Primitive, Local_Promise, Local_Symbol, Local_Value,
};
use crate::include::v8_maybe::Maybe_i32;
use crate::include::v8_primitive::String__ExternalOneByteStringResource;
use crate::include::v8_script::{Module_Status, ScriptCompiler_CachedData_CompatibilityCheckResult};
use crate::lib::__atomic::atomic::{__atomic_base_u32_0, atomic_u32};
use crate::lib::__memory::shared_ptr::{op_eq_91f0, shared_ptr_WasmWrapperHandle};
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8, ostream};
use crate::lib::__tree::{
    __tree_const_iterator_Region_ptr_f53d, op_eq___tree_const_iterator_Region_ptr_f53d_ref,
    op_ne___tree_const_iterator_Region_ptr_f53d_ref,
};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::ast::variables::Variable;
use crate::src::base::logging::{
    CheckMessageStream, CmpGTImpl_i32_i32, MakeCheckOpString_i32_i32, PrintCheckOperand_i32, PrintCheckOperand_i8_141,
    PrintCheckOperand_isize, PrintCheckOperand_u32, PrintCheckOperand_u8, PrintCheckOperand_usize,
};
use crate::src::base::thread_id::ThreadId;
use crate::src::base::vector::Vector_u8;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::copies::lib::map::map_string_i32;
use crate::src::builtins::copies::src::base::logging::CmpLTImpl_isize_u32;
use crate::src::codegen::tnode::{
    TNode_False, TNode_Hole, TNode_Int32T, TNode_Null, TNode_Number, TNode_Smi, TNode_True, TNode_Undefined,
};
use crate::src::common::globals::{
    AliasingKind, AllocationSpace, BinaryOperationFeedback_Type, BranchHint, CallFeedbackContent,
    CompareOperationFeedback_Type, LanguageMode, MaybeAssignedFlag, PtrComprCageBase, SpeculationMode,
    VariableLocation,
};
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::compiler::backend::instruction_codes::ArchOpcode;
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::loop_analysis::LoopTree_Loop;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcode_Value;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::copies::base::logging::{
    CmpEQImpl_i32_u32, CmpGEImpl_u32_i32, CmpGTImpl_u32_i32, CmpGTImpl_usize_i32, CmpLEImpl_i32_u16, CmpLEImpl_i32_u32,
    CmpLTImpl_i32_u32,
};
use crate::src::copies::lib::__optional::optional::optional_Tagged_Map;
use crate::src::copies::lib::__tree::{__tree_const_iterator_usize_1501, op_eq___tree_const_iterator_usize_1501_ref};
use crate::src::copies::lib::__vector::vector::{vector_NumberFormatSpan, vector_i32, vector_u8};
use crate::src::copies::lib::map::{__map_iterator_4a0f, op_eq___map_iterator_4a0f_ref, op_ne___map_iterator_4a0f_ref};
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::flags::flags::{FlagValue_bool, FlagValue_const_i8_ptr, FlagValue_f64, FlagValue_i32, FlagValue_u32};
use crate::src::flags::flags_impl::Flag;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{CodeSpace, OldSpace, PagedSpace, SharedSpace, SharedTrustedSpace, TrustedSpace};
use crate::src::heap::spaces::Space;
use crate::src::interpreter::bytecode_node::BytecodeNode;
use crate::src::interpreter::bytecode_operands::{ImplicitRegisterUse, OperandScale, OperandSize};
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::contexts::Context_Field;
use crate::src::objects::js_regexp::RegExpData_Type;
use crate::src::objects::managed::CppGCManaged_NativeModule_Ptr;
use crate::src::objects::objects::{ComparisonResult, op_shl_Tagged_Object};
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::script::Script_Type;
use crate::src::objects::tagged::{
    Tagged_1f9b, Tagged_69f1, Tagged_AccessorInfo, Tagged_ArrayList, Tagged_CodeWrapper, Tagged_Context,
    Tagged_DescriptorArray, Tagged_DoubleStringCache, Tagged_EnumCache, Tagged_False, Tagged_FeedbackCell,
    Tagged_FixedArray, Tagged_FunctionTemplateInfo, Tagged_HeapNumber, Tagged_HeapObject, Tagged_JSArrayBuffer,
    Tagged_JSFunction, Tagged_JSMessageObject, Tagged_JSObject, Tagged_Map, Tagged_MaybeObject, Tagged_Name,
    Tagged_Null, Tagged_Object, Tagged_PropertyCell, Tagged_ProtectedFixedArray, Tagged_ProtectedWeakFixedArray,
    Tagged_ReadOnly_FixedArray, Tagged_ReadOnly_TheHole, Tagged_ReadOnly_Undefined, Tagged_RegisteredSymbolTable,
    Tagged_Script, Tagged_SharedFunctionInfo, Tagged_Smi, Tagged_SmiStringCache, Tagged_String_, Tagged_Symbol,
    Tagged_TheHole, Tagged_True, Tagged_TrustedByteArray, Tagged_TrustedFixedArray, Tagged_TrustedWeakFixedArray,
    Tagged_Undefined, Tagged_Union_JSArrayBuffer_Undefined, Tagged_Union_WeakCell_Undefined, Tagged_WasmDispatchTable,
    Tagged_WeakArrayList, Tagged_WeakCell, Tagged_WeakFixedArray, Tagged_Weak_SharedFunctionInfo,
};
use crate::src::parsing::preparser::PreParser_PreParseResult;
use crate::src::parsing::token::Token_Value;
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::regexp::regexp_error::Error;
use crate::src::regexp::regexp_interpreter::IrregexpInterpreter_Result_;
use crate::src::regexp::regexp_macro_assembler::NativeRegExpMacroAssembler_Result_;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::snapshot::code_serializer::SerializedCodeData_SourceHash;
use crate::src::utils::boxed_float::Float32;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::value_type::{CanonicalTypeIndex, HeapType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_tier::ExecutionTier;
use crate::test_::shared::copies::src::base::logging::{
    CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref, CmpEQImpl_f64_f64, CmpEQImpl_i32_u8,
};
use crate::test_::unittests::base::logging_unittest::{
    TestClass1, TestClass2, TestEnum1, TestEnum2, TestEnum3, TestEnum4, TestEnum5, TestEnum6, TestEnum7, TestEnum8,
};
use crate::test_::unittests::base::small_vector_unittest::CounterType;
use crate::test_::unittests::base::threaded_list_unittest::ThreadedListTestNode;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState;
use crate::test_::unittests::copies::lib::__optional::comparison::{
    op_eq_FakeH1_FakeH1_0, op_eq_FakeH2_FakeH2_0, op_eq_Tagged_Map_Tagged_Map_0,
};
use crate::test_::unittests::copies::lib::__optional::optional::{FakeH1Opt, FakeH2Opt};
use crate::test_::unittests::copies::lib::__vector::comparison::{
    op_eq_9f9b, op_eq_NumberFormatSpan_bf6a, op_eq_TestClass1_allocator_TestClass1, op_eq_i32_allocator_i32,
    op_eq_u8_allocator_u8,
};
use crate::test_::unittests::copies::lib::__vector::vector::{vector_DebugSideTableEntry, vector_TestClass1};
use crate::test_::unittests::copies::src::base::threaded_list::ThreadedListBase_fd94_Iterator_;
use crate::test_::unittests::copies::src::base::vector::Vector_const_Value;
use crate::test_::unittests::copies::src::objects::tagged::Tagged_Weak_FixedArray;
use crate::test_::unittests::copies::test_::common::value_helper::{FloatCompareWrapper_f32, FloatCompareWrapper_f64};
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::CheckGCedWithMixinInConstructionBeforeInitializerList;
use crate::test_::unittests::interpreter::interpreter_unittest::{
    InterpreterTest_InterpreterMixedComparisons_Test_TestBody_StringType,
    InterpreterTest_InterpreterMixedComparisons_Test_TestBody_WhichSideString,
};
use crate::test_::unittests::objects::managed_unittest::DeleteCounter;
use crate::test_::unittests::sandbox::pointer_table_unittest::DummyAddress;
use crate::test_::unittests::snapshot::serialize_unittest::{DummyWrappable, SerializerOneByteResource};
use crate::test_::unittests::test_utils::CrashKeyStore;
use crate::test_::unittests::utils::identity_map_unittest::IdentityMapTester;
use crate::test_::unittests::wasm::memory_protection_unittest::ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope;
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::WasmValWrapper;
use crate::test_::unittests::wasm::wasm_metrics_unittest::CompilationStatus;
use crate::tools::debug_helper::debug_helper::TypeCheckResult;

pub unsafe fn PrintToString_f64(ret: *mut string, ts: *mut f64) {
    rt::large!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_f64(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

pub unsafe fn PrintToString_Tagged_Smi(ret: *mut string, ts: *mut Tagged_Smi) {
    rt::large!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    op_shl_Tagged_Object(oss as *mut ostream, Tagged_Object::new_TaggedImpl_1_usize((*ts).base));
    ostringstream::str__const(ret, oss as *const ostringstream);
}

// Define PrintCheckOperand<T> for each T which defines operator<< for ostream,
// except types explicitly specialized below.
pub unsafe fn PrintCheckOperand_f64(ret: *mut string, mut val: f64) { PrintToString_f64(ret, &raw mut val); }

pub unsafe fn PrintCheckOperand_Tagged_Smi(ret: *mut string, mut val: Tagged_Smi) {
    PrintToString_Tagged_Smi(ret, &raw mut val);
}

// Build the error message string.  This is separate from the "Impl"
// function template because it is not performance critical and so can
// be out of line, while the "Impl" code should be inline. Caller
// takes ownership of the returned string.
#[inline(never)]
pub unsafe fn MakeCheckOpString_Tagged_Smi_ref_Tagged_Smi_ref(
    lhs: *const Tagged_Smi,
    rhs: *const Tagged_Smi,
    msg: *const i8,
) -> *mut string {
    let kLhsIsPrintable: bool = true;
    let kRhsIsPrintable: bool = true;
    rt::large!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        let mut tmp_lhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(&raw mut tmp_lhs_str);
        let mut tmp_rhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(&raw mut tmp_rhs_str);
        {
            rt::temp!(t_1, string);
            PrintCheckOperand_Tagged_Smi(t_1.p(), *lhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_lhs_str, t_1.live())
        };
        {
            rt::temp!(t_2, string);
            PrintCheckOperand_Tagged_Smi(t_2.p(), *rhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_rhs_str, t_2.live())
        };
        let lhs_str: string_view = if kLhsIsPrintable {
            string::to_string_view(&raw const tmp_lhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let rhs_str: string_view = if kRhsIsPrintable {
            string::to_string_view(&raw const tmp_rhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.__Cr_size_const_ed89c().max(rhs_str.__Cr_size_const_ed89c()) <= kMaxInlineLength {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c" (".as_ptr()),
                            lhs_str,
                        ),
                        c" vs. ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c")".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n   ".as_ptr()),
                            lhs_str,
                        ),
                        c"\n vs.\n   ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    let p_3 = rt::operator_new(size_of::<string>()) as *mut string;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_f64_f64(lhs: f64, rhs: f64, msg: *const i8) -> *mut string {
    let kLhsIsPrintable: bool = true;
    let kRhsIsPrintable: bool = true;
    rt::large!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        let mut tmp_lhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(&raw mut tmp_lhs_str);
        let mut tmp_rhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(&raw mut tmp_rhs_str);
        {
            rt::temp!(t_1, string);
            PrintCheckOperand_f64(t_1.p(), lhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_lhs_str, t_1.live())
        };
        {
            rt::temp!(t_2, string);
            PrintCheckOperand_f64(t_2.p(), rhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_rhs_str, t_2.live())
        };
        let lhs_str: string_view = if kLhsIsPrintable {
            string::to_string_view(&raw const tmp_lhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let rhs_str: string_view = if kRhsIsPrintable {
            string::to_string_view(&raw const tmp_rhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.__Cr_size_const_ed89c().max(rhs_str.__Cr_size_const_ed89c()) <= kMaxInlineLength {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c" (".as_ptr()),
                            lhs_str,
                        ),
                        c" vs. ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c")".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n   ".as_ptr()),
                            lhs_str,
                        ),
                        c"\n vs.\n   ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    let p_3 = rt::operator_new(size_of::<string>()) as *mut string;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_i32_u32(lhs: i32, rhs: u32, msg: *const i8) -> *mut string {
    let kLhsIsPrintable: bool = true;
    let kRhsIsPrintable: bool = true;
    rt::large!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        let mut tmp_lhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(&raw mut tmp_lhs_str);
        let mut tmp_rhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(&raw mut tmp_rhs_str);
        {
            rt::temp!(t_1, string);
            PrintCheckOperand_i32(t_1.p(), lhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_lhs_str, t_1.live())
        };
        {
            rt::temp!(t_2, string);
            PrintCheckOperand_u32(t_2.p(), rhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_rhs_str, t_2.live())
        };
        let lhs_str: string_view = if kLhsIsPrintable {
            string::to_string_view(&raw const tmp_lhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let rhs_str: string_view = if kRhsIsPrintable {
            string::to_string_view(&raw const tmp_rhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.__Cr_size_const_ed89c().max(rhs_str.__Cr_size_const_ed89c()) <= kMaxInlineLength {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c" (".as_ptr()),
                            lhs_str,
                        ),
                        c" vs. ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c")".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n   ".as_ptr()),
                            lhs_str,
                        ),
                        c"\n vs.\n   ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    let p_3 = rt::operator_new(size_of::<string>()) as *mut string;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_isize_u8(lhs: isize, rhs: u8, msg: *const i8) -> *mut string {
    let kLhsIsPrintable: bool = true;
    let kRhsIsPrintable: bool = true;
    rt::large!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        let mut tmp_lhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(&raw mut tmp_lhs_str);
        let mut tmp_rhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(&raw mut tmp_rhs_str);
        {
            rt::temp!(t_1, string);
            PrintCheckOperand_isize(t_1.p(), lhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_lhs_str, t_1.live())
        };
        {
            rt::temp!(t_2, string);
            PrintCheckOperand_u8(t_2.p(), rhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_rhs_str, t_2.live())
        };
        let lhs_str: string_view = if kLhsIsPrintable {
            string::to_string_view(&raw const tmp_lhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let rhs_str: string_view = if kRhsIsPrintable {
            string::to_string_view(&raw const tmp_rhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.__Cr_size_const_ed89c().max(rhs_str.__Cr_size_const_ed89c()) <= kMaxInlineLength {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c" (".as_ptr()),
                            lhs_str,
                        ),
                        c" vs. ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c")".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n   ".as_ptr()),
                            lhs_str,
                        ),
                        c"\n vs.\n   ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    let p_3 = rt::operator_new(size_of::<string>()) as *mut string;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_i8_u32(lhs: i8, rhs: u32, msg: *const i8) -> *mut string {
    let kLhsIsPrintable: bool = true;
    let kRhsIsPrintable: bool = true;
    rt::large!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        let mut tmp_lhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(&raw mut tmp_lhs_str);
        let mut tmp_rhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(&raw mut tmp_rhs_str);
        {
            rt::temp!(t_1, string);
            PrintCheckOperand_i8_141(t_1.p(), lhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_lhs_str, t_1.live())
        };
        {
            rt::temp!(t_2, string);
            PrintCheckOperand_u32(t_2.p(), rhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_rhs_str, t_2.live())
        };
        let lhs_str: string_view = if kLhsIsPrintable {
            string::to_string_view(&raw const tmp_lhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let rhs_str: string_view = if kRhsIsPrintable {
            string::to_string_view(&raw const tmp_rhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.__Cr_size_const_ed89c().max(rhs_str.__Cr_size_const_ed89c()) <= kMaxInlineLength {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c" (".as_ptr()),
                            lhs_str,
                        ),
                        c" vs. ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c")".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n   ".as_ptr()),
                            lhs_str,
                        ),
                        c"\n vs.\n   ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    let p_3 = rt::operator_new(size_of::<string>()) as *mut string;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_u32_i32(lhs: u32, rhs: i32, msg: *const i8) -> *mut string {
    let kLhsIsPrintable: bool = true;
    let kRhsIsPrintable: bool = true;
    rt::large!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        let mut tmp_lhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(&raw mut tmp_lhs_str);
        let mut tmp_rhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(&raw mut tmp_rhs_str);
        {
            rt::temp!(t_1, string);
            PrintCheckOperand_u32(t_1.p(), lhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_lhs_str, t_1.live())
        };
        {
            rt::temp!(t_2, string);
            PrintCheckOperand_i32(t_2.p(), rhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_rhs_str, t_2.live())
        };
        let lhs_str: string_view = if kLhsIsPrintable {
            string::to_string_view(&raw const tmp_lhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let rhs_str: string_view = if kRhsIsPrintable {
            string::to_string_view(&raw const tmp_rhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.__Cr_size_const_ed89c().max(rhs_str.__Cr_size_const_ed89c()) <= kMaxInlineLength {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c" (".as_ptr()),
                            lhs_str,
                        ),
                        c" vs. ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c")".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n   ".as_ptr()),
                            lhs_str,
                        ),
                        c"\n vs.\n   ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    let p_3 = rt::operator_new(size_of::<string>()) as *mut string;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_usize_i32(lhs: usize, rhs: i32, msg: *const i8) -> *mut string {
    let kLhsIsPrintable: bool = true;
    let kRhsIsPrintable: bool = true;
    rt::large!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        let mut tmp_lhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(&raw mut tmp_lhs_str);
        let mut tmp_rhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(&raw mut tmp_rhs_str);
        {
            rt::temp!(t_1, string);
            PrintCheckOperand_usize(t_1.p(), lhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_lhs_str, t_1.live())
        };
        {
            rt::temp!(t_2, string);
            PrintCheckOperand_i32(t_2.p(), rhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_rhs_str, t_2.live())
        };
        let lhs_str: string_view = if kLhsIsPrintable {
            string::to_string_view(&raw const tmp_lhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let rhs_str: string_view = if kRhsIsPrintable {
            string::to_string_view(&raw const tmp_rhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.__Cr_size_const_ed89c().max(rhs_str.__Cr_size_const_ed89c()) <= kMaxInlineLength {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c" (".as_ptr()),
                            lhs_str,
                        ),
                        c" vs. ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c")".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n   ".as_ptr()),
                            lhs_str,
                        ),
                        c"\n vs.\n   ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    let p_3 = rt::operator_new(size_of::<string>()) as *mut string;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(always)]
pub unsafe fn CmpEQImpl_StringType_StringType(
    lhs: InterpreterTest_InterpreterMixedComparisons_Test_TestBody_StringType,
    rhs: InterpreterTest_InterpreterMixedComparisons_Test_TestBody_StringType,
) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_WhichSideString_WhichSideString(
    lhs: InterpreterTest_InterpreterMixedComparisons_Test_TestBody_WhichSideString,
    rhs: InterpreterTest_InterpreterMixedComparisons_Test_TestBody_WhichSideString,
) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_i8_i32_i8_i32_424_41626(lhs: i8, rhs: i32) -> bool { lhs as i32 == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_u16_u32_u16_u32_424_6e150(lhs: u16, rhs: u32) -> bool { lhs as u32 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_const_i8_ptr_const_i8_ptr(lhs: *const i8, rhs: *const i8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_b641(lhs: __map_iterator_4a0f, rhs: __map_iterator_4a0f) -> bool {
    op_eq___map_iterator_4a0f_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_3854(lhs: __tree_const_iterator_usize_1501, rhs: __tree_const_iterator_usize_1501) -> bool {
    op_eq___tree_const_iterator_usize_1501_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_50fb(
    lhs: __tree_const_iterator_Region_ptr_f53d,
    rhs: __tree_const_iterator_Region_ptr_f53d,
) -> bool {
    op_eq___tree_const_iterator_Region_ptr_f53d_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_acbd(lhs: *const optional_Tagged_Map, rhs: *const Tagged_Map) -> bool {
    op_eq_Tagged_Map_Tagged_Map_0(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_FakeH1Opt_ref_FakeH1Opt_ref(lhs: *const FakeH1Opt, rhs: *const FakeH1Opt) -> bool {
    op_eq_FakeH1_FakeH1_0(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_FakeH2Opt_ref_FakeH2Opt_ref(lhs: *const FakeH2Opt, rhs: *const FakeH2Opt) -> bool {
    op_eq_FakeH2_FakeH2_0(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_3d43(lhs: shared_ptr_WasmWrapperHandle, rhs: shared_ptr_WasmWrapperHandle) -> bool {
    op_eq_91f0(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_string_ref_i8_ptr(lhs: *const string, rhs: *mut i8) -> bool {
    op_eq_i8_char_traits_i8_allocator_i8(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_string_ref_const_i8_ptr(lhs: *const string, rhs: *const i8) -> bool {
    op_eq_i8_char_traits_i8_allocator_i8(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_string_view_ref_string_ref(lhs: string_view, rhs: *const string) -> bool {
    op_eq_i8_char_traits_i8_1(lhs, string::to_string_view(rhs))
}

#[inline(always)]
pub unsafe fn CmpEQImpl_vector_i32_ref_vector_i32_ref(lhs: *const vector_i32, rhs: *const vector_i32) -> bool {
    op_eq_i32_allocator_i32(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_vector_u8_ref_vector_u8_ref(lhs: *const vector_u8, rhs: *const vector_u8) -> bool {
    op_eq_u8_allocator_u8(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_e517(lhs: *const vector_NumberFormatSpan, rhs: *const vector_NumberFormatSpan) -> bool {
    op_eq_NumberFormatSpan_bf6a(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_4c22(lhs: *const vector_DebugSideTableEntry, rhs: *const vector_DebugSideTableEntry) -> bool {
    op_eq_9f9b(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_const_u16_ptr_const_u16_ptr(lhs: *const u16, rhs: *const u16) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Local_Data_ref_Local_Symbol_ref(lhs: *const Local_Data, rhs: *const Local_Symbol) -> bool {
    Local_Data::op_eq_Symbol(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_c775(lhs: *const Local_Promise, rhs: *const Local_Promise) -> bool {
    Local_Promise::op_eq_Promise(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Local_Value_ref_a1e1(lhs: *const Local_Value, rhs: *const Local_Integer) -> bool {
    Local_Value::op_eq_Integer(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Local_Value_ref_Local_Object_ref(lhs: *const Local_Value, rhs: *const Local_Object) -> bool {
    Local_Value::op_eq_Object(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Local_Value_ref_2c9a(lhs: *const Local_Value, rhs: *const Local_Primitive) -> bool {
    Local_Value::op_eq_Primitive(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Local_Value_ref_Local_Value_ref(lhs: *const Local_Value, rhs: *const Local_Value) -> bool {
    Local_Value::op_eq_Value(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Maybe_i32_ref_Maybe_i32_ref(lhs: *const Maybe_i32, rhs: *const Maybe_i32) -> bool {
    Maybe_i32::op_eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_6351(
    lhs: *const String__ExternalOneByteStringResource,
    rhs: *mut SerializerOneByteResource,
) -> bool {
    lhs == rhs as *const String__ExternalOneByteStringResource
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Iterator__ref_Iterator__ref(
    lhs: ThreadedListBase_fd94_Iterator_,
    rhs: ThreadedListBase_fd94_Iterator_,
) -> bool {
    lhs.op_eq(rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_acac(lhs: Vector_const_Value, rhs: Vector_const_Value) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_Vector_u8_ref_Vector_u8_ref(lhs: Vector_u8, rhs: Vector_u8) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_TestClass1_ref_TestClass1_ref(lhs: TestClass1, rhs: TestClass1) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_TestClass2_ref_TestClass1_ref(lhs: TestClass2, rhs: TestClass1) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_Ptr_ref_Ptr_ref(
    lhs: *const CppGCManaged_NativeModule_Ptr,
    rhs: CppGCManaged_NativeModule_Ptr,
) -> bool {
    CppGCManaged_NativeModule_Ptr::op_eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_DummyAddress_ref_usize(lhs: *const DummyAddress, rhs: usize) -> bool {
    DummyAddress::to_usize(lhs) == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_FeedbackSlot_ref_f50c(lhs: FeedbackSlot, rhs: FeedbackSlot) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_const_Flag_ptr_Flag_ptr(lhs: *const Flag, rhs: *mut Flag) -> bool { lhs == rhs as *const Flag }

#[inline(always)]
pub unsafe fn CmpEQImpl_FlagValue_bool_ref_bool(lhs: FlagValue_bool, rhs: bool) -> bool { lhs.to_bool() == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_FlagValue_i32_ref_i32(lhs: FlagValue_i32, rhs: i32) -> bool { lhs.to_i32() == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Float32_ref_Float32_ref(lhs: Float32, rhs: Float32) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_7c8a(lhs: PropertyDetails, rhs: PropertyDetails) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_6bed(lhs: PtrComprCageBase, rhs: PtrComprCageBase) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_SourceHash_ref_SourceHash_ref(
    lhs: *const SerializedCodeData_SourceHash,
    rhs: *const SerializedCodeData_SourceHash,
) -> bool {
    SerializedCodeData_SourceHash::op_eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TNode_False_ref_TNode_False_ref(lhs: TNode_False, rhs: TNode_False) -> bool {
    lhs.to_Node_ptr() == rhs.to_Node_ptr()
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TNode_False_ref_Node_ptr(lhs: TNode_False, rhs: *mut Node) -> bool { lhs.to_Node_ptr() == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_TNode_Hole_ref_TNode_Hole_ref(lhs: TNode_Hole, rhs: TNode_Hole) -> bool {
    lhs.to_Node_ptr() == rhs.to_Node_ptr()
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TNode_Int32T_ref_47b7(lhs: TNode_Int32T, rhs: TNode_Int32T) -> bool {
    lhs.to_Node_ptr() == rhs.to_Node_ptr()
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TNode_Null_ref_TNode_Null_ref(lhs: TNode_Null, rhs: TNode_Null) -> bool {
    lhs.to_Node_ptr() == rhs.to_Node_ptr()
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TNode_Null_ref_Node_ptr(lhs: TNode_Null, rhs: *mut Node) -> bool { lhs.to_Node_ptr() == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_TNode_Smi_ref_TNode_Smi_ref(lhs: TNode_Smi, rhs: TNode_Smi) -> bool {
    lhs.to_Node_ptr() == rhs.to_Node_ptr()
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TNode_Smi_ref_Node_ptr(lhs: TNode_Smi, rhs: *mut Node) -> bool { lhs.to_Node_ptr() == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_TNode_True_ref_TNode_True_ref(lhs: TNode_True, rhs: TNode_True) -> bool {
    lhs.to_Node_ptr() == rhs.to_Node_ptr()
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TNode_True_ref_Node_ptr(lhs: TNode_True, rhs: *mut Node) -> bool { lhs.to_Node_ptr() == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_e000(lhs: TNode_Undefined, rhs: TNode_Undefined) -> bool {
    lhs.to_Node_ptr() == rhs.to_Node_ptr()
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TNode_Undefined_ref_Node_ptr(lhs: TNode_Undefined, rhs: *mut Node) -> bool {
    lhs.to_Node_ptr() == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TNode_Number_ref_136b(lhs: TNode_Number, rhs: TNode_Number) -> bool {
    lhs.to_Node_ptr() == rhs.to_Node_ptr()
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TNode_Number_ref_Node_ptr(lhs: TNode_Number, rhs: *mut Node) -> bool {
    lhs.to_Node_ptr() == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_75be(lhs: Tagged_CodeWrapper, rhs: Tagged_HeapObject) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_7f8a(lhs: Tagged_Context, rhs: Tagged_Context) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_dc97(lhs: Tagged_DescriptorArray, rhs: Tagged_DescriptorArray) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_addd(lhs: Tagged_EnumCache, rhs: Tagged_EnumCache) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_False_ref_31fb(lhs: Tagged_False, rhs: Tagged_HeapObject) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_b4cf(lhs: Tagged_HeapNumber, rhs: Tagged_Object) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_c192(lhs: Tagged_HeapObject, rhs: Tagged_FeedbackCell) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_2d7f(lhs: Tagged_HeapObject, rhs: Tagged_FixedArray) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_b471(lhs: Tagged_HeapObject, rhs: Tagged_HeapObject) -> bool {
    lhs.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_eb6b(lhs: Tagged_HeapObject, rhs: Tagged_Map) -> bool { lhs.base.op_eq_1_usize(rhs.base.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_e672(lhs: Tagged_HeapObject, rhs: Tagged_Object) -> bool { lhs.base.op_eq_1_usize(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_c039(lhs: Tagged_HeapObject, rhs: Tagged_ReadOnly_Undefined) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_ac80(lhs: Tagged_HeapObject, rhs: Tagged_SharedFunctionInfo) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_56be(lhs: Tagged_HeapObject, rhs: Tagged_TrustedFixedArray) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_1324(lhs: Tagged_JSFunction, rhs: Tagged_HeapObject) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_c772(lhs: Tagged_JSObject, rhs: Tagged_Object) -> bool { lhs.base.base.op_eq_1_usize(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Map_ref_Tagged_Object_ref(lhs: Tagged_Map, rhs: Tagged_Object) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Name_ref_c7ae(lhs: Tagged_Name, rhs: Tagged_Object) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Null_ref_5768(lhs: Tagged_Null, rhs: Tagged_HeapObject) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_c553(lhs: Tagged_Object, rhs: Tagged_AccessorInfo) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_55b7(lhs: Tagged_Object, rhs: Tagged_ArrayList) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_5dae(lhs: Tagged_Object, rhs: Tagged_DoubleStringCache) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_dbab(lhs: Tagged_Object, rhs: Tagged_FixedArray) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_06ed(lhs: Tagged_Object, rhs: Tagged_FunctionTemplateInfo) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_d221(lhs: Tagged_Object, rhs: Tagged_HeapObject) -> bool { lhs.base.op_eq_1_usize(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_8d2e(lhs: Tagged_Object, rhs: Tagged_JSMessageObject) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_fc8e(lhs: Tagged_Object, rhs: Tagged_JSObject) -> bool { lhs.base.op_eq_1_usize(rhs.base.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_9fd7(lhs: Tagged_Object, rhs: Tagged_Name) -> bool { lhs.base.op_eq_1_usize(rhs.base.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_9eac(lhs: Tagged_Object, rhs: Tagged_PropertyCell) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_7234(lhs: Tagged_Object, rhs: Tagged_ProtectedFixedArray) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_2b1e(lhs: Tagged_Object, rhs: Tagged_ProtectedWeakFixedArray) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_b0b8(lhs: Tagged_Object, rhs: Tagged_ReadOnly_TheHole) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_6e6d(lhs: Tagged_Object, rhs: Tagged_RegisteredSymbolTable) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_7a4e(lhs: Tagged_Object, rhs: Tagged_Script) -> bool { lhs.base.op_eq_1_usize(rhs.base.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_f4d7(lhs: Tagged_Object, rhs: Tagged_SmiStringCache) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_4982(lhs: Tagged_Object, rhs: Tagged_String_) -> bool { lhs.base.op_eq_1_usize(rhs.base.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_1019(lhs: Tagged_Object, rhs: Tagged_TrustedByteArray) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_c34e(lhs: Tagged_Object, rhs: Tagged_TrustedFixedArray) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_a092(lhs: Tagged_Object, rhs: Tagged_TrustedWeakFixedArray) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_3c3d(lhs: Tagged_Object, rhs: Tagged_WasmDispatchTable) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_ca45(lhs: Tagged_Object, rhs: Tagged_WeakArrayList) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_ac5f(lhs: Tagged_Object, rhs: Tagged_WeakFixedArray) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_9a16(lhs: Tagged_ReadOnly_FixedArray, rhs: Tagged_1f9b) -> bool {
    lhs.base.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_6b82(lhs: Tagged_ReadOnly_Undefined, rhs: Tagged_Object) -> bool {
    lhs.base.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_5025(lhs: Tagged_Script, rhs: Tagged_HeapObject) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Smi_ref_58df(lhs: Tagged_Smi, rhs: Tagged_1f9b) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_d668(lhs: Tagged_String_, rhs: Tagged_Name) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_bc5f(lhs: Tagged_String_, rhs: Tagged_String_) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_440f(lhs: Tagged_TheHole, rhs: Tagged_HeapObject) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_True_ref_0769(lhs: Tagged_True, rhs: Tagged_HeapObject) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_20e3(lhs: Tagged_Undefined, rhs: Tagged_HeapObject) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_ed2b(lhs: Tagged_MaybeObject, rhs: Tagged_Weak_FixedArray) -> bool {
    lhs.base.op_eq_0_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_4a2e(lhs: Tagged_MaybeObject, rhs: Tagged_Weak_SharedFunctionInfo) -> bool {
    lhs.base.op_eq_0_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_93e0(lhs: Tagged_69f1, rhs: Tagged_Undefined) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_7ea7(lhs: Tagged_Union_WeakCell_Undefined, rhs: Tagged_WeakCell) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_d30f(lhs: Tagged_WeakCell, rhs: Tagged_Object) -> bool { lhs.base.base.op_eq_1_usize(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_e87b(lhs: FloatCompareWrapper_f64, rhs: FloatCompareWrapper_f64) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_90ae(lhs: FloatCompareWrapper_f32, rhs: FloatCompareWrapper_f32) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_1436(lhs: *const Operator, rhs: *const Operator) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_RpoNumber_ref_RpoNumber_ref(lhs: RpoNumber, rhs: RpoNumber) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_5789(lhs: *const InterpreterState, rhs: *const InterpreterState) -> bool {
    InterpreterState::op_eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_BytecodeNode_ref_d324(lhs: *const BytecodeNode, rhs: *const BytecodeNode) -> bool {
    BytecodeNode::op_eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_e173(lhs: *const WasmValWrapper, rhs: *const WasmValWrapper) -> bool {
    WasmValWrapper::op_eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_65bf(lhs: CanonicalTypeIndex, rhs: CanonicalTypeIndex) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_HeapType_ref_HeapType_ref(lhs: HeapType, rhs: HeapType) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_9569(lhs: WasmDetectedFeatures, rhs: WasmDetectedFeatures) -> bool { lhs.base.op_eq(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_58eb(lhs: EmbedderStackState, rhs: EmbedderStackState) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_f64_FlagValue_f64_ref(lhs: f64, rhs: FlagValue_f64) -> bool { lhs == rhs.to_f64() }

#[inline(always)]
pub unsafe fn CmpEQImpl_f64_f32(lhs: f64, rhs: f32) -> bool { lhs == rhs as f64 }

#[inline(always)]
pub unsafe fn CmpEQImpl_f64_isize(lhs: f64, rhs: isize) -> bool { lhs == rhs as f64 }

#[inline(always)]
pub unsafe fn CmpEQImpl_f32_i32(lhs: f32, rhs: i32) -> bool { lhs == rhs as f32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_ptr_i32_ptr(lhs: *mut i32, rhs: *mut i32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_FlagValue_i32_ref(lhs: i32, rhs: FlagValue_i32) -> bool { lhs == rhs.to_i32() }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_i8(lhs: i32, rhs: i8) -> bool { lhs == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_isize_ptr_isize_ptr(lhs: *mut isize, rhs: *mut isize) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i64_isize(lhs: i64, rhs: isize) -> bool { lhs == rhs as i64 }

#[inline(always)]
pub unsafe fn CmpEQImpl_i16_i32(lhs: i16, rhs: i32) -> bool { lhs as i32 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i16_i16(lhs: i16, rhs: i16) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_i8_i32_i8_i32_424_601d3(lhs: i8, rhs: i32) -> bool { lhs as i32 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i8_i8(lhs: i8, rhs: i8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_4e15(lhs: *mut map_string_i32, rhs: *mut map_string_i32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_mutrtcvoid_02e0(lhs: *mut rt::c_void, rhs: FlagValue_const_i8_ptr) -> bool {
    rhs.to_i8_ptr().is_null()
}

#[inline(always)]
pub unsafe fn CmpEQImpl_mutrtcvoid_Flag_ptr(lhs: *mut rt::c_void, rhs: *mut Flag) -> bool { rhs.is_null() }

#[inline(always)]
pub unsafe fn CmpEQImpl_u8_ptr_void_ptr(lhs: *mut u8, rhs: *mut rt::c_void) -> bool { lhs as *mut rt::c_void == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_u8_u32(lhs: u8, rhs: u32) -> bool { lhs as u32 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_u8_usize(lhs: u8, rhs: usize) -> bool { lhs as usize == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_u32_atomic_u32_ref(lhs: u32, rhs: *const atomic_u32) -> bool {
    lhs == __atomic_base_u32_0::to_u32(&raw const (*rhs).base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_u32_FlagValue_u32_ref(lhs: u32, rhs: FlagValue_u32) -> bool { lhs == rhs.to_u32() }

#[inline(always)]
pub unsafe fn CmpEQImpl_u32_u16(lhs: u32, rhs: u16) -> bool { lhs == rhs as u32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_usize_ptr_void_ptr(lhs: *mut usize, rhs: *mut rt::c_void) -> bool {
    lhs as *mut rt::c_void == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_usize_u8(lhs: usize, rhs: u8) -> bool { lhs == rhs as usize }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_u16_u32_u16_u32_424_8c442(lhs: u16, rhs: u32) -> bool { lhs as u32 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_CrashKeySize_CrashKeySize(lhs: CrashKeySize, rhs: CrashKeySize) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Priority_Priority(lhs: Isolate_Priority, rhs: Isolate_Priority) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_c4d2(
    lhs: ScriptCompiler_CachedData_CompatibilityCheckResult,
    rhs: ScriptCompiler_CachedData_CompatibilityCheckResult,
) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_fc3f(lhs: *mut *mut ThreadedListTestNode, rhs: *mut *mut ThreadedListTestNode) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_864c(lhs: *mut ThreadedListTestNode, rhs: *mut ThreadedListTestNode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_f549(lhs: *const *mut ThreadedListTestNode, rhs: *mut *mut ThreadedListTestNode) -> bool {
    lhs == rhs as *const *mut ThreadedListTestNode
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TestEnum1_TestEnum1(lhs: TestEnum1, rhs: TestEnum1) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_TestEnum3_TestEnum3(lhs: TestEnum3, rhs: TestEnum3) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_TestEnum4_TestEnum4(lhs: TestEnum4, rhs: TestEnum4) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_TestEnum5_TestEnum5(lhs: TestEnum5, rhs: TestEnum5) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_TestEnum7_TestEnum7(lhs: TestEnum7, rhs: TestEnum7) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_ScopeType_ScopeType(lhs: ScopeIterator_ScopeType, rhs: ScopeIterator_ScopeType) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TypeCheckResult_TypeCheckResult(lhs: TypeCheckResult, rhs: TypeCheckResult) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_AliasingKind_AliasingKind(lhs: AliasingKind, rhs: AliasingKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Type_Type_Type_Type_424_e106d(
    lhs: BinaryOperationFeedback_Type,
    rhs: BinaryOperationFeedback_Type,
) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_BranchHint_BranchHint(lhs: BranchHint, rhs: BranchHint) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Builtin_Builtin(lhs: Builtin, rhs: Builtin) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_2767(lhs: CallFeedbackContent, rhs: CallFeedbackContent) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_CodeSpace_ptr_PagedSpace_ptr(lhs: *mut CodeSpace, rhs: *mut PagedSpace) -> bool {
    lhs as *mut PagedSpace == rhs
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Type_Type_Type_Type_424_518f4(
    lhs: CompareOperationFeedback_Type,
    rhs: CompareOperationFeedback_Type,
) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_ComparisonResult_b4ed(lhs: ComparisonResult, rhs: ComparisonResult) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_65f4(lhs: *mut CrashKeyStore, rhs: *mut CrashKeyStore) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_0f90(lhs: *mut DeleteCounter, rhs: *mut DeleteCounter) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_IdentityMapTester_ptr_void_ptr(lhs: *mut IdentityMapTester, rhs: *mut rt::c_void) -> bool {
    lhs as *mut rt::c_void == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_LanguageMode_LanguageMode(lhs: LanguageMode, rhs: LanguageMode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_LocalHeap_ptr_LocalHeap_ptr(lhs: *mut LocalHeap, rhs: *mut LocalHeap) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_406b(lhs: MaybeAssignedFlag, rhs: MaybeAssignedFlag) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_OldSpace_ptr_PagedSpace_ptr(lhs: *mut OldSpace, rhs: *mut PagedSpace) -> bool {
    lhs as *mut PagedSpace == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_PreParseResult_PreParseResult(
    lhs: PreParser_PreParseResult,
    rhs: PreParser_PreParseResult,
) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Type_Type_Type_Type_424_0dd2f(lhs: RegExpData_Type, rhs: RegExpData_Type) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_RootIndex_RootIndex(lhs: RootIndex, rhs: RootIndex) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_FunctionId_FunctionId(lhs: Runtime_FunctionId, rhs: Runtime_FunctionId) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Type_Type_Type_Type_424_9e272(lhs: Script_Type, rhs: Script_Type) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_SharedSpace_ptr_PagedSpace_ptr(lhs: *mut SharedSpace, rhs: *mut PagedSpace) -> bool {
    lhs as *mut PagedSpace == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_5ed5(lhs: *mut SharedTrustedSpace, rhs: *mut PagedSpace) -> bool {
    lhs as *mut PagedSpace == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Space_ptr_OldSpace_ptr(lhs: *mut Space, rhs: *mut OldSpace) -> bool { lhs == rhs as *mut Space }

#[inline(always)]
pub unsafe fn CmpEQImpl_SpeculationMode_SpeculationMode(lhs: SpeculationMode, rhs: SpeculationMode) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Value_Value(lhs: Token_Value, rhs: Token_Value) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_TrustedSpace_ptr_PagedSpace_ptr(lhs: *mut TrustedSpace, rhs: *mut PagedSpace) -> bool {
    lhs as *mut PagedSpace == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_VariableLocation_c56f(lhs: VariableLocation, rhs: VariableLocation) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_ArchOpcode_ArchOpcode(lhs: ArchOpcode, rhs: ArchOpcode) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_5a22(lhs: CheckForMinusZeroMode, rhs: CheckForMinusZeroMode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Value_u16(lhs: IrOpcode_Value, rhs: u16) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_Loop_ptr_Loop_ptr(lhs: *mut LoopTree_Loop, rhs: *mut LoopTree_Loop) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Node_ptr_TNode_Number_ref(lhs: *mut Node, rhs: TNode_Number) -> bool {
    lhs == rhs.to_Node_ptr()
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Node_ptr_Node_ptr(lhs: *mut Node, rhs: *mut Node) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_8a2f(lhs: ImplicitRegisterUse, rhs: ImplicitRegisterUse) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_OperandScale_OperandScale(lhs: OperandScale, rhs: OperandScale) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_OperandSize_OperandSize(lhs: OperandSize, rhs: OperandSize) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_NodeType_NodeType(lhs: NodeType, rhs: NodeType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Bytecode_Bytecode(lhs: Bytecode, rhs: Bytecode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Error_Error(lhs: Error, rhs: Error) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Result__Result__Result__Result__424_fe045(
    lhs: IrregexpInterpreter_Result_,
    rhs: IrregexpInterpreter_Result_,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Result__Result__Result__Result__424_670ae(
    lhs: NativeRegExpMacroAssembler_Result_,
    rhs: NativeRegExpMacroAssembler_Result_,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_DummyWrappable_ptr_void_ptr(lhs: *mut DummyWrappable, rhs: *mut rt::c_void) -> bool {
    lhs as *mut rt::c_void == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_d7d9(lhs: CompilationStatus, rhs: CompilationStatus) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_ExecutionTier_ExecutionTier(lhs: ExecutionTier, rhs: ExecutionTier) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_NativeModule_ptr_b2f1(lhs: *mut NativeModule, rhs: *mut NativeModule) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_a035(
    lhs: *mut ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope,
    rhs: *mut ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_ResultType_ResultType(
    lhs: V8InspectorSession_EvaluateResult_ResultType,
    rhs: V8InspectorSession_EvaluateResult_ResultType,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_fn_fn_fn_fn_424_b8245(lhs: Option<unsafe fn(i32)>, rhs: Option<unsafe fn(i32)>) -> bool {
    rt::fn_address(lhs) == rt::fn_address(rhs)
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_fn_fn_fn_fn_424_f9be4(
    lhs: Option<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>,
    rhs: Option<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>,
) -> bool {
    rt::fn_address(lhs) == rt::fn_address(rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_void_ptr_ptr_void_ptr_ptr(lhs: *mut *mut rt::c_void, rhs: *mut *mut rt::c_void) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_void_ptr_i32_ptr(lhs: *mut rt::c_void, rhs: *mut i32) -> bool { lhs == rhs as *mut rt::c_void }

#[inline(always)]
pub unsafe fn base_CmpNEImpl_i8_i8_i8_i8_425_829e0(lhs: i8, rhs: i8) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_const_i8_ptr_const_i8_ptr(lhs: *const i8, rhs: *const i8) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_2600(lhs: __map_iterator_4a0f, rhs: __map_iterator_4a0f) -> bool {
    op_ne___map_iterator_4a0f_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_8ba2(
    lhs: __tree_const_iterator_Region_ptr_f53d,
    rhs: __tree_const_iterator_Region_ptr_f53d,
) -> bool {
    op_ne___tree_const_iterator_Region_ptr_f53d_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_f8f3(lhs: shared_ptr_WasmWrapperHandle, rhs: shared_ptr_WasmWrapperHandle) -> bool {
    !op_eq_91f0(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_cd54(lhs: *const vector_TestClass1, rhs: *const vector_TestClass1) -> bool {
    !op_eq_TestClass1_allocator_TestClass1(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_ThreadId_ref_ThreadId_ref(lhs: ThreadId, rhs: ThreadId) -> bool { lhs.op_ne(rhs) }

#[inline(always)]
pub unsafe fn CmpNEImpl_TestClass1_ref_TestClass1_ref(lhs: TestClass1, rhs: TestClass1) -> bool { !lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpNEImpl_SourceHash_ref_SourceHash_ref(
    lhs: *const SerializedCodeData_SourceHash,
    rhs: *const SerializedCodeData_SourceHash,
) -> bool {
    SerializedCodeData_SourceHash::op_ne(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_TNode_Int32T_ref_5266(lhs: TNode_Int32T, rhs: TNode_Int32T) -> bool {
    lhs.to_Node_ptr() != rhs.to_Node_ptr()
}

#[inline(always)]
pub unsafe fn CmpNEImpl_6f82(lhs: Tagged_DescriptorArray, rhs: Tagged_DescriptorArray) -> bool {
    lhs.base.base.op_ne_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_be40(lhs: Tagged_EnumCache, rhs: Tagged_EnumCache) -> bool {
    lhs.base.base.op_ne_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_b115(lhs: Tagged_HeapObject, rhs: Tagged_HeapObject) -> bool {
    lhs.base.op_ne_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_1dff(lhs: Tagged_JSArrayBuffer, rhs: Tagged_Union_JSArrayBuffer_Undefined) -> bool {
    lhs.base.base.op_ne_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_fdb3(lhs: Tagged_JSFunction, rhs: Tagged_JSFunction) -> bool {
    lhs.base.base.op_ne_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(lhs: Tagged_Map, rhs: Tagged_Map) -> bool {
    lhs.base.base.op_ne_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_e066(lhs: Tagged_Object, rhs: Tagged_HeapObject) -> bool { lhs.base.op_ne_1_usize(rhs.base) }

#[inline(always)]
pub unsafe fn CmpNEImpl_2325(lhs: Tagged_Object, rhs: Tagged_JSObject) -> bool { lhs.base.op_ne_1_usize(rhs.base.base) }

#[inline(always)]
pub unsafe fn CmpNEImpl_2ff3(lhs: Tagged_Object, rhs: Tagged_Object) -> bool { lhs.base.op_ne_1_usize(rhs.base) }

#[inline(always)]
pub unsafe fn CmpNEImpl_4825(lhs: Tagged_Object, rhs: Tagged_TheHole) -> bool { lhs.base.op_ne_1_usize(rhs.base.base) }

#[inline(always)]
pub unsafe fn CmpNEImpl_0f12(lhs: Tagged_Script, rhs: Tagged_Script) -> bool {
    lhs.base.base.op_ne_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_e774(lhs: Tagged_SharedFunctionInfo, rhs: Tagged_SharedFunctionInfo) -> bool {
    lhs.base.base.op_ne_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref(lhs: Tagged_Smi, rhs: Tagged_Smi) -> bool {
    lhs.base.op_ne_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_1989(lhs: Tagged_Symbol, rhs: Tagged_Symbol) -> bool {
    lhs.base.base.op_ne_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_6cc9(lhs: Tagged_Weak_SharedFunctionInfo, rhs: Tagged_MaybeObject) -> bool {
    lhs.base.base.op_ne_0_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_BytecodeNode_ref_01be(lhs: *const BytecodeNode, rhs: *const BytecodeNode) -> bool {
    BytecodeNode::op_ne(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_4ddf(
    lhs: *mut CheckGCedWithMixinInConstructionBeforeInitializerList,
    rhs: *mut rt::c_void,
) -> bool {
    lhs as *mut rt::c_void != rhs
}

#[inline(always)]
pub unsafe fn CmpNEImpl_f64_f64(lhs: f64, rhs: f64) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_f32_f32(lhs: f32, rhs: f32) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_i32_ptr_i32_ptr(lhs: *mut i32, rhs: *mut i32) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_isize_ptr_isize_ptr(lhs: *mut isize, rhs: *mut isize) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_i16_i16(lhs: i16, rhs: i16) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn base_CmpNEImpl_i8_i8_i8_i8_425_0e18c(lhs: i8, rhs: i8) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_u8_u8(lhs: u8, rhs: u8) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_u32_usize(lhs: u32, rhs: usize) -> bool { lhs as usize != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_usize_ptr_usize_ptr(lhs: *mut usize, rhs: *mut usize) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_Status_Status(lhs: Module_Status, rhs: Module_Status) -> bool { lhs as i32 != rhs as i32 }

#[inline(always)]
pub unsafe fn CmpNEImpl_2778(
    lhs: ScriptCompiler_CachedData_CompatibilityCheckResult,
    rhs: ScriptCompiler_CachedData_CompatibilityCheckResult,
) -> bool {
    lhs as i32 != rhs as i32
}

#[inline(always)]
pub unsafe fn CmpNEImpl_AllocationSpace_AllocationSpace(lhs: AllocationSpace, rhs: AllocationSpace) -> bool {
    lhs as i32 != rhs as i32
}

#[inline(always)]
pub unsafe fn CmpNEImpl_NormalPage_ptr_NormalPage_ptr(lhs: *mut NormalPage, rhs: *mut NormalPage) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_Space_ptr_BaseSpace_ptr(lhs: *mut Space, rhs: *mut BaseSpace) -> bool {
    lhs as *mut BaseSpace != rhs
}

#[inline(always)]
pub unsafe fn CmpNEImpl_Variable_ptr_Variable_ptr(lhs: *mut Variable, rhs: *mut Variable) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_BasicBlock_ptr_BasicBlock_ptr(lhs: *mut BasicBlock, rhs: *mut BasicBlock) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_9da8(
    lhs: *mut *mut InstructionScheduler_ScheduleGraphNode,
    rhs: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> bool {
    lhs != rhs
}

#[inline(always)]
pub unsafe fn CmpNEImpl_Node_ptr_ptr_Node_ptr_ptr(lhs: *mut *mut Node, rhs: *mut *mut Node) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_Error_Error(lhs: Error, rhs: Error) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_NativeModule_ptr_ec20(lhs: *mut NativeModule, rhs: *mut NativeModule) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_fn_fn(
    lhs: Option<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>,
    rhs: Option<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>,
) -> bool {
    rt::fn_address(lhs) != rt::fn_address(rhs)
}

#[inline(always)]
pub unsafe fn CmpLEImpl_f64_i32(lhs: f64, rhs: i32) -> bool { lhs <= rhs as f64 }

#[inline(always)]
pub unsafe fn CmpLTImpl_TestClass2_ref_TestClass2_ref(lhs: TestClass2, rhs: TestClass2) -> bool { lhs.op_lt(rhs) }

#[inline(always)]
pub unsafe fn CmpLTImpl_u8_usize(lhs: u8, rhs: usize) -> bool { (lhs as usize) < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_CounterType_CounterType(lhs: CounterType, rhs: CounterType) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_TestEnum1_TestEnum1(lhs: TestEnum1, rhs: TestEnum1) -> bool { (lhs as i32) < rhs as i32 }

#[inline(always)]
pub unsafe fn CmpLTImpl_TestEnum2_TestEnum2(lhs: TestEnum2, rhs: TestEnum2) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_TestEnum3_TestEnum3(lhs: TestEnum3, rhs: TestEnum3) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_TestEnum4_TestEnum4(lhs: TestEnum4, rhs: TestEnum4) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_f32_f32(lhs: f32, rhs: f32) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_i8_i32(lhs: i8, rhs: i32) -> bool { lhs as i32 >= rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_TestEnum4_TestEnum4(lhs: TestEnum4, rhs: TestEnum4) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_TestEnum6_TestEnum6(lhs: TestEnum6, rhs: TestEnum6) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_TestEnum8_TestEnum8(lhs: TestEnum8, rhs: TestEnum8) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_0b24(lhs: MaybeAssignedFlag, rhs: MaybeAssignedFlag) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_f64_f64(lhs: f64, rhs: f64) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_u32_usize(lhs: u32, rhs: usize) -> bool { lhs as usize > rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_u16_u32(lhs: u16, rhs: u32) -> bool { lhs as u32 > rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_TestEnum7_TestEnum7(lhs: TestEnum7, rhs: TestEnum7) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_i8_u8_i8_u8_443_1e514(lhs: i8, rhs: u8) -> bool { lhs >= 0 && lhs as u8 == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_i8_u32_i8_u32_443_3a034(lhs: i8, rhs: u32) -> bool { lhs >= 0 && lhs as u8 as u32 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_TestEnum2(lhs: i32, rhs: TestEnum2) -> bool { lhs >= 0 && lhs as u32 == rhs as u32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_Type(lhs: i32, rhs: BinaryOperationFeedback_Type) -> bool { lhs >= 0 && lhs as u32 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_Field(lhs: i32, rhs: Context_Field) -> bool { lhs >= 0 && lhs as u32 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_isize_u8(lhs: isize, rhs: u8) -> bool { lhs >= 0 && lhs as usize == rhs as usize }

#[inline(always)]
pub unsafe fn CmpEQImpl_isize_usize(lhs: isize, rhs: usize) -> bool { lhs >= 0 && lhs as usize == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i16_u8(lhs: i16, rhs: u8) -> bool { lhs >= 0 && lhs as u16 as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_i16_u16(lhs: i16, rhs: u16) -> bool { lhs >= 0 && lhs as u16 == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_i8_u8_i8_u8_443_bb7f5(lhs: i8, rhs: u8) -> bool { lhs >= 0 && lhs as u8 == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_i8_u32_i8_u32_443_159f4(lhs: i8, rhs: u32) -> bool { lhs >= 0 && lhs as u8 as u32 == rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_i32_u8(lhs: i32, rhs: u8) -> bool { lhs < 0 || (lhs as u32) < rhs as u32 }

#[inline(always)]
pub unsafe fn CmpLTImpl_i8_u32(lhs: i8, rhs: u32) -> bool { lhs < 0 || (lhs as u8 as u32) < rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_isize_u8(lhs: isize, rhs: u8) -> bool { lhs <= 0 || lhs as usize <= rhs as usize }

#[inline(always)]
pub unsafe fn CmpNEImpl_i32_u8(lhs: i32, rhs: u8) -> bool { !CmpEQImpl_i32_u8(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpNEImpl_i32_TestEnum2(lhs: i32, rhs: TestEnum2) -> bool { !CmpEQImpl_i32_TestEnum2(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpGEImpl_i32_u8(lhs: i32, rhs: u8) -> bool { !CmpLTImpl_i32_u8(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpGEImpl_isize_u32(lhs: isize, rhs: u32) -> bool { !CmpLTImpl_isize_u32(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_u8_i32(lhs: u8, rhs: i32) -> bool { CmpEQImpl_i32_u8(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_u8_isize(lhs: u8, rhs: isize) -> bool { CmpEQImpl_isize_u8(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_u8_i16(lhs: u8, rhs: i16) -> bool { CmpEQImpl_i16_u8(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_u8_i8(lhs: u8, rhs: i8) -> bool { base_CmpEQImpl_i8_u8_i8_u8_443_bb7f5(rhs, lhs) }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_u32_i8_u32_i8_455_b004a(lhs: u32, rhs: i8) -> bool {
    base_CmpEQImpl_i8_u32_i8_u32_443_3a034(rhs, lhs)
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_u32_i8_u32_i8_455_50dd4(lhs: u32, rhs: i8) -> bool {
    base_CmpEQImpl_i8_u32_i8_u32_443_159f4(rhs, lhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_u16_i16(lhs: u16, rhs: i16) -> bool { CmpEQImpl_i16_u16(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_TestEnum2_i32(lhs: TestEnum2, rhs: i32) -> bool { CmpEQImpl_i32_TestEnum2(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_Field_i32(lhs: Context_Field, rhs: i32) -> bool { CmpEQImpl_i32_Field(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpNEImpl_TestEnum2_i32(lhs: TestEnum2, rhs: i32) -> bool { CmpNEImpl_i32_TestEnum2(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpLEImpl_u8_i32(lhs: u8, rhs: i32) -> bool { CmpGEImpl_i32_u8(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpLEImpl_u32_isize(lhs: u32, rhs: isize) -> bool { CmpGEImpl_isize_u32(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpGEImpl_u16_i32(lhs: u16, rhs: i32) -> bool { CmpLEImpl_i32_u16(rhs, lhs) }

#[inline(always)]
pub unsafe fn CheckEQImpl_f64_f64(lhs: f64, rhs: f64, msg: *const i8) -> *mut string {
    let cmp = CmpEQImpl_f64_f64(lhs, rhs);
    if cmp { std::ptr::null_mut::<string>() } else { MakeCheckOpString_f64_f64(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckEQImpl_i32_u32(lhs: i32, rhs: u32, msg: *const i8) -> *mut string {
    let cmp = CmpEQImpl_i32_u32(lhs, rhs);
    if cmp { std::ptr::null_mut::<string>() } else { MakeCheckOpString_i32_u32(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckEQImpl_Tagged_Smi_Tagged_Smi(lhs: Tagged_Smi, rhs: Tagged_Smi, msg: *const i8) -> *mut string {
    let cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(lhs, rhs);
    if cmp {
        std::ptr::null_mut::<string>()
    } else {
        MakeCheckOpString_Tagged_Smi_ref_Tagged_Smi_ref(&raw const lhs, &raw const rhs, msg)
    }
}

#[inline(always)]
pub unsafe fn CheckLEImpl_i32_u32(lhs: i32, rhs: u32, msg: *const i8) -> *mut string {
    let cmp = CmpLEImpl_i32_u32(lhs, rhs);
    if cmp { std::ptr::null_mut::<string>() } else { MakeCheckOpString_i32_u32(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckLEImpl_isize_u8(lhs: isize, rhs: u8, msg: *const i8) -> *mut string {
    let cmp = CmpLEImpl_isize_u8(lhs, rhs);
    if cmp { std::ptr::null_mut::<string>() } else { MakeCheckOpString_isize_u8(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckLTImpl_i32_u32(lhs: i32, rhs: u32, msg: *const i8) -> *mut string {
    let cmp = CmpLTImpl_i32_u32(lhs, rhs);
    if cmp { std::ptr::null_mut::<string>() } else { MakeCheckOpString_i32_u32(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckLTImpl_i8_u32(lhs: i8, rhs: u32, msg: *const i8) -> *mut string {
    let cmp = CmpLTImpl_i8_u32(lhs, rhs);
    if cmp { std::ptr::null_mut::<string>() } else { MakeCheckOpString_i8_u32(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckGEImpl_u32_i32(lhs: u32, rhs: i32, msg: *const i8) -> *mut string {
    let cmp = CmpGEImpl_u32_i32(lhs, rhs);
    if cmp { std::ptr::null_mut::<string>() } else { MakeCheckOpString_u32_i32(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckGTImpl_i32_const_i32(lhs: i32, rhs: i32, msg: *const i8) -> *mut string {
    let cmp = CmpGTImpl_i32_i32(lhs, rhs);
    if cmp { std::ptr::null_mut::<string>() } else { MakeCheckOpString_i32_i32(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckGTImpl_u32_i32(lhs: u32, rhs: i32, msg: *const i8) -> *mut string {
    let cmp = CmpGTImpl_u32_i32(lhs, rhs);
    if cmp { std::ptr::null_mut::<string>() } else { MakeCheckOpString_u32_i32(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckGTImpl_usize_i32(lhs: usize, rhs: i32, msg: *const i8) -> *mut string {
    let cmp = CmpGTImpl_usize_i32(lhs, rhs);
    if cmp { std::ptr::null_mut::<string>() } else { MakeCheckOpString_usize_i32(lhs, rhs, msg) }
}
