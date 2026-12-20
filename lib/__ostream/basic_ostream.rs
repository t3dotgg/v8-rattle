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
use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream, ostream_sentry,
};
use crate::imports::getloc;
use crate::lib::__iterator::ostreambuf_iterator::ostreambuf_iterator_i8;
use crate::lib::__locale_dir::ctype::ctype_i8;
use crate::lib::__locale_dir::locale::{locale, use_facet_ctype_i8, use_facet_num_put_i8};
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::bitset::bitset_8;
use crate::lib::iomanip::{__iom_t5, op_shl___iom_t5_ref};
use crate::lib::ios::{ios, ios_base};
use crate::lib::streambuf::streambuf;
use crate::lib::string::basic_string;
use crate::src::base::enum_set::{EnumSet, op_shl_UseRepresentation_i8, op_shl_ValueRepresentation_i8};
use crate::src::compiler::backend::instruction::{
    Instruction, InstructionOperand, InstructionSequence, PrintableInstructionBlock, op_shl_InstructionOperand_ref,
    op_shl_InstructionSequence_ref, op_shl_Instruction_ref, op_shl_PrintableInstructionBlock_ref,
};
use crate::src::compiler::backend::register_allocator::LifetimePosition;
use crate::src::compiler::heap_refs::{
    AccessMode, ContextRef, FeedbackCellRef, FeedbackVectorRef, FunctionTemplateInfoRef, JSObjectRef, MapRef, NameRef,
    PropertyCellRef, SharedFunctionInfoRef, StringRef,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::schedule::{BasicBlock, BasicBlock_Id, Schedule, op_shl_BasicBlock_ref, op_shl_Schedule_ref};
use crate::src::compiler::turbofan_graph_visualizer::{AsRPO, op_shl_AsRPO_ref};
use crate::src::copies::lib::__type_traits::make_unsigned::__to_unsigned_like_i16;
use crate::src::flags::flags::FlagError;
use crate::src::flags::flags_impl::FlagName;
use crate::src::handles::handles::{DirectHandle, Handle, op_shl_135, op_shl_882c};
use crate::src::maglev::maglev_graph_labeller::{
    PrintNode, PrintNodeBrief, PrintNodeLabel, op_shl_PrintNodeBrief_ref, op_shl_PrintNodeLabel_ref,
};
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector_UntaggingKind;
use crate::src::maglev::maglev_range::Range;
use crate::src::objects::objects::{Brief, op_shl_Tagged_Object};
use crate::src::objects::property::op_shl_Representation_ref;
use crate::src::objects::property_details::Representation;
use crate::src::objects::shared_function_info::SharedFunctionInfo_Inlineability;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::Union_Map_PropertyCell_1f90;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::wasm_module::WasmModule;

impl ostream {
    #[inline]
    pub unsafe fn __put_num_integer_promote_i16(this: *mut Self, __value: i16) -> *mut Self {
        let mut s = ostream_sentry::new(this);
        let _s = rt::guard(&raw mut s);
        if ostream_sentry::to_bool(&raw const s) {
            let flags = ios_base::flags_const(rt::virtual_base::<Self, ios_base>(this, -3)) & ios_base::basefield;
            let facet: *const num_put_i8 = {
                rt::temp!(t_1, locale);
                getloc(t_1.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                use_facet_num_put_i8(t_1.live())
            };
            if num_put_i8::put_isize(
                facet,
                ostreambuf_iterator_i8::new(this),
                rt::virtual_base::<Self, ios_base>(this, -3),
                ios::fill_const(rt::virtual_base::<Self, ios>(this, -3)),
                if flags == ios_base::oct || flags == ios_base::hex {
                    __to_unsigned_like_i16(__value) as isize
                } else {
                    __value as isize
                },
            )
            .failed()
            {
                ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::badbit | ios_base::failbit);
            }
        }
        this
    }

    #[inline]
    pub unsafe fn __put_num_integer_promote_u16(this: *mut Self, __value: u16) -> *mut Self {
        let mut s = ostream_sentry::new(this);
        let _s = rt::guard(&raw mut s);
        if ostream_sentry::to_bool(&raw const s) {
            let flags = ios_base::flags_const(rt::virtual_base::<Self, ios_base>(this, -3)) & ios_base::basefield;
            let facet: *const num_put_i8 = {
                rt::temp!(t_1, locale);
                getloc(t_1.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                use_facet_num_put_i8(t_1.live())
            };
            if num_put_i8::put_usize(
                facet,
                ostreambuf_iterator_i8::new(this),
                rt::virtual_base::<Self, ios_base>(this, -3),
                ios::fill_const(rt::virtual_base::<Self, ios>(this, -3)),
                if flags == ios_base::oct || flags == ios_base::hex { __value as usize } else { __value as usize },
            )
            .failed()
            {
                ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::badbit | ios_base::failbit);
            }
        }
        this
    }

    pub unsafe fn op_shl_i16(this: *mut Self, __n: i16) -> *mut Self { Self::__put_num_integer_promote_i16(this, __n) }

    pub unsafe fn op_shl_u16(this: *mut Self, __n: u16) -> *mut Self { Self::__put_num_integer_promote_u16(this, __n) }

    pub unsafe fn op_shl_f32(this: *mut Self, __n: f32) -> *mut Self { Self::op_shl_f64(this, __n as f64) }

    /// 27.7.2.7 Unformatted output:
    pub unsafe fn put(this: *mut Self, __c: i8) -> *mut Self {
        let mut s = ostream_sentry::new(this);
        let _s = rt::guard(&raw mut s);
        if ostream_sentry::to_bool(&raw const s) {
            let mut o = ostreambuf_iterator_i8::new(this);
            ostreambuf_iterator_i8::op_assign(ostreambuf_iterator_i8::op_deref(&raw mut o), __c);
            if o.failed() {
                ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::badbit);
            }
        }
        this
    }

    pub unsafe fn write(this: *mut Self, __s: *const i8, __n: isize) -> *mut Self {
        let mut sen = ostream_sentry::new(this);
        let _sen = rt::guard(&raw mut sen);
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

pub unsafe fn op_shl_i8_ptr_ref<_Stream: Copy>(__os: *mut _Stream, __x: *const i8) -> *mut _Stream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl<_Stream: Copy>(__os: *mut _Stream, __x: i8) -> *mut _Stream {
    op_shl_char_traits_i8(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_u32_ref<_Stream: Copy>(__os: *mut _Stream, __x: u32) -> *mut _Stream {
    ostream::op_shl_u32(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_i8_array_ref<_Stream: Copy, const N: usize>(
    __os: *mut _Stream,
    __x: *const [i8; N],
) -> *mut _Stream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn op_shl_FlagError_FlagName_0(__os: *mut FlagError, __x: FlagName) -> *mut FlagError {
    crate::src::flags::flags::op_shl(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_i8_ptr_0(__os: *mut StdoutStream, __x: *mut i8) -> *mut StdoutStream {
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
    op_shl___iom_t5_ref(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_fn_0(
    __os: *mut StdoutStream,
    __x: Option<unsafe fn(*mut ios_base) -> *mut ios_base>,
) -> *mut StdoutStream {
    ostream::__Cr_op_shl_fn_912af(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_string_0(__os: *mut StdoutStream, __x: *const basic_string<i8>) -> *mut StdoutStream {
    op_shl_i8_char_traits_i8_allocator_i8(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_usize_0(__os: *mut StdoutStream, __x: usize) -> *mut StdoutStream {
    ostream::op_shl_usize(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_e02d(__os: *mut StdoutStream, __x: EnumSet<u8, i8>) -> *mut StdoutStream {
    op_shl_UseRepresentation_i8(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_fa68(__os: *mut StdoutStream, __x: EnumSet<u8, i8>) -> *mut StdoutStream {
    op_shl_ValueRepresentation_i8(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_Brief_0(__os: *mut StdoutStream, __x: *const Brief) -> *mut StdoutStream {
    crate::src::objects::objects::op_shl(__os as *mut ostream, __x);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_ref_T_570_f4cff<T: Copy>(
    __os: *mut StdoutStream,
    __x: DirectHandle<T>,
) -> *mut StdoutStream {
    op_shl_135::<T>(__os as *mut ostream, __x);
    __os
}

pub unsafe fn __Cr_op_shl_StdoutStream_ref_T_570_3bde1<T: Copy>(
    __os: *mut StdoutStream,
    __x: Handle<T>,
) -> *mut StdoutStream {
    crate::src::handles::handles::op_shl::<T>(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_1480(
    __os: *mut StdoutStream,
    __x: Handle<Union_Map_PropertyCell_1f90>,
) -> *mut StdoutStream {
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

pub unsafe fn op_shl_StdoutStream_Tagged_String__0(
    __os: *mut StdoutStream,
    __x: internal_Tagged_c3d49<String_>,
) -> *mut StdoutStream {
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

pub unsafe fn __Cr_op_shl_StdoutStream_ref_T_570_0a0c1<T: Copy>(
    __os: *mut StdoutStream,
    __x: *mut T,
) -> *mut StdoutStream {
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
    rt::temp!(t_1, basic_string<i8>);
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
