// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8, ostream};
use crate::include::v8_inspector::V8InspectorSession_EvaluateResult_ResultType;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_value::Value;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, atomic_u32};
use crate::lib::__memory::shared_ptr::{op_eq, shared_ptr};
use crate::lib::__optional::comparison::__Cr_op_eq_T_T_206_2ee73;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_Region_ptr_f53d, __tree_iterator_02cb,
    __tree_node_084e,
};
use crate::lib::__vector::vector::{
    vector_DebugSideTableEntry, vector_JsType, vector_NumberFormatSpan, vector_TestClass1, vector_i32,
};
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::logging::{
    CheckMessageStream, CmpEQImpl_i8_u8_443, CmpGTImpl_i32_i32, MakeCheckOpString_i32_i32, PrintCheckOperand_i32,
    PrintCheckOperand_i8_141, PrintCheckOperand_isize, PrintCheckOperand_u32, PrintCheckOperand_u8,
    PrintCheckOperand_usize, base_CmpEQImpl_i32_T_443_090a5, base_CmpEQImpl_i32_T_443_64a3b,
};
use crate::src::base::region_allocator::RegionAllocator_Region;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::threaded_list::ThreadedListBase_Iterator_;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::builtins::copies::src::base::logging::CmpLTImpl_isize_u32;
use crate::src::codegen::tnode::{Int32T, TNode, TNode_Number};
use crate::src::common::globals::{LanguageMode, PtrComprCageBase};
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
use crate::src::compiler::backend::register_allocator_verifier::Assessment;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcode_Value;
use crate::src::copies::base::logging::{
    CmpGEImpl_u32_i32, CmpGTImpl_u32_i32, CmpGTImpl_usize_i32, CmpLEImpl_i32_u16, CmpLEImpl_i32_u32, CmpLTImpl_i32_u32,
};
use crate::src::flags::flags::FlagValue;
use crate::src::flags::flags_impl::Flag;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::spaces::Space;
use crate::src::interpreter::bytecode_node::BytecodeNode;
use crate::src::objects::contexts::Context_Field;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::map::Map;
use crate::src::objects::objects::op_shl_Tagged_Object;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_ReadOnly_FixedArray, Tagged_ReadOnly_TheHole,
    Tagged_ReadOnly_Undefined, Tagged_Smi, Tagged_Union_JSArrayBuffer_Undefined, Weak, internal_Tagged_351e1,
    internal_Tagged_91371, internal_Tagged_c3d49,
};
use crate::src::objects::union::Union_Smi_b316;
use crate::src::roots::roots::RootIndex;
use crate::src::snapshot::code_serializer::SerializedCodeData_SourceHash;
use crate::src::utils::boxed_float::Float32;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::value_type::{CanonicalTypeIndex, HeapType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::test_::common::copies::src::base::logging::CmpEQImpl_f64_f64;
use crate::test_::common::value_helper::FloatCompareWrapper;
use crate::test_::shared::copies::src::base::logging::{CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref, CmpEQImpl_i32_u8};
use crate::test_::unittests::base::logging_unittest::{
    TestClass1, TestClass2, TestEnum1, TestEnum2, TestEnum4, TestEnum6, TestEnum7, TestEnum8,
};
use crate::test_::unittests::base::threaded_list_unittest::{ThreadedListTestNode, ThreadedListTestNode_OtherTraits};
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState;
use crate::test_::unittests::copies::lib::__optional::comparison::{op_eq_FakeH1_FakeH1_0, op_eq_FakeH2_FakeH2_0};
use crate::test_::unittests::copies::lib::__vector::comparison::{
    op_eq_9f9b, op_eq_NumberFormatSpan_bf6a, op_eq_TestClass1_allocator_TestClass1, op_eq_u8_allocator_u8,
};
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::CheckGCedWithMixinInConstructionBeforeInitializerList;
use crate::test_::unittests::objects::swiss_name_dictionary_infra::{FakeH1, FakeH2};
use crate::test_::unittests::sandbox::pointer_table_unittest::DummyAddress;
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::WasmValWrapper;

pub unsafe fn PrintToString_f64(ret: *mut basic_string<i8>, ts: *mut f64) {
    rt::local!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_f64(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

pub unsafe fn PrintToString_Tagged_Smi(ret: *mut basic_string<i8>, ts: *mut Tagged_Smi) {
    rt::local!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    op_shl_Tagged_Object(oss as *mut ostream, Tagged_Object::new_TaggedImpl_1_usize((*ts).base));
    ostringstream::str__const(ret, oss as *const ostringstream);
}

/// Define PrintCheckOperand<T> for each T which defines operator<< for ostream,
/// except types explicitly specialized below.
pub unsafe fn PrintCheckOperand_f64(ret: *mut basic_string<i8>, mut val: f64) { PrintToString_f64(ret, &raw mut val); }

pub unsafe fn PrintCheckOperand_Tagged_Smi(ret: *mut basic_string<i8>, mut val: Tagged_Smi) {
    PrintToString_Tagged_Smi(ret, &raw mut val);
}

/// Build the error message string.  This is separate from the "Impl"
/// function template because it is not performance critical and so can
/// be out of line, while the "Impl" code should be inline. Caller
/// takes ownership of the returned string.
#[inline(never)]
pub unsafe fn MakeCheckOpString_Tagged_Smi_ref_Tagged_Smi_ref(
    lhs: *const Tagged_Smi,
    rhs: *const Tagged_Smi,
    msg: *const i8,
) -> *mut basic_string<i8> {
    let kLhsIsPrintable = true;
    let kRhsIsPrintable = true;
    rt::local!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        rt::local!(tmp_lhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(tmp_lhs_str);
        rt::local!(tmp_rhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(tmp_rhs_str);
        {
            rt::temp!(t_1, basic_string<i8>);
            PrintCheckOperand_Tagged_Smi(t_1.p(), *lhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_lhs_str, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            PrintCheckOperand_Tagged_Smi(t_2.p(), *rhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_rhs_str, t_2.live());
        }
        let lhs_str: basic_string_view<i8, char_traits_i8> = if kLhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_lhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let rhs_str: basic_string_view<i8, char_traits_i8> = if kRhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_rhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= kMaxInlineLength {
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
    let p_3 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_f64_f64(lhs: f64, rhs: f64, msg: *const i8) -> *mut basic_string<i8> {
    let kLhsIsPrintable = true;
    let kRhsIsPrintable = true;
    rt::local!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        rt::local!(tmp_lhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(tmp_lhs_str);
        rt::local!(tmp_rhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(tmp_rhs_str);
        {
            rt::temp!(t_1, basic_string<i8>);
            PrintCheckOperand_f64(t_1.p(), lhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_lhs_str, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            PrintCheckOperand_f64(t_2.p(), rhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_rhs_str, t_2.live());
        }
        let lhs_str: basic_string_view<i8, char_traits_i8> = if kLhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_lhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let rhs_str: basic_string_view<i8, char_traits_i8> = if kRhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_rhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= kMaxInlineLength {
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
    let p_3 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_i32_u32(lhs: i32, rhs: u32, msg: *const i8) -> *mut basic_string<i8> {
    let kLhsIsPrintable = true;
    let kRhsIsPrintable = true;
    rt::local!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        rt::local!(tmp_lhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(tmp_lhs_str);
        rt::local!(tmp_rhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(tmp_rhs_str);
        {
            rt::temp!(t_1, basic_string<i8>);
            PrintCheckOperand_i32(t_1.p(), lhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_lhs_str, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            PrintCheckOperand_u32(t_2.p(), rhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_rhs_str, t_2.live());
        }
        let lhs_str: basic_string_view<i8, char_traits_i8> = if kLhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_lhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let rhs_str: basic_string_view<i8, char_traits_i8> = if kRhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_rhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= kMaxInlineLength {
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
    let p_3 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_isize_u8(lhs: isize, rhs: u8, msg: *const i8) -> *mut basic_string<i8> {
    let kLhsIsPrintable = true;
    let kRhsIsPrintable = true;
    rt::local!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        rt::local!(tmp_lhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(tmp_lhs_str);
        rt::local!(tmp_rhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(tmp_rhs_str);
        {
            rt::temp!(t_1, basic_string<i8>);
            PrintCheckOperand_isize(t_1.p(), lhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_lhs_str, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            PrintCheckOperand_u8(t_2.p(), rhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_rhs_str, t_2.live());
        }
        let lhs_str: basic_string_view<i8, char_traits_i8> = if kLhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_lhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let rhs_str: basic_string_view<i8, char_traits_i8> = if kRhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_rhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= kMaxInlineLength {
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
    let p_3 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_i8_u32(lhs: i8, rhs: u32, msg: *const i8) -> *mut basic_string<i8> {
    let kLhsIsPrintable = true;
    let kRhsIsPrintable = true;
    rt::local!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        rt::local!(tmp_lhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(tmp_lhs_str);
        rt::local!(tmp_rhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(tmp_rhs_str);
        {
            rt::temp!(t_1, basic_string<i8>);
            PrintCheckOperand_i8_141(t_1.p(), lhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_lhs_str, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            PrintCheckOperand_u32(t_2.p(), rhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_rhs_str, t_2.live());
        }
        let lhs_str: basic_string_view<i8, char_traits_i8> = if kLhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_lhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let rhs_str: basic_string_view<i8, char_traits_i8> = if kRhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_rhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= kMaxInlineLength {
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
    let p_3 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_u32_i32(lhs: u32, rhs: i32, msg: *const i8) -> *mut basic_string<i8> {
    let kLhsIsPrintable = true;
    let kRhsIsPrintable = true;
    rt::local!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        rt::local!(tmp_lhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(tmp_lhs_str);
        rt::local!(tmp_rhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(tmp_rhs_str);
        {
            rt::temp!(t_1, basic_string<i8>);
            PrintCheckOperand_u32(t_1.p(), lhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_lhs_str, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            PrintCheckOperand_i32(t_2.p(), rhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_rhs_str, t_2.live());
        }
        let lhs_str: basic_string_view<i8, char_traits_i8> = if kLhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_lhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let rhs_str: basic_string_view<i8, char_traits_i8> = if kRhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_rhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= kMaxInlineLength {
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
    let p_3 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_usize_i32(lhs: usize, rhs: i32, msg: *const i8) -> *mut basic_string<i8> {
    let kLhsIsPrintable = true;
    let kRhsIsPrintable = true;
    rt::local!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        rt::local!(tmp_lhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(tmp_lhs_str);
        rt::local!(tmp_rhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(tmp_rhs_str);
        {
            rt::temp!(t_1, basic_string<i8>);
            PrintCheckOperand_usize(t_1.p(), lhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_lhs_str, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            PrintCheckOperand_i32(t_2.p(), rhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_rhs_str, t_2.live());
        }
        let lhs_str: basic_string_view<i8, char_traits_i8> = if kLhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_lhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let rhs_str: basic_string_view<i8, char_traits_i8> = if kRhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_rhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= kMaxInlineLength {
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
    let p_3 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(always)]
pub unsafe fn CmpEQImpl_b641(
    lhs: __map_iterator<__tree_iterator_02cb>,
    rhs: __map_iterator<__tree_iterator_02cb>,
) -> bool {
    __Cr_op_eq_T_T_414b9::<InstructionOperand, *mut Assessment, __tree_node_084e>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_acbd(
    lhs: *const __Cr_optional_15d95<internal_Tagged_c3d49<Map>>,
    rhs: *const internal_Tagged_c3d49<Map>,
) -> bool {
    __Cr_op_eq_T_T_206_2ee73::<Map>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_FakeH1Opt_ref_FakeH1Opt_ref(
    lhs: *const __Cr_optional_15d95<FakeH1>,
    rhs: *const __Cr_optional_15d95<FakeH1>,
) -> bool {
    op_eq_FakeH1_FakeH1_0(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_FakeH2Opt_ref_FakeH2Opt_ref(
    lhs: *const __Cr_optional_15d95<FakeH2>,
    rhs: *const __Cr_optional_15d95<FakeH2>,
) -> bool {
    op_eq_FakeH2_FakeH2_0(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_3d43(lhs: shared_ptr<WasmWrapperHandle>, rhs: shared_ptr<WasmWrapperHandle>) -> bool {
    op_eq::<WasmWrapperHandle>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_string_ref_i8_ptr(lhs: *const basic_string<i8>, rhs: *mut i8) -> bool {
    op_eq_i8_char_traits_i8_allocator_i8(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_string_ref_const_i8_ptr(lhs: *const basic_string<i8>, rhs: *const i8) -> bool {
    op_eq_i8_char_traits_i8_allocator_i8(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_string_view_ref_string_ref(
    lhs: basic_string_view<i8, char_traits_i8>,
    rhs: *const basic_string<i8>,
) -> bool {
    op_eq_i8_char_traits_i8_1(lhs, <basic_string<i8>>::to_string_view(rhs))
}

#[inline(always)]
pub unsafe fn CmpEQImpl_vector_i32_ref_vector_i32_ref(lhs: *const vector_i32, rhs: *const vector_i32) -> bool {
    crate::lib::__vector::comparison::op_eq::<i32>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_vector_u8_ref_vector_u8_ref(lhs: *const vector_JsType, rhs: *const vector_JsType) -> bool {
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
pub unsafe fn CmpEQImpl_Local_Value_ref_Local_Value_ref(lhs: *const Local<Value>, rhs: *const Local<Value>) -> bool {
    Local::<Value>::op_eq::<Value>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Maybe_i32_ref_Maybe_i32_ref(lhs: *const Maybe<i32>, rhs: *const Maybe<i32>) -> bool {
    Maybe::<i32>::op_eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Iterator__ref_Iterator__ref(
    lhs: ThreadedListBase_Iterator_<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>,
    rhs: ThreadedListBase_Iterator_<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>,
) -> bool {
    lhs.op_eq(rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_acac(
    lhs: base_Vector_d161b<DebugSideTable_Entry_Value>,
    rhs: base_Vector_d161b<DebugSideTable_Entry_Value>,
) -> bool {
    lhs.op_eq_Vector_const_Value_ref(rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Vector_u8_ref_Vector_u8_ref(lhs: base_Vector_02473<u8>, rhs: base_Vector_02473<u8>) -> bool {
    lhs.base_op_eq_T_const_6c55f(rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TestClass1_ref_TestClass1_ref(lhs: TestClass1, rhs: TestClass1) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_TestClass2_ref_TestClass1_ref(lhs: TestClass2, rhs: TestClass1) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_Ptr_ref_Ptr_ref(
    lhs: *const CppGCManaged_Ptr<NativeModule>,
    rhs: CppGCManaged_Ptr<NativeModule>,
) -> bool {
    CppGCManaged_Ptr::<NativeModule>::op_eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_DummyAddress_ref_usize(lhs: *const DummyAddress, rhs: usize) -> bool {
    DummyAddress::to_usize(lhs) == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_FeedbackSlot_ref_f50c(lhs: FeedbackSlot, rhs: FeedbackSlot) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_FlagValue_bool_ref_bool(lhs: FlagValue<bool>, rhs: bool) -> bool { lhs.to_bool() == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_FlagValue_i32_ref_i32(lhs: FlagValue<i32>, rhs: i32) -> bool { lhs.to_i32() == rhs }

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
pub unsafe fn CmpEQImpl_b471(lhs: Tagged_HeapObject, rhs: Tagged_HeapObject) -> bool { lhs.base.op_eq::<1>(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_e672(lhs: Tagged_HeapObject, rhs: Tagged_Object) -> bool { lhs.base.op_eq::<1>(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_c039(lhs: Tagged_HeapObject, rhs: Tagged_ReadOnly_Undefined) -> bool {
    lhs.base.op_eq::<1>(rhs.base.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_d221(lhs: Tagged_Object, rhs: Tagged_HeapObject) -> bool { lhs.base.op_eq::<1>(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_b0b8(lhs: Tagged_Object, rhs: Tagged_ReadOnly_TheHole) -> bool {
    lhs.base.op_eq::<1>(rhs.base.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_9a16(
    lhs: Tagged_ReadOnly_FixedArray,
    rhs: internal_Tagged_351e1<Union_Smi_b316, Tagged_Object>,
) -> bool {
    lhs.base.base.base.op_eq::<1>(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_6b82(lhs: Tagged_ReadOnly_Undefined, rhs: Tagged_Object) -> bool {
    lhs.base.base.base.op_eq::<1>(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Smi_ref_58df(
    lhs: Tagged_Smi,
    rhs: internal_Tagged_351e1<Union_Smi_b316, Tagged_Object>,
) -> bool {
    lhs.base.op_eq::<1>(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_e87b(lhs: FloatCompareWrapper<f64>, rhs: FloatCompareWrapper<f64>) -> bool {
    lhs.op_eq_FloatCompareWrapper_f64_ref(rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_90ae(lhs: FloatCompareWrapper<f32>, rhs: FloatCompareWrapper<f32>) -> bool { lhs.op_eq(rhs) }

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
pub unsafe fn CmpEQImpl_9569(lhs: WasmDetectedFeatures, rhs: WasmDetectedFeatures) -> bool {
    lhs.base.op_eq_EnumSet_WasmDetectedFeature_usize_ref(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_f64_FlagValue_f64_ref(lhs: f64, rhs: FlagValue<f64>) -> bool { lhs == rhs.to_f64() }

#[inline(always)]
pub unsafe fn CmpEQImpl_f64_f32(lhs: f64, rhs: f32) -> bool { lhs == rhs as f64 }

#[inline(always)]
pub unsafe fn CmpEQImpl_f64_isize(lhs: f64, rhs: isize) -> bool { lhs == rhs as f64 }

#[inline(always)]
pub unsafe fn CmpEQImpl_f32_i32(lhs: f32, rhs: i32) -> bool { lhs == rhs as f32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_FlagValue_i32_ref(lhs: i32, rhs: FlagValue<i32>) -> bool { lhs == rhs.to_i32() }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_i8(lhs: i32, rhs: i8) -> bool { lhs == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_i64_isize(lhs: i64, rhs: isize) -> bool { lhs == rhs as i64 }

#[inline(always)]
pub unsafe fn CmpEQImpl_i16_i32(lhs: i16, rhs: i32) -> bool { lhs as i32 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i16_i16(lhs: i16, rhs: i16) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_mutrtcvoid_02e0(lhs: *mut rt::c_void, rhs: FlagValue<*const i8>) -> bool {
    rhs.to_i8_ptr().is_null()
}

#[inline(always)]
pub unsafe fn CmpEQImpl_mutrtcvoid_Flag_ptr(lhs: *mut rt::c_void, rhs: *mut Flag) -> bool { rhs.is_null() }

#[inline(always)]
pub unsafe fn CmpEQImpl_u8_u32(lhs: u8, rhs: u32) -> bool { lhs as u32 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_u8_usize(lhs: u8, rhs: usize) -> bool { lhs as usize == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_u32_atomic_u32_ref(lhs: u32, rhs: *const atomic_u32) -> bool {
    lhs == <__Cr___atomic_base_65f19<u32>>::to_u32(&raw const (*rhs).base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_u32_FlagValue_u32_ref(lhs: u32, rhs: FlagValue<u32>) -> bool { lhs == rhs.to_u32() }

#[inline(always)]
pub unsafe fn CmpEQImpl_u32_u16(lhs: u32, rhs: u16) -> bool { lhs == rhs as u32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_usize_u8(lhs: usize, rhs: u8) -> bool { lhs == rhs as usize }

#[inline(always)]
pub unsafe fn CmpEQImpl_LanguageMode_LanguageMode(lhs: LanguageMode, rhs: LanguageMode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_RootIndex_RootIndex(lhs: RootIndex, rhs: RootIndex) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Value_u16(lhs: IrOpcode_Value, rhs: u16) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_Node_ptr_TNode_Number_ref(lhs: *mut Node, rhs: TNode_Number) -> bool {
    lhs == rhs.to_Node_ptr()
}

#[inline(always)]
pub unsafe fn CmpEQImpl_ResultType_ResultType(
    lhs: V8InspectorSession_EvaluateResult_ResultType,
    rhs: V8InspectorSession_EvaluateResult_ResultType,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpNEImpl_const_i8_ptr_const_i8_ptr(lhs: *const i8, rhs: *const i8) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_2600(
    lhs: __map_iterator<__tree_iterator_02cb>,
    rhs: __map_iterator<__tree_iterator_02cb>,
) -> bool {
    __Cr_op_ne_T_T_c0603::<InstructionOperand, *mut Assessment, __tree_node_084e>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_8ba2(
    lhs: __tree_const_iterator_Region_ptr_f53d,
    rhs: __tree_const_iterator_Region_ptr_f53d,
) -> bool {
    __Cr_op_ne_T_T_76893::<
        *mut RegionAllocator_Region,
        __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
    >(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_f8f3(lhs: shared_ptr<WasmWrapperHandle>, rhs: shared_ptr<WasmWrapperHandle>) -> bool {
    !op_eq::<WasmWrapperHandle>(lhs, rhs)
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
pub unsafe fn CmpNEImpl_TNode_Int32T_ref_5266(lhs: TNode<Int32T>, rhs: TNode<Int32T>) -> bool {
    lhs.to_Node_ptr() != rhs.to_Node_ptr()
}

#[inline(always)]
pub unsafe fn CmpNEImpl_b115(lhs: Tagged_HeapObject, rhs: Tagged_HeapObject) -> bool { lhs.base.op_ne::<1>(rhs.base) }

#[inline(always)]
pub unsafe fn CmpNEImpl_1dff(
    lhs: internal_Tagged_c3d49<JSArrayBuffer>,
    rhs: Tagged_Union_JSArrayBuffer_Undefined,
) -> bool {
    lhs.base.base.op_ne::<1>(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_e066(lhs: Tagged_Object, rhs: Tagged_HeapObject) -> bool { lhs.base.op_ne::<1>(rhs.base) }

#[inline(always)]
pub unsafe fn CmpNEImpl_2ff3(lhs: Tagged_Object, rhs: Tagged_Object) -> bool { lhs.base.op_ne::<1>(rhs.base) }

#[inline(always)]
pub unsafe fn CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref(lhs: Tagged_Smi, rhs: Tagged_Smi) -> bool {
    lhs.base.op_ne::<1>(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_6cc9(lhs: internal_Tagged_91371<Weak<SharedFunctionInfo>>, rhs: Tagged_MaybeObject) -> bool {
    lhs.base.base.op_ne::<0>(rhs.base)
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
pub unsafe fn CmpNEImpl_i16_i16(lhs: i16, rhs: i16) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_u8_u8(lhs: u8, rhs: u8) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_u32_usize(lhs: u32, rhs: usize) -> bool { lhs as usize != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_Space_ptr_BaseSpace_ptr(lhs: *mut Space, rhs: *mut BaseSpace) -> bool {
    lhs as *mut BaseSpace != rhs
}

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
pub unsafe fn CmpLTImpl_TestEnum1_TestEnum1(lhs: TestEnum1, rhs: TestEnum1) -> bool { (lhs as i32) < rhs as i32 }

#[inline(always)]
pub unsafe fn CmpLTImpl_TestEnum2_TestEnum2(lhs: TestEnum2, rhs: TestEnum2) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_TestEnum4_TestEnum4(lhs: TestEnum4, rhs: TestEnum4) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_f32_f32(lhs: f32, rhs: f32) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_i8_i32(lhs: i8, rhs: i32) -> bool { lhs as i32 >= rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_TestEnum6_TestEnum6(lhs: TestEnum6, rhs: TestEnum6) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_TestEnum8_TestEnum8(lhs: TestEnum8, rhs: TestEnum8) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_f64_f64(lhs: f64, rhs: f64) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_u32_usize(lhs: u32, rhs: usize) -> bool { lhs as usize > rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_u16_u32(lhs: u16, rhs: u32) -> bool { lhs as u32 > rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_TestEnum7_TestEnum7(lhs: TestEnum7, rhs: TestEnum7) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_TestEnum2(lhs: i32, rhs: TestEnum2) -> bool { lhs >= 0 && lhs as u32 == rhs as u32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_isize_u8(lhs: isize, rhs: u8) -> bool { lhs >= 0 && lhs as usize == rhs as usize }

#[inline(always)]
pub unsafe fn CmpEQImpl_isize_usize(lhs: isize, rhs: usize) -> bool { lhs >= 0 && lhs as usize == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i16_u8(lhs: i16, rhs: u8) -> bool { lhs >= 0 && lhs as u16 as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_i16_u16(lhs: i16, rhs: u16) -> bool { lhs >= 0 && lhs as u16 == rhs }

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
pub unsafe fn CmpEQImpl_u8_i8(lhs: u8, rhs: i8) -> bool { CmpEQImpl_i8_u8_443(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_u16_i16(lhs: u16, rhs: i16) -> bool { CmpEQImpl_i16_u16(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_TestEnum2_i32(lhs: TestEnum2, rhs: i32) -> bool { CmpEQImpl_i32_TestEnum2(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_Field_i32(lhs: Context_Field, rhs: i32) -> bool { base_CmpEQImpl_i32_T_443_090a5(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpNEImpl_TestEnum2_i32(lhs: TestEnum2, rhs: i32) -> bool { CmpNEImpl_i32_TestEnum2(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpLEImpl_u8_i32(lhs: u8, rhs: i32) -> bool { CmpGEImpl_i32_u8(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpLEImpl_u32_isize(lhs: u32, rhs: isize) -> bool { CmpGEImpl_isize_u32(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpGEImpl_u16_i32(lhs: u16, rhs: i32) -> bool { CmpLEImpl_i32_u16(rhs, lhs) }

#[inline(always)]
pub unsafe fn CheckEQImpl_f64_f64(lhs: f64, rhs: f64, msg: *const i8) -> *mut basic_string<i8> {
    let cmp = CmpEQImpl_f64_f64(lhs, rhs);
    if cmp { std::ptr::null_mut::<basic_string<i8>>() } else { MakeCheckOpString_f64_f64(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckEQImpl_i32_u32(lhs: i32, rhs: u32, msg: *const i8) -> *mut basic_string<i8> {
    let cmp = base_CmpEQImpl_i32_T_443_64a3b(lhs, rhs);
    if cmp { std::ptr::null_mut::<basic_string<i8>>() } else { MakeCheckOpString_i32_u32(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckEQImpl_Tagged_Smi_Tagged_Smi(
    lhs: Tagged_Smi,
    rhs: Tagged_Smi,
    msg: *const i8,
) -> *mut basic_string<i8> {
    let cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(lhs, rhs);
    if cmp {
        std::ptr::null_mut::<basic_string<i8>>()
    } else {
        MakeCheckOpString_Tagged_Smi_ref_Tagged_Smi_ref(&raw const lhs, &raw const rhs, msg)
    }
}

#[inline(always)]
pub unsafe fn CheckLEImpl_i32_u32(lhs: i32, rhs: u32, msg: *const i8) -> *mut basic_string<i8> {
    let cmp = CmpLEImpl_i32_u32(lhs, rhs);
    if cmp { std::ptr::null_mut::<basic_string<i8>>() } else { MakeCheckOpString_i32_u32(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckLEImpl_isize_u8(lhs: isize, rhs: u8, msg: *const i8) -> *mut basic_string<i8> {
    let cmp = CmpLEImpl_isize_u8(lhs, rhs);
    if cmp { std::ptr::null_mut::<basic_string<i8>>() } else { MakeCheckOpString_isize_u8(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckLTImpl_i32_u32(lhs: i32, rhs: u32, msg: *const i8) -> *mut basic_string<i8> {
    let cmp = CmpLTImpl_i32_u32(lhs, rhs);
    if cmp { std::ptr::null_mut::<basic_string<i8>>() } else { MakeCheckOpString_i32_u32(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckLTImpl_i8_u32(lhs: i8, rhs: u32, msg: *const i8) -> *mut basic_string<i8> {
    let cmp = CmpLTImpl_i8_u32(lhs, rhs);
    if cmp { std::ptr::null_mut::<basic_string<i8>>() } else { MakeCheckOpString_i8_u32(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckGEImpl_u32_i32(lhs: u32, rhs: i32, msg: *const i8) -> *mut basic_string<i8> {
    let cmp = CmpGEImpl_u32_i32(lhs, rhs);
    if cmp { std::ptr::null_mut::<basic_string<i8>>() } else { MakeCheckOpString_u32_i32(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckGTImpl_i32_const_i32(lhs: i32, rhs: i32, msg: *const i8) -> *mut basic_string<i8> {
    let cmp = CmpGTImpl_i32_i32(lhs, rhs);
    if cmp { std::ptr::null_mut::<basic_string<i8>>() } else { MakeCheckOpString_i32_i32(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckGTImpl_u32_i32(lhs: u32, rhs: i32, msg: *const i8) -> *mut basic_string<i8> {
    let cmp = CmpGTImpl_u32_i32(lhs, rhs);
    if cmp { std::ptr::null_mut::<basic_string<i8>>() } else { MakeCheckOpString_u32_i32(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn CheckGTImpl_usize_i32(lhs: usize, rhs: i32, msg: *const i8) -> *mut basic_string<i8> {
    let cmp = CmpGTImpl_usize_i32(lhs, rhs);
    if cmp { std::ptr::null_mut::<basic_string<i8>>() } else { MakeCheckOpString_usize_i32(lhs, rhs, msg) }
}
