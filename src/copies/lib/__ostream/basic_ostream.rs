//===---------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ostream/basic_ostream.h

use crate::copies::lib::__locale_dir::num::num_put_i8;
use crate::imports::getloc;
use crate::lib::__iterator::ostreambuf_iterator::ostreambuf_iterator_i8;
use crate::lib::__locale_dir::ctype::ctype_i8;
use crate::lib::__locale_dir::locale::{locale, use_facet_ctype_i8, use_facet_num_put_i8};
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream, ostream_sentry,
};
use crate::lib::bitset::bitset_8;
use crate::lib::iomanip::__iom_t5;
use crate::lib::ios::{ios, ios_base};
use crate::lib::sstream::ostringstream;
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use crate::src::base::enum_set::{
    UseRepresentationSet, ValueRepresentationSet, op_shl_UseRepresentation_i8, op_shl_ValueRepresentation_i8,
};
use crate::src::compiler::backend::instruction::{
    Instruction, InstructionOperand, InstructionSequence, PrintableInstructionBlock, op_shl_InstructionOperand_ref,
    op_shl_InstructionSequence_ref, op_shl_Instruction_ref, op_shl_PrintableInstructionBlock_ref,
};
use crate::src::compiler::backend::register_allocator::LifetimePosition;
use crate::src::compiler::heap_refs::{
    AccessMode, ContextRef, FeedbackCellRef, FeedbackVectorRef, FunctionTemplateInfoRef, JSObjectRef, MapRef, NameRef,
    ObjectData, PropertyCellRef, SharedFunctionInfoRef, StringRef,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::schedule::{BasicBlock, BasicBlock_Id, Schedule, op_shl_BasicBlock_ref, op_shl_Schedule_ref};
use crate::src::compiler::turbofan_graph_visualizer::{AsRPO, op_shl_AsRPO_ref};
use crate::src::copies::lib::__type_traits::make_unsigned::{__to_unsigned_like_i16, __to_unsigned_like_u16};
use crate::src::copies::lib::iomanip::op_shl_i8_char_traits_i8;
use crate::src::flags::flags::{FlagError, op_shl};
use crate::src::flags::flags_impl::FlagName;
use crate::src::handles::handles::{
    DirectHandle_PropertyCell, DirectHandle_String_, Handle_7125, Handle_Code, Handle_JSObject, op_shl_882c,
    op_shl_Code, op_shl_JSObject, op_shl_PropertyCell, op_shl_String_,
};
use crate::src::maglev::maglev_graph_labeller::{
    PrintNode, PrintNodeBrief, PrintNodeLabel, op_shl_PrintNodeBrief_ref, op_shl_PrintNodeLabel_ref,
};
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector_UntaggingKind;
use crate::src::maglev::maglev_range::Range;
use crate::src::objects::objects::{Brief, op_shl_Tagged_Object};
use crate::src::objects::property::op_shl_Representation_ref;
use crate::src::objects::property_details::Representation;
use crate::src::objects::shared_function_info::SharedFunctionInfo_Inlineability;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_String_};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::WasmModule;

impl ostream {
    #[inline]
    pub unsafe fn __put_num_integer_promote_i16(this: *mut Self, __value: i16) -> *mut Self {
        let mut s = ostream_sentry::new(this);
        let ___s = rt::guard(&raw mut s);
        if ostream_sentry::to_bool(&raw const s) {
            let flags: u32 = ios_base::flags_const(rt::virtual_base::<Self, ios_base>(this, -3)) & ios_base::basefield;
            let facet: *const num_put_i8 = {
                rt::temp!(t_1, locale);
                getloc(t_1.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                use_facet_num_put_i8(t_1.live())
            };
            if num_put_i8::put_isize(
                facet,
                ostreambuf_iterator_i8::__Cr_new_ostream_ref_ad9a7(this),
                rt::virtual_base::<Self, ios_base>(this, -3),
                ios::fill_const(rt::virtual_base::<Self, ios>(this, -3)),
                if flags == ios_base::oct || flags == ios_base::hex {
                    __to_unsigned_like_i16(__value) as isize
                } else {
                    __value as isize
                },
            )
            .__Cr_failed_const_2c0d6()
            {
                ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::badbit | ios_base::failbit);
            }
        }
        this
    }

    #[inline]
    pub unsafe fn __put_num_integer_promote_u16(this: *mut Self, __value: u16) -> *mut Self {
        let mut s = ostream_sentry::new(this);
        let ___s = rt::guard(&raw mut s);
        if ostream_sentry::to_bool(&raw const s) {
            let flags: u32 = ios_base::flags_const(rt::virtual_base::<Self, ios_base>(this, -3)) & ios_base::basefield;
            let facet: *const num_put_i8 = {
                rt::temp!(t_1, locale);
                getloc(t_1.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                use_facet_num_put_i8(t_1.live())
            };
            if num_put_i8::put_usize(
                facet,
                ostreambuf_iterator_i8::__Cr_new_ostream_ref_ad9a7(this),
                rt::virtual_base::<Self, ios_base>(this, -3),
                ios::fill_const(rt::virtual_base::<Self, ios>(this, -3)),
                if flags == ios_base::oct || flags == ios_base::hex {
                    __to_unsigned_like_u16(__value) as usize
                } else {
                    __value as usize
                },
            )
            .__Cr_failed_const_2c0d6()
            {
                ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::badbit | ios_base::failbit);
            }
        }
        this
    }

    pub unsafe fn op_shl_i16(this: *mut Self, __n: i16) -> *mut Self { Self::__put_num_integer_promote_i16(this, __n) }

    pub unsafe fn op_shl_u16(this: *mut Self, __n: u16) -> *mut Self { Self::__put_num_integer_promote_u16(this, __n) }

    pub unsafe fn op_shl_f32(this: *mut Self, __n: f32) -> *mut Self { Self::op_shl_f64(this, __n as f64) }

    pub unsafe fn put(this: *mut Self, __c: i8) -> *mut Self {
        let mut s = ostream_sentry::new(this);
        let ___s = rt::guard(&raw mut s);
        if ostream_sentry::to_bool(&raw const s) {
            let mut o = ostreambuf_iterator_i8::__Cr_new_ostream_ref_ad9a7(this);
            ostreambuf_iterator_i8::op_assign(ostreambuf_iterator_i8::op_deref(&raw mut o), __c);
            if o.__Cr_failed_const_2c0d6() {
                ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::badbit);
            }
        }
        this
    }

    pub unsafe fn write(this: *mut Self, __s: *const i8, __n: isize) -> *mut Self {
        let mut sen = ostream_sentry::new(this);
        let ___sen = rt::guard(&raw mut sen);
        if ostream_sentry::to_bool(&raw const sen) && __n != 0 {
            if streambuf::sputn(ios::rdbuf(rt::virtual_base::<Self, ios>(this, -3)), __s, __n) != __n {
                ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::badbit);
            }
        }
        this
    }
}

#[inline]
pub unsafe fn endl_i8_char_traits_i8(__os: *mut ostream) -> *mut ostream {
    ostream::put(__os, ios::widen(rt::virtual_base_const::<ostream, ios>(__os, -3), b'\n' as i8));
    ostream::flush(__os);
    __os
}

pub unsafe fn op_shl_ostringstream_i8_0(__os: *mut ostringstream, __x: i8) -> *mut ostringstream {
    op_shl_char_traits_i8(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_ostringstream_const_i8_ptr_0(__os: *mut ostringstream, __x: *const i8) -> *mut ostringstream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_ostringstream_u32_0(__os: *mut ostringstream, __x: u32) -> *mut ostringstream {
    ostream::op_shl_u32(__os as *mut ostream, __x);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_c55a3(
    __os: *mut FlagError,
    __x: *const [i8; 11],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_4dd84(
    __os: *mut FlagError,
    __x: *const [i8; 13],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_c0088(
    __os: *mut FlagError,
    __x: *const [i8; 16],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_60468(
    __os: *mut FlagError,
    __x: *const [i8; 20],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_ad967(
    __os: *mut FlagError,
    __x: *const [i8; 24],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_299ac(
    __os: *mut FlagError,
    __x: *const [i8; 25],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_0e98e(
    __os: *mut FlagError,
    __x: *const [i8; 26],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_266ff(
    __os: *mut FlagError,
    __x: *const [i8; 28],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_6c43d(
    __os: *mut FlagError,
    __x: *const [i8; 31],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_41160(
    __os: *mut FlagError,
    __x: *const [i8; 34],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_fd488(
    __os: *mut FlagError,
    __x: *const [i8; 38],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_bbd74(
    __os: *mut FlagError,
    __x: *const [i8; 39],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_dab35(
    __os: *mut FlagError,
    __x: *const [i8; 43],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_5e982(
    __os: *mut FlagError,
    __x: *const [i8; 49],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_4ce59(
    __os: *mut FlagError,
    __x: *const [i8; 52],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_003f3(
    __os: *mut FlagError,
    __x: *const [i8; 55],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_5ba9d(
    __os: *mut FlagError,
    __x: *const [i8; 59],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_24cd6(
    __os: *mut FlagError,
    __x: *const [i8; 65],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_FlagError_i8_array_0_FlagError_ref_i8_array_ref_570_9a8f5(
    __os: *mut FlagError,
    __x: *const [i8; 6],
) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn op_shl_FlagError_const_i8_ptr_0(__os: *mut FlagError, __x: *const i8) -> *mut FlagError {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_FlagError_FlagName_0(__os: *mut FlagError, __x: FlagName) -> *mut FlagError {
    op_shl(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_i8_ptr_0(__os: *mut StdoutStream, __x: *mut i8) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_i8_0(__os: *mut StdoutStream, __x: i8) -> *mut StdoutStream {
    op_shl_char_traits_i8(__os as *mut ostream, __x);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_68a7a(
    __os: *mut StdoutStream,
    __x: *const [i8; 10],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_44d40(
    __os: *mut StdoutStream,
    __x: *const [i8; 11],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d6f4e(
    __os: *mut StdoutStream,
    __x: *const [i8; 128],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3752a(
    __os: *mut StdoutStream,
    __x: *const [i8; 12],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d349c(
    __os: *mut StdoutStream,
    __x: *const [i8; 13],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_5d8c8(
    __os: *mut StdoutStream,
    __x: *const [i8; 14],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_98337(
    __os: *mut StdoutStream,
    __x: *const [i8; 15],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(
    __os: *mut StdoutStream,
    __x: *const [i8; 16],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1b923(
    __os: *mut StdoutStream,
    __x: *const [i8; 17],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
    __os: *mut StdoutStream,
    __x: *const [i8; 18],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c80f4(
    __os: *mut StdoutStream,
    __x: *const [i8; 19],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c780d(
    __os: *mut StdoutStream,
    __x: *const [i8; 20],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
    __os: *mut StdoutStream,
    __x: *const [i8; 21],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_abc20(
    __os: *mut StdoutStream,
    __x: *const [i8; 22],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2eb80(
    __os: *mut StdoutStream,
    __x: *const [i8; 23],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b1801(
    __os: *mut StdoutStream,
    __x: *const [i8; 24],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d5e32(
    __os: *mut StdoutStream,
    __x: *const [i8; 25],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_403a9(
    __os: *mut StdoutStream,
    __x: *const [i8; 26],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_431bd(
    __os: *mut StdoutStream,
    __x: *const [i8; 27],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_cf692(
    __os: *mut StdoutStream,
    __x: *const [i8; 28],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_52c77(
    __os: *mut StdoutStream,
    __x: *const [i8; 29],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(
    __os: *mut StdoutStream,
    __x: *const [i8; 2],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_9addd(
    __os: *mut StdoutStream,
    __x: *const [i8; 30],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b286a(
    __os: *mut StdoutStream,
    __x: *const [i8; 31],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(
    __os: *mut StdoutStream,
    __x: *const [i8; 32],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_66d92(
    __os: *mut StdoutStream,
    __x: *const [i8; 33],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d17ec(
    __os: *mut StdoutStream,
    __x: *const [i8; 34],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87038(
    __os: *mut StdoutStream,
    __x: *const [i8; 35],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(
    __os: *mut StdoutStream,
    __x: *const [i8; 36],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_bec36(
    __os: *mut StdoutStream,
    __x: *const [i8; 37],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_8500f(
    __os: *mut StdoutStream,
    __x: *const [i8; 38],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_be804(
    __os: *mut StdoutStream,
    __x: *const [i8; 39],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(
    __os: *mut StdoutStream,
    __x: *const [i8; 3],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_9da83(
    __os: *mut StdoutStream,
    __x: *const [i8; 40],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_a5603(
    __os: *mut StdoutStream,
    __x: *const [i8; 41],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_cab26(
    __os: *mut StdoutStream,
    __x: *const [i8; 42],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2bdf0(
    __os: *mut StdoutStream,
    __x: *const [i8; 43],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_ef8c4(
    __os: *mut StdoutStream,
    __x: *const [i8; 44],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_065ab(
    __os: *mut StdoutStream,
    __x: *const [i8; 45],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_ad0f4(
    __os: *mut StdoutStream,
    __x: *const [i8; 46],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3ed70(
    __os: *mut StdoutStream,
    __x: *const [i8; 47],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b8826(
    __os: *mut StdoutStream,
    __x: *const [i8; 48],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b56d1(
    __os: *mut StdoutStream,
    __x: *const [i8; 4],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_12b74(
    __os: *mut StdoutStream,
    __x: *const [i8; 50],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_e0e96(
    __os: *mut StdoutStream,
    __x: *const [i8; 51],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_a53a4(
    __os: *mut StdoutStream,
    __x: *const [i8; 52],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_564b0(
    __os: *mut StdoutStream,
    __x: *const [i8; 53],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b573e(
    __os: *mut StdoutStream,
    __x: *const [i8; 54],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_187f2(
    __os: *mut StdoutStream,
    __x: *const [i8; 55],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_55c31(
    __os: *mut StdoutStream,
    __x: *const [i8; 56],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_a9469(
    __os: *mut StdoutStream,
    __x: *const [i8; 58],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c313f(
    __os: *mut StdoutStream,
    __x: *const [i8; 5],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1a671(
    __os: *mut StdoutStream,
    __x: *const [i8; 60],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c7178(
    __os: *mut StdoutStream,
    __x: *const [i8; 61],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_ac9d1(
    __os: *mut StdoutStream,
    __x: *const [i8; 62],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_38acf(
    __os: *mut StdoutStream,
    __x: *const [i8; 64],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_7c9d3(
    __os: *mut StdoutStream,
    __x: *const [i8; 65],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_a039f(
    __os: *mut StdoutStream,
    __x: *const [i8; 68],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_db6b9(
    __os: *mut StdoutStream,
    __x: *const [i8; 6],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_a1471(
    __os: *mut StdoutStream,
    __x: *const [i8; 70],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87c52(
    __os: *mut StdoutStream,
    __x: *const [i8; 7],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_48608(
    __os: *mut StdoutStream,
    __x: *const [i8; 80],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_6a92d(
    __os: *mut StdoutStream,
    __x: *const [i8; 8],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
    __os: *mut StdoutStream,
    __x: *const [i8; 9],
) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn op_shl_StdoutStream_const_i8_ptr_0(__os: *mut StdoutStream, __x: *const i8) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_7d60(__os: *mut StdoutStream, __x: *const WasmModule) -> *mut StdoutStream {
    ostream::op_shl_void_ptr(__os as *mut ostream, __x as *const rt::c_void);
    __os
}

pub unsafe fn op_shl_StdoutStream_const_void_ptr_0(
    __os: *mut StdoutStream,
    __x: *const rt::c_void,
) -> *mut StdoutStream {
    ostream::op_shl_void_ptr(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_f64_0(__os: *mut StdoutStream, __x: f64) -> *mut StdoutStream {
    ostream::op_shl_f64(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_i32_0(__os: *mut StdoutStream, __x: i32) -> *mut StdoutStream {
    ostream::op_shl_i32(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_isize_0(__os: *mut StdoutStream, __x: isize) -> *mut StdoutStream {
    ostream::op_shl_isize(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream___iom_t5_0(__os: *mut StdoutStream, __x: __iom_t5) -> *mut StdoutStream {
    op_shl_i8_char_traits_i8(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_fn_0(
    __os: *mut StdoutStream,
    __x: Option<unsafe fn(*mut ios_base) -> *mut ios_base>,
) -> *mut StdoutStream {
    ostream::__Cr_op_shl_fn_912af(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_string_0(__os: *mut StdoutStream, __x: *const string) -> *mut StdoutStream {
    op_shl_i8_char_traits_i8_allocator_i8(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_u32_0(__os: *mut StdoutStream, __x: u32) -> *mut StdoutStream {
    ostream::op_shl_u32(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_usize_0(__os: *mut StdoutStream, __x: usize) -> *mut StdoutStream {
    ostream::op_shl_usize(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_e02d(__os: *mut StdoutStream, __x: UseRepresentationSet) -> *mut StdoutStream {
    op_shl_UseRepresentation_i8(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_fa68(__os: *mut StdoutStream, __x: ValueRepresentationSet) -> *mut StdoutStream {
    op_shl_ValueRepresentation_i8(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_Brief_0(__os: *mut StdoutStream, __x: *const Brief) -> *mut StdoutStream {
    crate::src::objects::objects::op_shl(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_0d85(__os: *mut StdoutStream, __x: DirectHandle_PropertyCell) -> *mut StdoutStream {
    op_shl_PropertyCell(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_b0bc(__os: *mut StdoutStream, __x: DirectHandle_String_) -> *mut StdoutStream {
    op_shl_String_(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_Handle_Code_0(__os: *mut StdoutStream, __x: Handle_Code) -> *mut StdoutStream {
    op_shl_Code(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_Handle_JSObject_0(
    __os: *mut StdoutStream,
    __x: Handle_JSObject,
) -> *mut StdoutStream {
    op_shl_JSObject(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_1480(__os: *mut StdoutStream, __x: Handle_7125) -> *mut StdoutStream {
    op_shl_882c(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_Representation_0(
    __os: *mut StdoutStream,
    __x: *const Representation,
) -> *mut StdoutStream {
    op_shl_Representation_ref(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_Inlineability_0(
    __os: *mut StdoutStream,
    __x: SharedFunctionInfo_Inlineability,
) -> *mut StdoutStream {
    crate::src::objects::shared_function_info::op_shl(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_Tagged_HeapObject_0(
    __os: *mut StdoutStream,
    __x: Tagged_HeapObject,
) -> *mut StdoutStream {
    op_shl_Tagged_Object(__os as *mut ostream, Tagged_Object::new_TaggedImpl_1_usize(__x.base));
    __os
}

pub unsafe fn op_shl_StdoutStream_Tagged_String__0(__os: *mut StdoutStream, __x: Tagged_String_) -> *mut StdoutStream {
    op_shl_Tagged_Object(__os as *mut ostream, Tagged_Object::new_TaggedImpl_1_usize(__x.base.base));
    __os
}

pub unsafe fn op_shl_StdoutStream_AccessMode_0(__os: *mut StdoutStream, __x: AccessMode) -> *mut StdoutStream {
    crate::src::compiler::access_info::op_shl(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_AsRPO_0(__os: *mut StdoutStream, __x: *const AsRPO) -> *mut StdoutStream {
    op_shl_AsRPO_ref(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_BasicBlock_0(__os: *mut StdoutStream, __x: *const BasicBlock) -> *mut StdoutStream {
    op_shl_BasicBlock_ref(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_Id_0(__os: *mut StdoutStream, __x: *const BasicBlock_Id) -> *mut StdoutStream {
    crate::src::compiler::schedule::op_shl(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_ContextRef_0(__os: *mut StdoutStream, __x: ContextRef) -> *mut StdoutStream {
    crate::src::compiler::heap_refs::op_shl(__os as *mut ostream, __x.base.base);
    __os
}

pub unsafe fn op_shl_StdoutStream_FeedbackCellRef_0(
    __os: *mut StdoutStream,
    __x: FeedbackCellRef,
) -> *mut StdoutStream {
    crate::src::compiler::heap_refs::op_shl(__os as *mut ostream, __x.base.base);
    __os
}

pub unsafe fn op_shl_StdoutStream_FeedbackVectorRef_0(
    __os: *mut StdoutStream,
    __x: FeedbackVectorRef,
) -> *mut StdoutStream {
    crate::src::compiler::heap_refs::op_shl(__os as *mut ostream, __x.base.base);
    __os
}

pub unsafe fn op_shl_StdoutStream_d009(__os: *mut StdoutStream, __x: FunctionTemplateInfoRef) -> *mut StdoutStream {
    crate::src::compiler::heap_refs::op_shl(__os as *mut ostream, __x.base.base);
    __os
}

pub unsafe fn op_shl_StdoutStream_Instruction_0(__os: *mut StdoutStream, __x: *const Instruction) -> *mut StdoutStream {
    op_shl_Instruction_ref(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_a34a(__os: *mut StdoutStream, __x: *const InstructionOperand) -> *mut StdoutStream {
    op_shl_InstructionOperand_ref(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_04b7(__os: *mut StdoutStream, __x: *const InstructionSequence) -> *mut StdoutStream {
    op_shl_InstructionSequence_ref(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_JSObjectRef_0(__os: *mut StdoutStream, __x: JSObjectRef) -> *mut StdoutStream {
    crate::src::compiler::heap_refs::op_shl(__os as *mut ostream, __x.base.base.base);
    __os
}

pub unsafe fn op_shl_StdoutStream_LifetimePosition_0(
    __os: *mut StdoutStream,
    __x: LifetimePosition,
) -> *mut StdoutStream {
    crate::src::compiler::backend::register_allocator::op_shl(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_MapRef_0(__os: *mut StdoutStream, __x: MapRef) -> *mut StdoutStream {
    crate::src::compiler::heap_refs::op_shl(__os as *mut ostream, __x.base.base);
    __os
}

pub unsafe fn op_shl_StdoutStream_NameRef_0(__os: *mut StdoutStream, __x: NameRef) -> *mut StdoutStream {
    crate::src::compiler::heap_refs::op_shl(__os as *mut ostream, __x.base.base);
    __os
}

pub unsafe fn op_shl_StdoutStream_Node_0(__os: *mut StdoutStream, __x: *const Node) -> *mut StdoutStream {
    crate::src::compiler::node::op_shl(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_ObjectData_ptr_0(__os: *mut StdoutStream, __x: *mut ObjectData) -> *mut StdoutStream {
    ostream::op_shl_void_ptr(__os as *mut ostream, __x as *const rt::c_void);
    __os
}

pub unsafe fn op_shl_StdoutStream_f437(
    __os: *mut StdoutStream,
    __x: *const PrintableInstructionBlock,
) -> *mut StdoutStream {
    op_shl_PrintableInstructionBlock_ref(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_PropertyCellRef_0(
    __os: *mut StdoutStream,
    __x: PropertyCellRef,
) -> *mut StdoutStream {
    crate::src::compiler::heap_refs::op_shl(__os as *mut ostream, __x.base.base);
    __os
}

pub unsafe fn op_shl_StdoutStream_Schedule_0(__os: *mut StdoutStream, __x: *const Schedule) -> *mut StdoutStream {
    op_shl_Schedule_ref(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_f868(__os: *mut StdoutStream, __x: SharedFunctionInfoRef) -> *mut StdoutStream {
    crate::src::compiler::heap_refs::op_shl(__os as *mut ostream, __x.base.base);
    __os
}

pub unsafe fn op_shl_StdoutStream_StringRef_0(__os: *mut StdoutStream, __x: StringRef) -> *mut StdoutStream {
    crate::src::compiler::heap_refs::op_shl(__os as *mut ostream, __x.base.base.base);
    __os
}

pub unsafe fn op_shl_StdoutStream_UntaggingKind_0(
    __os: *mut StdoutStream,
    __x: MaglevPhiRepresentationSelector_UntaggingKind,
) -> *mut StdoutStream {
    crate::src::maglev::maglev_phi_representation_selector::op_shl(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_PrintNode_0(__os: *mut StdoutStream, __x: *const PrintNode) -> *mut StdoutStream {
    crate::src::maglev::maglev_graph_labeller::op_shl(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_PrintNodeBrief_0(
    __os: *mut StdoutStream,
    __x: *const PrintNodeBrief,
) -> *mut StdoutStream {
    op_shl_PrintNodeBrief_ref(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_PrintNodeLabel_0(
    __os: *mut StdoutStream,
    __x: *const PrintNodeLabel,
) -> *mut StdoutStream {
    op_shl_PrintNodeLabel_ref(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_Range_0(__os: *mut StdoutStream, __x: *const Range) -> *mut StdoutStream {
    crate::src::maglev::maglev_range::op_shl(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_NativeModule_ptr_0(
    __os: *mut StdoutStream,
    __x: *mut NativeModule,
) -> *mut StdoutStream {
    ostream::op_shl_void_ptr(__os as *mut ostream, __x as *const rt::c_void);
    __os
}

pub unsafe fn op_shl_StdoutStream_void_ptr_0(__os: *mut StdoutStream, __x: *mut rt::c_void) -> *mut StdoutStream {
    ostream::op_shl_void_ptr(__os as *mut ostream, __x);
    __os
}

#[inline]
pub unsafe fn op_shl_i8_af5f(__os: *mut ostream, __p: unique_ptr_i8_array) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(__os, __p.get())
}

pub unsafe fn op_shl_i8_char_traits_i8_8(__os: *mut ostream, __x: *const bitset_8) -> *mut ostream {
    rt::temp!(t_2, locale);
    rt::temp!(t_3, locale);
    rt::temp!(t_1, string);
    bitset_8::to_string_i8_char_traits_i8(
        t_1.p(),
        __x,
        ctype_i8::widen(
            use_facet_ctype_i8({
                getloc(t_2.p(), rt::virtual_base_const::<ostream, ios_base>(__os, -3));
                t_2.live()
            }),
            b'0' as i8,
        ),
        ctype_i8::widen(
            use_facet_ctype_i8({
                getloc(t_3.p(), rt::virtual_base_const::<ostream, ios_base>(__os, -3));
                t_3.live()
            }),
            b'1' as i8,
        ),
    );
    op_shl_i8_char_traits_i8_allocator_i8(__os, t_1.live())
}
