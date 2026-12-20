// Copyright 2008-2009 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-bytecode-generator-inl.h, src/regexp/regexp-bytecode-generator.cc, src/regexp/regexp-bytecode-generator.h

use crate::include::v8_internal::{KB, MB};
use crate::lib::__bit::bit_ceil::bit_ceil_usize;
use crate::lib::string_view::string_view;
use crate::lib::tuple::tuple;
use crate::src::base::bounds::IsInRange_i32_i32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::Vector_const_Label_ptr;
use crate::src::codegen::label::Label;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{allocation_type, kBitsPerByte, kInt32Size};
use crate::src::copies::base::flags::Flags;
use crate::src::copies::base::macros::RoundUp_1048576_usize;
use crate::src::copies::lib::map::{
    __map_const_iterator_7d36, map_i32_i32_less_i32_9142, op_ne___map_const_iterator_7d36_ref,
};
use crate::src::copies::lib::tuple::{
    get_0_Label_ptr, get_0_Label_ptr_Handle_ByteArray, get_0_StandardCharacterSet_Label_ptr, get_0_i32,
    get_0_i32_Label_ptr, get_0_i32_StackCheckFlag, get_0_i32_i32, get_0_i32_i32_0feb, get_0_i32_i32_Label_ptr,
    get_0_i32_i32_a706, get_0_i32_i32_u32_4a44, get_0_i32_i32_u32_da8a, get_0_i32_i32_u32_e3bb, get_0_u16_Label_ptr,
    get_0_u16_u16_Label_ptr, get_0_u16_u16_u16_Label_ptr, get_0_u32_Label_ptr, get_0_u32_u32_Label_ptr,
    get_10_i32_i32_9f64, get_10_i32_i32_u32_c27a, get_11_i32_i32_bc46, get_11_i32_i32_u32_a05b, get_12_i32_i32_5b12,
    get_13_i32_i32_0b54, get_14_i32_i32_f0f8, get_15_i32_i32_813c, get_16_i32_i32_2262, get_17_i32_i32_4913,
    get_18_i32_i32_488d, get_19_i32_i32_f6bc, get_1_Label_ptr_Handle_ByteArray, get_1_StandardCharacterSet_Label_ptr,
    get_1_i32_Label_ptr, get_1_i32_StackCheckFlag, get_1_i32_i32, get_1_i32_i32_762b, get_1_i32_i32_Label_ptr,
    get_1_i32_i32_d149, get_1_i32_i32_u32_15db, get_1_i32_i32_u32_47ef, get_1_i32_i32_u32_6218, get_1_u16_Label_ptr,
    get_1_u16_u16_Label_ptr, get_1_u16_u16_u16_Label_ptr, get_1_u32_Label_ptr, get_1_u32_u32_Label_ptr,
    get_2_i32_i32_6317, get_2_i32_i32_Label_ptr, get_2_i32_i32_de83, get_2_i32_i32_u32_0142, get_2_i32_i32_u32_8999,
    get_2_i32_i32_u32_c166, get_2_u16_u16_Label_ptr, get_2_u16_u16_u16_Label_ptr, get_2_u32_u32_Label_ptr,
    get_3_i32_i32_8312, get_3_i32_i32_e24e, get_3_i32_i32_u32_368d, get_3_i32_i32_u32_91c1, get_3_i32_i32_u32_dec9,
    get_3_u16_u16_u16_Label_ptr, get_4_i32_i32_04db, get_4_i32_i32_55a1, get_4_i32_i32_u32_25e4,
    get_4_i32_i32_u32_40d0, get_4_i32_i32_u32_a5f2, get_5_i32_i32_979b, get_5_i32_i32_bd57, get_5_i32_i32_u32_51c6,
    get_5_i32_i32_u32_7da0, get_5_i32_i32_u32_e1b2, get_6_i32_i32_174e, get_6_i32_i32_u32_b372, get_6_i32_i32_u32_f727,
    get_7_i32_i32_1996, get_7_i32_i32_u32_42aa, get_8_i32_i32_6614, get_8_i32_i32_u32_e807, get_9_i32_i32_9b31,
    get_9_i32_i32_u32_c659, make_tuple, make_tuple_Label_ptr_ref, make_tuple_Label_ptr_ref_1ac2, make_tuple_f0ea,
    make_tuple_i32_ref, make_tuple_i32_ref_Label_ptr_ref, make_tuple_i32_ref_StackCheckFlag_ref,
    make_tuple_i32_ref_i32_ref, make_tuple_i32_ref_i32_ref_0420, make_tuple_i32_ref_i32_ref_1ecb,
    make_tuple_i32_ref_i32_ref_5948, make_tuple_i32_ref_i32_ref_759c, make_tuple_i32_ref_i32_ref_Label_ptr_ref,
    make_tuple_i32_ref_i32_ref_c6f5, make_tuple_u16_ref_Label_ptr_ref, make_tuple_u16_ref_u16_ref_Label_ptr_ref,
    make_tuple_u16_ref_u16_ref_f569, make_tuple_u32_ref_Label_ptr_ref, make_tuple_u32_ref_u32_ref_Label_ptr_ref,
    tuple_Label_ptr, tuple_Label_ptr_Handle_ByteArray, tuple_StandardCharacterSet_Label_ptr, tuple_i32,
    tuple_i32_Label_ptr, tuple_i32_StackCheckFlag, tuple_i32_i32, tuple_i32_i32_4cc9, tuple_i32_i32_7f20,
    tuple_i32_i32_Label_ptr, tuple_i32_i32_u32_i32_1dca, tuple_i32_i32_u32_u32_056c, tuple_i32_i32_u32_u32_3a6f,
    tuple_u16_Label_ptr, tuple_u16_u16_Label_ptr, tuple_u16_u16_u16_Label_ptr, tuple_u32_Label_ptr,
    tuple_u32_u32_Label_ptr,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_HeapObject, DirectHandle_RegExpData, DirectHandle_TrustedByteArray, Handle_ByteArray,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::fixed_primitive_array::{
    PrimitiveArrayBase_ByteArray_u8, PrimitiveArrayBase_TrustedByteArray_4388,
};
use crate::src::regexp::regexp::RegExp;
use crate::src::regexp::regexp_ast::StandardCharacterSet;
use crate::src::regexp::regexp_bytecode_peephole::BytecodePeepholeOptimization;
use crate::src::regexp::regexp_bytecodes::{
    Bytecode, BytecodeOperandsBase_1, BytecodeOperandsBase_10, BytecodeOperandsBase_11_7_8, BytecodeOperandsBase_12_7,
    BytecodeOperandsBase_13, BytecodeOperandsBase_14, BytecodeOperandsBase_15_5, BytecodeOperandsBase_16_4,
    BytecodeOperandsBase_17_5_6_4, BytecodeOperandsBase_18_5_4, BytecodeOperandsBase_19_9_4,
    BytecodeOperandsBase_20_3_4, BytecodeOperandsBase_21_3_4, BytecodeOperandsBase_22_3_2_4,
    BytecodeOperandsBase_23_3_2_4, BytecodeOperandsBase_24_3_3_3_4, BytecodeOperandsBase_25_3_3_4,
    BytecodeOperandsBase_26_3_3_4, BytecodeOperandsBase_27_3_4, BytecodeOperandsBase_28_3_4,
    BytecodeOperandsBase_29_7_1_4, BytecodeOperandsBase_2_4, BytecodeOperandsBase_30_7_1_4,
    BytecodeOperandsBase_31_7_4, BytecodeOperandsBase_32_5_4, BytecodeOperandsBase_33_5_4, BytecodeOperandsBase_34_4,
    BytecodeOperandsBase_35_5, BytecodeOperandsBase_36_0, BytecodeOperandsBase_37_5, BytecodeOperandsBase_38_4_10,
    BytecodeOperandsBase_39_5_6_4, BytecodeOperandsBase_3_7_5, BytecodeOperandsBase_40_5,
    BytecodeOperandsBase_41_5_6_4, BytecodeOperandsBase_42_5, BytecodeOperandsBase_43_2_4, BytecodeOperandsBase_44_2_4,
    BytecodeOperandsBase_45_2_2_4, BytecodeOperandsBase_46_2_2_4, BytecodeOperandsBase_47_5_4,
    BytecodeOperandsBase_48_7_4, BytecodeOperandsBase_49_7_4, BytecodeOperandsBase_4_7, BytecodeOperandsBase_50_7_4,
    BytecodeOperandsBase_51_7_4, BytecodeOperandsBase_52_7_4, BytecodeOperandsBase_53_7_4,
    BytecodeOperandsBase_54_5_5_10_6_4_4, BytecodeOperandsBase_55_5_5_3_2_6_4_4, BytecodeOperandsBase_56_5_5_3_6_4_4,
    BytecodeOperandsBase_57_5_5_3_3_6_4_4, BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4, BytecodeOperandsBase_5_7,
    BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1, BytecodeOperandsBase_6_7, BytecodeOperandsBase_7_7_1,
    BytecodeOperandsBase_8_7_7, BytecodeOperandsBase_9_7_5, Bytecodes, OperandTypeTraits_3,
};
use crate::src::regexp::regexp_macro_assembler::{
    RegExpMacroAssembler, RegExpMacroAssembler_GlobalMode, RegExpMacroAssembler_IrregexpImplementation,
    RegExpMacroAssembler_Mode, RegExpMacroAssembler_SkipUntilOneOfMasked3Args, RegExpMacroAssembler_StackCheckFlag,
};
use crate::src::utils::memcopy::MemCopy;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneMap_i32_i32, ZoneVector_u8};
use crate::src::zone::zone_list::ZoneList_CharacterRange;

impl BytecodeWriter {
    #[inline]
    pub unsafe fn Emit_i8(this: *mut Self, value: i8, offset: i32) {
        let new_pc_within_bc: i32 = (*this).pc_.wrapping_add(offset);
        *(ZoneVector_u8::data(&raw mut (*this).buffer_).offset(new_pc_within_bc as isize) as *mut i8) = value;
    }

    #[inline]
    pub unsafe fn Emit_i32(this: *mut Self, value: i32, offset: i32) {
        let new_pc_within_bc: i32 = (*this).pc_.wrapping_add(offset);
        *(ZoneVector_u8::data(&raw mut (*this).buffer_).offset(new_pc_within_bc as isize) as *mut i32) = value;
    }

    #[inline]
    pub unsafe fn Emit_i16(this: *mut Self, value: i16, offset: i32) {
        let new_pc_within_bc: i32 = (*this).pc_.wrapping_add(offset);
        *(ZoneVector_u8::data(&raw mut (*this).buffer_).offset(new_pc_within_bc as isize) as *mut i16) = value;
    }

    #[inline]
    pub unsafe fn Emit_u8(this: *mut Self, value: u8, offset: i32) {
        let new_pc_within_bc: i32 = (*this).pc_.wrapping_add(offset);
        *ZoneVector_u8::data(&raw mut (*this).buffer_).offset(new_pc_within_bc as isize) = value;
    }

    #[inline]
    pub unsafe fn Emit_u32(this: *mut Self, value: u32, offset: i32) {
        let new_pc_within_bc: i32 = (*this).pc_.wrapping_add(offset);
        *(ZoneVector_u8::data(&raw mut (*this).buffer_).offset(new_pc_within_bc as isize) as *mut u32) = value;
    }

    #[inline]
    pub unsafe fn Emit_u16(this: *mut Self, value: u16, offset: i32) {
        let new_pc_within_bc: i32 = (*this).pc_.wrapping_add(offset);
        *(ZoneVector_u8::data(&raw mut (*this).buffer_).offset(new_pc_within_bc as isize) as *mut u16) = value;
    }

    pub unsafe fn OverwriteValue_u32(this: *mut Self, value: u32, absolute_offset: i32) {
        *(ZoneVector_u8::data(&raw mut (*this).buffer_).offset(absolute_offset as isize) as *mut u32) = value;
    }

    #[inline]
    pub unsafe fn EmitBytecode(this: *mut Self, bc: Bytecode) {
        Self::EnsureCapacity(this, Bytecodes::Size_Bytecode(bc) as usize);
        Self::Emit_u8(this, Bytecodes::ToByte(bc), 0);
    }

    #[inline]
    pub unsafe fn EnsureCapacity(this: *mut Self, size_delta: usize) {
        let required_size: usize = ((*this).pc_ as usize).wrapping_add(size_delta);
        let mut size = ZoneVector_u8::size(&raw const (*this).buffer_);
        if size >= required_size {
            return;
        }
        if required_size < Self::kInitialBufferSizeInBytes as usize {
            size = Self::kInitialBufferSizeInBytes as usize;
        } else if required_size <= Self::kMaxBufferGrowthInBytes {
            // We use a doubling strategy until hitting the limit.
            size = bit_ceil_usize(required_size);
        } else {
            // .. and kMaxBufferGrowthInBytes chunks afterwards.
            size = RoundUp_1048576_usize(required_size);
        }
        Self::ExpandBuffer(this, size);
    }

    #[inline]
    pub unsafe fn ResetPc(this: *mut Self, new_pc: i32) { (*this).pc_ = new_pc; }
}

// Used to decide whether we use the `Char` or `4Chars` variant of a bytecode.
pub const kMaxSingleCharValue: i32 = OperandTypeTraits_3::kMaxValue as i32;

impl BytecodeWriter {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).vptr = &raw const BytecodeWriter_VTABLE.0.0.slots as *const rt::Table;
        (*this).buffer_ = ZoneVector_u8::new(zone);
        (*this).pc_ = 0;
        ZoneMap_i32_i32::ctor(&raw mut (*this).jump_edges_, zone);
    }

    pub unsafe fn ExpandBuffer(this: *mut Self, new_size: usize) {
        // TODO(jgruber): It's not necessary to default-initialize new elements.
        ZoneVector_u8::resize(&raw mut (*this).buffer_, new_size);
    }

    pub unsafe fn EmitRawBytecodeStream(this: *mut Self, data: *const u8, len: i32) {
        Self::EnsureCapacity(this, len as usize);
        MemCopy(
            ZoneVector_u8::data(&raw mut (*this).buffer_).offset((*this).pc_ as isize) as *mut rt::c_void,
            data as *const rt::c_void,
            len as usize,
        );
        // End at a bytecode boundary, update bookkeeping.
        (*this).pc_ = (*this).pc_.wrapping_add(len);
    }

    pub unsafe fn EmitRawBytecodeStream_BytecodeWriter_ptr(
        this: *mut Self,
        src_writer: *const Self,
        src_offset: i32,
        length: i32,
    ) {
        let start_pc = (*this).pc_;
        Self::EmitRawBytecodeStream(
            this,
            ZoneVector_u8::data_const(Self::buffer_const(src_writer)).offset(src_offset as isize),
            length,
        );
        // Copy jumps in range.
        let src_edges: *const ZoneMap_i32_i32 = Self::jump_edges_const(src_writer);
        let mut jump_iter = map_i32_i32_less_i32_9142::lower_bound_const(
            src_edges as *const map_i32_i32_less_i32_9142,
            &raw const src_offset,
        );
        // Iterate over all jumps that start in the copied range.
        while op_ne___map_const_iterator_7d36_ref(
            jump_iter,
            map_i32_i32_less_i32_9142::end_const(src_edges as *const map_i32_i32_less_i32_9142),
        ) && (*__map_const_iterator_7d36::op_arrow(&raw const jump_iter)).first < src_offset.wrapping_add(length)
        {
            let old_source = (*__map_const_iterator_7d36::op_arrow(&raw const jump_iter)).first;
            let mut old_target = (*__map_const_iterator_7d36::op_arrow(&raw const jump_iter)).second;
            let mut new_source: i32 = start_pc.wrapping_add(old_source.wrapping_sub(src_offset));
            map_i32_i32_less_i32_9142::__Cr_emplace_i32_ref_i32_ref_i32_ref_i32_ref_1185_05874(
                &raw mut (*this).jump_edges_.base,
                &raw mut new_source,
                &raw mut old_target,
            );
            __map_const_iterator_7d36::op_post_inc(&raw mut jump_iter, 0);
        }
    }

    pub unsafe fn Finalize(this: *mut Self, bc: Bytecode) {
        let size = Bytecodes::Size_Bytecode(bc) as i32;
        (*this).pc_ = (*this).pc_.wrapping_add(size);
    }
}

impl BytecodeGenerator {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, mode: RegExpMacroAssembler_Mode) {
        RegExpMacroAssembler::ctor(this as *mut RegExpMacroAssembler, isolate, zone, mode);
        BytecodeWriter::ctor(&raw mut (*this).base_BytecodeWriter, zone);
        (*this).base_RegExpMacroAssembler.vptr = &raw const BytecodeGenerator_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_BytecodeWriter.vptr = &raw const BytecodeGenerator_VTABLE.0.1.slots as *const rt::Table;
        (*this).backtrack_ = Label::new();
        (*this).advance_current_start_ = 0;
        (*this).advance_current_offset_ = 0;
        (*this).advance_current_end_ = Self::kInvalidPC;
        (*this).isolate_ = isolate;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_RegExpMacroAssembler.vptr = &raw const BytecodeGenerator_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_BytecodeWriter.vptr = &raw const BytecodeGenerator_VTABLE.0.1.slots as *const rt::Table;
        if (*this).backtrack_.is_linked() {
            Label::Unuse(&raw mut (*this).backtrack_);
        }
        BytecodeWriter::dtor(&raw mut (*this).base_BytecodeWriter);
        RegExpMacroAssembler::dtor(this as *mut RegExpMacroAssembler);
    }

    pub unsafe fn Implementation(this: *mut Self) -> RegExpMacroAssembler_IrregexpImplementation {
        RegExpMacroAssembler::kBytecodeImplementation
    }
}

impl BytecodeWriter {
    pub unsafe fn Emit_47_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_i32_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 47);
        BytecodeOperandsBase_47_5_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_47_i32_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 47);
    }

    pub unsafe fn Emit_15_i32(this: *mut Self, args: i32) {
        let mut arguments_tuple = make_tuple_i32_ref(args);
        Self::EmitBytecode(this, 15);
        BytecodeOperandsBase_15_5::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_15_i32_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 15);
    }

    pub unsafe fn Emit_9_i32_i32(this: *mut Self, args: i32, args_2: i32) {
        let mut arguments_tuple = make_tuple_i32_ref_i32_ref(args, args_2);
        Self::EmitBytecode(this, 9);
        BytecodeOperandsBase_9_7_5::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_9_i32_i32_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 9);
    }

    pub unsafe fn Emit_45_u32_u32_Label_ptr(this: *mut Self, args: u32, args_2: u32, args_3: *mut Label) {
        let mut arguments_tuple = make_tuple_u32_ref_u32_ref_Label_ptr_ref(args, args_2, args_3);
        Self::EmitBytecode(this, 45);
        BytecodeOperandsBase_45_2_2_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_45_u32_u32_Label_ptr_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 45);
    }

    pub unsafe fn Emit_46_u32_u32_Label_ptr(this: *mut Self, args: u32, args_2: u32, args_3: *mut Label) {
        let mut arguments_tuple = make_tuple_u32_ref_u32_ref_Label_ptr_ref(args, args_2, args_3);
        Self::EmitBytecode(this, 46);
        BytecodeOperandsBase_46_2_2_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_46_u32_u32_Label_ptr_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 46);
    }

    pub unsafe fn Emit_36_i32(this: *mut Self, args: i32) {
        let mut arguments_tuple = make_tuple_i32_ref(args);
        Self::EmitBytecode(this, 36);
        BytecodeOperandsBase_36_0::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_36_i32_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 36);
    }

    pub unsafe fn Emit_43_u32_Label_ptr(this: *mut Self, args: u32, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_u32_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 43);
        BytecodeOperandsBase_43_2_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_43_u32_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 43);
    }

    pub unsafe fn Emit_32_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_i32_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 32);
        BytecodeOperandsBase_32_5_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_32_i32_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 32);
    }

    pub unsafe fn Emit_38_Label_ptr_Handle_ByteArray(this: *mut Self, args: *mut Label, args_2: Handle_ByteArray) {
        let mut arguments_tuple = make_tuple_Label_ptr_ref_1ac2(args, args_2);
        Self::EmitBytecode(this, 38);
        BytecodeOperandsBase_38_4_10::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_38_Label_ptr_Handle_ByteArray_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 38);
    }

    pub unsafe fn Emit_20_u32_Label_ptr(this: *mut Self, args: u32, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_u32_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 20);
        BytecodeOperandsBase_20_3_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_20_u32_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 20);
    }

    pub unsafe fn Emit_22_u32_u32_Label_ptr(this: *mut Self, args: u32, args_2: u32, args_3: *mut Label) {
        let mut arguments_tuple = make_tuple_u32_ref_u32_ref_Label_ptr_ref(args, args_2, args_3);
        Self::EmitBytecode(this, 22);
        BytecodeOperandsBase_22_3_2_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_22_u32_u32_Label_ptr_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 22);
    }

    pub unsafe fn Emit_28_u16_Label_ptr(this: *mut Self, args: u16, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_u16_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 28);
        BytecodeOperandsBase_28_3_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_28_u16_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 28);
    }

    pub unsafe fn Emit_25_u16_u16_Label_ptr(this: *mut Self, args: u16, args_2: u16, args_3: *mut Label) {
        let mut arguments_tuple = make_tuple_u16_ref_u16_ref_Label_ptr_ref(args, args_2, args_3);
        Self::EmitBytecode(this, 25);
        BytecodeOperandsBase_25_3_3_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_25_u16_u16_Label_ptr_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 25);
    }

    pub unsafe fn Emit_27_u16_Label_ptr(this: *mut Self, args: u16, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_u16_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 27);
        BytecodeOperandsBase_27_3_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_27_u16_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 27);
    }

    pub unsafe fn Emit_26_u16_u16_Label_ptr(this: *mut Self, args: u16, args_2: u16, args_3: *mut Label) {
        let mut arguments_tuple = make_tuple_u16_ref_u16_ref_Label_ptr_ref(args, args_2, args_3);
        Self::EmitBytecode(this, 26);
        BytecodeOperandsBase_26_3_3_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_26_u16_u16_Label_ptr_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 26);
    }

    pub unsafe fn Emit_34_Label_ptr(this: *mut Self, args: *mut Label) {
        let mut arguments_tuple = make_tuple_Label_ptr_ref(args);
        Self::EmitBytecode(this, 34);
        BytecodeOperandsBase_34_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_34_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 34);
    }

    pub unsafe fn Emit_44_u32_Label_ptr(this: *mut Self, args: u32, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_u32_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 44);
        BytecodeOperandsBase_44_2_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_44_u32_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 44);
    }

    pub unsafe fn Emit_33_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_i32_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 33);
        BytecodeOperandsBase_33_5_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_33_i32_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 33);
    }

    pub unsafe fn Emit_48_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_i32_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 48);
        BytecodeOperandsBase_48_7_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_48_i32_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 48);
    }

    pub unsafe fn Emit_51_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_i32_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 51);
        BytecodeOperandsBase_51_7_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_51_i32_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 51);
    }

    pub unsafe fn Emit_49_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_i32_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 49);
        BytecodeOperandsBase_49_7_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_49_i32_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 49);
    }

    pub unsafe fn Emit_52_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_i32_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 52);
        BytecodeOperandsBase_52_7_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_52_i32_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 52);
    }

    pub unsafe fn Emit_50_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_i32_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 50);
        BytecodeOperandsBase_50_7_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_50_i32_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 50);
    }

    pub unsafe fn Emit_53_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_i32_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 53);
        BytecodeOperandsBase_53_7_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_53_i32_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 53);
    }

    pub unsafe fn Emit_21_u32_Label_ptr(this: *mut Self, args: u32, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_u32_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 21);
        BytecodeOperandsBase_21_3_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_21_u32_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 21);
    }

    pub unsafe fn Emit_23_u32_u32_Label_ptr(this: *mut Self, args: u32, args_2: u32, args_3: *mut Label) {
        let mut arguments_tuple = make_tuple_u32_ref_u32_ref_Label_ptr_ref(args, args_2, args_3);
        Self::EmitBytecode(this, 23);
        BytecodeOperandsBase_23_3_2_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_23_u32_u32_Label_ptr_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 23);
    }

    pub unsafe fn Emit_24_u16_u16_u16_Label_ptr(
        this: *mut Self,
        args: u16,
        args_2: u16,
        args_3: u16,
        args_4: *mut Label,
    ) {
        let mut arguments_tuple = make_tuple_u16_ref_u16_ref_f569(args, args_2, args_3, args_4);
        Self::EmitBytecode(this, 24);
        BytecodeOperandsBase_24_3_3_3_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 24);
    }

    pub unsafe fn Emit_18_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_i32_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 18);
        BytecodeOperandsBase_18_5_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_18_i32_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 18);
    }

    pub unsafe fn Emit_19_c001(this: *mut Self, args: StandardCharacterSet, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_f0ea(args, args_2);
        Self::EmitBytecode(this, 19);
        BytecodeOperandsBase_19_9_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_19_c001_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 19);
    }

    pub unsafe fn Emit_8_i32_i32(this: *mut Self, args: i32, args_2: i32) {
        let mut arguments_tuple = make_tuple_i32_ref_i32_ref(args, args_2);
        Self::EmitBytecode(this, 8);
        BytecodeOperandsBase_8_7_7::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_8_i32_i32_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 8);
    }

    pub unsafe fn Emit_13(this: *mut Self) {
        let mut arguments_tuple = make_tuple();
        Self::EmitBytecode(this, 13);
        BytecodeOperandsBase_13::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_13_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 13);
    }

    pub unsafe fn Emit_16_Label_ptr(this: *mut Self, args: *mut Label) {
        let mut arguments_tuple = make_tuple_Label_ptr_ref(args);
        Self::EmitBytecode(this, 16);
        BytecodeOperandsBase_16_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_16_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 16);
    }

    pub unsafe fn Emit_31_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        let mut arguments_tuple = make_tuple_i32_ref_Label_ptr_ref(args, args_2);
        Self::EmitBytecode(this, 31);
        BytecodeOperandsBase_31_7_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_31_i32_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 31);
    }

    pub unsafe fn Emit_30_i32_i32_Label_ptr(this: *mut Self, args: i32, args_2: i32, args_3: *mut Label) {
        let mut arguments_tuple = make_tuple_i32_ref_i32_ref_Label_ptr_ref(args, args_2, args_3);
        Self::EmitBytecode(this, 30);
        BytecodeOperandsBase_30_7_1_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_30_i32_i32_Label_ptr_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 30);
    }

    pub unsafe fn Emit_29_i32_i32_Label_ptr(this: *mut Self, args: i32, args_2: i32, args_3: *mut Label) {
        let mut arguments_tuple = make_tuple_i32_ref_i32_ref_Label_ptr_ref(args, args_2, args_3);
        Self::EmitBytecode(this, 29);
        BytecodeOperandsBase_29_7_1_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_29_i32_i32_Label_ptr_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 29);
    }

    pub unsafe fn Emit_39_i32_i32_Label_ptr(this: *mut Self, args: i32, args_2: i32, args_3: *mut Label) {
        let mut arguments_tuple = make_tuple_i32_ref_i32_ref_Label_ptr_ref(args, args_2, args_3);
        Self::EmitBytecode(this, 39);
        BytecodeOperandsBase_39_5_6_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_39_i32_i32_Label_ptr_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 39);
    }

    pub unsafe fn Emit_40_i32(this: *mut Self, args: i32) {
        let mut arguments_tuple = make_tuple_i32_ref(args);
        Self::EmitBytecode(this, 40);
        BytecodeOperandsBase_40_5::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_40_i32_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 40);
    }

    pub unsafe fn Emit_41_i32_i32_Label_ptr(this: *mut Self, args: i32, args_2: i32, args_3: *mut Label) {
        let mut arguments_tuple = make_tuple_i32_ref_i32_ref_Label_ptr_ref(args, args_2, args_3);
        Self::EmitBytecode(this, 41);
        BytecodeOperandsBase_41_5_6_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_41_i32_i32_Label_ptr_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 41);
    }

    pub unsafe fn Emit_42_i32(this: *mut Self, args: i32) {
        let mut arguments_tuple = make_tuple_i32_ref(args);
        Self::EmitBytecode(this, 42);
        BytecodeOperandsBase_42_5::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_42_i32_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 42);
    }

    pub unsafe fn Emit_17_i32_i32_Label_ptr(this: *mut Self, args: i32, args_2: i32, args_3: *mut Label) {
        let mut arguments_tuple = make_tuple_i32_ref_i32_ref_Label_ptr_ref(args, args_2, args_3);
        Self::EmitBytecode(this, 17);
        BytecodeOperandsBase_17_5_6_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_17_i32_i32_Label_ptr_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 17);
    }

    pub unsafe fn Emit_37_i32(this: *mut Self, args: i32) {
        let mut arguments_tuple = make_tuple_i32_ref(args);
        Self::EmitBytecode(this, 37);
        BytecodeOperandsBase_37_5::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_37_i32_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 37);
    }

    pub unsafe fn Emit_10(this: *mut Self) {
        let mut arguments_tuple = make_tuple();
        Self::EmitBytecode(this, 10);
        BytecodeOperandsBase_10::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_10_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 10);
    }

    pub unsafe fn Emit_12_i32(this: *mut Self, args: i32) {
        let mut arguments_tuple = make_tuple_i32_ref(args);
        Self::EmitBytecode(this, 12);
        BytecodeOperandsBase_12_7::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_12_i32_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 12);
    }

    pub unsafe fn Emit_2_Label_ptr(this: *mut Self, args: *mut Label) {
        let mut arguments_tuple = make_tuple_Label_ptr_ref(args);
        Self::EmitBytecode(this, 2);
        BytecodeOperandsBase_2_4::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_2_Label_ptr_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 2);
    }

    pub unsafe fn Emit_1(this: *mut Self) {
        let mut arguments_tuple = make_tuple();
        Self::EmitBytecode(this, 1);
        BytecodeOperandsBase_1::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_1_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 1);
    }

    pub unsafe fn Emit_11_i32_StackCheckFlag(this: *mut Self, args: i32, args_2: RegExpMacroAssembler_StackCheckFlag) {
        let mut arguments_tuple = make_tuple_i32_ref_StackCheckFlag_ref(args, args_2);
        Self::EmitBytecode(this, 11);
        BytecodeOperandsBase_11_7_8::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_11_i32_StackCheckFlag_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 11);
    }

    pub unsafe fn Emit_4_i32(this: *mut Self, args: i32) {
        let mut arguments_tuple = make_tuple_i32_ref(args);
        Self::EmitBytecode(this, 4);
        BytecodeOperandsBase_4_7::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_4_i32_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 4);
    }

    pub unsafe fn Emit_6_i32(this: *mut Self, args: i32) {
        let mut arguments_tuple = make_tuple_i32_ref(args);
        Self::EmitBytecode(this, 6);
        BytecodeOperandsBase_6_7::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_6_i32_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 6);
    }

    pub unsafe fn Emit_35_i32(this: *mut Self, args: i32) {
        let mut arguments_tuple = make_tuple_i32_ref(args);
        Self::EmitBytecode(this, 35);
        BytecodeOperandsBase_35_5::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_35_i32_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 35);
    }

    pub unsafe fn Emit_7_i32_i32(this: *mut Self, args: i32, args_2: i32) {
        let mut arguments_tuple = make_tuple_i32_ref_i32_ref(args, args_2);
        Self::EmitBytecode(this, 7);
        BytecodeOperandsBase_7_7_1::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_7_i32_i32_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 7);
    }

    pub unsafe fn Emit_54_i32_i32_d4b5(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: Handle_ByteArray,
        args_4: i32,
        args_5: *mut Label,
        args_6: *mut Label,
    ) {
        let mut arguments_tuple = make_tuple_i32_ref_i32_ref_5948(args, args_2, args_3, args_4, args_5, args_6);
        Self::EmitBytecode(this, 54);
        BytecodeOperandsBase_54_5_5_10_6_4_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda { arguments_tuple: &raw mut arguments_tuple, this_: this },
        );
        Self::Finalize(this, 54);
    }

    pub unsafe fn Emit_56_i32_i32_u32_d910(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: u32,
        args_4: i32,
        args_5: *mut Label,
        args_6: *mut Label,
    ) {
        let mut arguments_tuple = make_tuple_i32_ref_i32_ref_1ecb(args, args_2, args_3, args_4, args_5, args_6);
        Self::EmitBytecode(this, 56);
        BytecodeOperandsBase_56_5_5_3_6_4_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 56);
    }

    pub unsafe fn Emit_55_i32_i32_u32_c59e(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: u32,
        args_4: u32,
        args_5: i32,
        args_6: *mut Label,
        args_7: *mut Label,
    ) {
        let mut arguments_tuple = make_tuple_i32_ref_i32_ref_759c(args, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::EmitBytecode(this, 55);
        BytecodeOperandsBase_55_5_5_3_2_6_4_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_55_i32_i32_u32_c59e_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 55);
    }

    pub unsafe fn Emit_57_i32_i32_u32_2cfd(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: u32,
        args_4: u32,
        args_5: i32,
        args_6: *mut Label,
        args_7: *mut Label,
    ) {
        let mut arguments_tuple = make_tuple_i32_ref_i32_ref_759c(args, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::EmitBytecode(this, 57);
        BytecodeOperandsBase_57_5_5_3_3_6_4_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_57_i32_i32_u32_2cfd_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 57);
    }

    pub unsafe fn Emit_59_i32_i32_u32_7bde(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: u32,
        args_4: u32,
        args_5: i32,
        args_6: u32,
        args_7: u32,
        args_8: u32,
        args_9: u32,
        args_10: *mut Label,
        args_11: *mut Label,
        args_12: *mut Label,
    ) {
        let mut arguments_tuple = make_tuple_i32_ref_i32_ref_0420(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
        );
        Self::EmitBytecode(this, 59);
        BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::Finalize(this, 59);
    }

    pub unsafe fn Emit_60_i32_i32_68af(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: Handle_ByteArray,
        args_4: i32,
        args_5: *mut Label,
        args_6: i32,
        args_7: u32,
        args_8: u32,
        args_9: i32,
        args_10: i32,
        args_11: i32,
        args_12: u32,
        args_13: u32,
        args_14: *mut Label,
        args_15: u32,
        args_16: u32,
        args_17: *mut Label,
        args_18: u32,
        args_19: u32,
        args_20: *mut Label,
    ) {
        let mut arguments_tuple = make_tuple_i32_ref_i32_ref_c6f5(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12, args_13,
            args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        );
        Self::EmitBytecode(this, 60);
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::ForEachOperandWithIndex_Lambda(
            &mut BytecodeWriter_Emit_60_i32_i32_68af_Lambda { arguments_tuple: &raw mut arguments_tuple, this_: this },
        );
        Self::Finalize(this, 60);
    }

    pub unsafe fn Emit_14(this: *mut Self) {
        let mut arguments_tuple = make_tuple();
        Self::EmitBytecode(this, 14);
        BytecodeOperandsBase_14::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_14_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 14);
    }

    pub unsafe fn Emit_3_i32_i32(this: *mut Self, args: i32, args_2: i32) {
        let mut arguments_tuple = make_tuple_i32_ref_i32_ref(args, args_2);
        Self::EmitBytecode(this, 3);
        BytecodeOperandsBase_3_7_5::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_3_i32_i32_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 3);
    }

    pub unsafe fn Emit_5_i32(this: *mut Self, args: i32) {
        let mut arguments_tuple = make_tuple_i32_ref(args);
        Self::EmitBytecode(this, 5);
        BytecodeOperandsBase_5_7::ForEachOperandWithIndex_Lambda(&mut BytecodeWriter_Emit_5_i32_Lambda {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::Finalize(this, 5);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_16_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_34_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_2_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_3_i32_i32_Lambda {
    pub arguments_tuple: *mut tuple_i32_i32,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_7_i32_i32_Lambda {
    pub arguments_tuple: *mut tuple_i32_i32,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_8_i32_i32_Lambda {
    pub arguments_tuple: *mut tuple_i32_i32,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_9_i32_i32_Lambda {
    pub arguments_tuple: *mut tuple_i32_i32,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_27_u16_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_u16_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_28_u16_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_u16_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_29_i32_i32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_i32_i32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_30_i32_i32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_i32_i32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_17_i32_i32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_i32_i32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_39_i32_i32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_i32_i32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_41_i32_i32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_i32_i32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_21_u32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_u32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_43_u32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_u32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_44_u32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_u32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_20_u32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_u32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda {
    pub arguments_tuple: *mut tuple_i32_i32_u32_i32_1dca,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_u16_u16_u16_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_60_i32_i32_68af_Lambda {
    pub arguments_tuple: *mut tuple_i32_i32_4cc9,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda {
    pub arguments_tuple: *mut tuple_i32_i32_7f20,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_26_u16_u16_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_u16_u16_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_25_u16_u16_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_u16_u16_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_42_i32_Lambda {
    pub arguments_tuple: *mut tuple_i32,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_12_i32_Lambda {
    pub arguments_tuple: *mut tuple_i32,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_40_i32_Lambda {
    pub arguments_tuple: *mut tuple_i32,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_5_i32_Lambda {
    pub arguments_tuple: *mut tuple_i32,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_6_i32_Lambda {
    pub arguments_tuple: *mut tuple_i32,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_35_i32_Lambda {
    pub arguments_tuple: *mut tuple_i32,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_15_i32_Lambda {
    pub arguments_tuple: *mut tuple_i32,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_37_i32_Lambda {
    pub arguments_tuple: *mut tuple_i32,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_4_i32_Lambda {
    pub arguments_tuple: *mut tuple_i32,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_36_i32_Lambda {
    pub arguments_tuple: *mut tuple_i32,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_23_u32_u32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_u32_u32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_46_u32_u32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_u32_u32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_22_u32_u32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_u32_u32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_45_u32_u32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_u32_u32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_53_i32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_i32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_49_i32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_i32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_32_i32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_i32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_52_i32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_i32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_18_i32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_i32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_31_i32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_i32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_47_i32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_i32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_50_i32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_i32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_33_i32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_i32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_51_i32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_i32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_48_i32_Label_ptr_Lambda {
    pub arguments_tuple: *mut tuple_i32_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_19_c001_Lambda {
    pub arguments_tuple: *mut tuple_StandardCharacterSet_Label_ptr,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_57_i32_i32_u32_2cfd_Lambda {
    pub arguments_tuple: *mut tuple_i32_i32_u32_u32_3a6f,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_55_i32_i32_u32_c59e_Lambda {
    pub arguments_tuple: *mut tuple_i32_i32_u32_u32_3a6f,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_14_Lambda {
    pub arguments_tuple: *mut tuple,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_13_Lambda {
    pub arguments_tuple: *mut tuple,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_10_Lambda {
    pub arguments_tuple: *mut tuple,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_1_Lambda {
    pub arguments_tuple: *mut tuple,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_38_Label_ptr_Handle_ByteArray_Lambda {
    pub arguments_tuple: *mut tuple_Label_ptr_Handle_ByteArray,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_11_i32_StackCheckFlag_Lambda {
    pub arguments_tuple: *mut tuple_i32_StackCheckFlag,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda {
    pub arguments_tuple: *mut tuple_i32_i32_u32_u32_056c,
    pub this_: *mut BytecodeWriter,
}

impl BytecodeWriter_Emit_15_i32_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_36_i32_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_0_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_40_i32_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_42_i32_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_37_i32_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_12_i32_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_4_i32_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_6_i32_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_35_i32_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_5_i32_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_9_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_8_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_7_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_1_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_3_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_i32((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_i32_u32_6218((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_3_3(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_3_i32_i32_u32_91c1((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_6_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 6;
        let value = *get_2_i32_i32_u32_c166((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_i32_u32_4a44((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_4_4(this: *const Self) {
        let offset: i32 = 12;
        let value = *get_4_i32_i32_u32_a5f2((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_5_5(this: *const Self) {
        let offset: i32 = 16;
        let value = *get_5_i32_i32_u32_7da0((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_i32_u32_47ef((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_2_i32_i32_u32_0142((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_3_3(this: *const Self) {
        let offset: i32 = 12;
        let value = *get_3_i32_i32_u32_dec9((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_5_5(this: *const Self) {
        let offset: i32 = 20;
        let value = *get_5_i32_i32_u32_e1b2((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_7_7(this: *const Self) {
        let offset: i32 = 28;
        let value = *get_7_i32_i32_u32_42aa((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_i32_u32_da8a((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_6_6(this: *const Self) {
        let offset: i32 = 24;
        let value = *get_6_i32_i32_u32_b372((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_8_8(this: *const Self) {
        let offset: i32 = 32;
        let value = *get_8_i32_i32_u32_e807((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_4_4(this: *const Self) {
        let offset: i32 = 16;
        let value = *get_4_i32_i32_u32_25e4((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_6_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_11_11(this: *const Self) {
        let offset: i32 = 44;
        let value = *get_11_i32_i32_u32_a05b((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_9_9(this: *const Self) {
        let offset: i32 = 36;
        let value = *get_9_i32_i32_u32_c659((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_10_10(this: *const Self) {
        let offset: i32 = 40;
        let value = *get_10_i32_i32_u32_c27a((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_55_i32_i32_u32_c59e_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_i32_u32_15db((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_4_4(this: *const Self) {
        let offset: i32 = 12;
        let value = *get_4_i32_i32_u32_40d0((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_6_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 6;
        let value = *get_2_i32_i32_u32_8999((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_i32_u32_e3bb((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_3_3(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_3_i32_i32_u32_368d((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_5_5(this: *const Self) {
        let offset: i32 = 16;
        let value = *get_5_i32_i32_u32_51c6((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_6_6(this: *const Self) {
        let offset: i32 = 20;
        let value = *get_6_i32_i32_u32_f727((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_57_i32_i32_u32_2cfd_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_i32_u32_15db((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_4_4(this: *const Self) {
        let offset: i32 = 12;
        let value = *get_4_i32_i32_u32_40d0((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_6_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 6;
        let value = *get_2_i32_i32_u32_8999((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_3_3(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_3_i32_i32_u32_368d((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_i32_u32_e3bb((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_5_5(this: *const Self) {
        let offset: i32 = 16;
        let value = *get_5_i32_i32_u32_51c6((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_6_6(this: *const Self) {
        let offset: i32 = 20;
        let value = *get_6_i32_i32_u32_f727((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_60_i32_i32_68af_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_i32_762b((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_i32_0feb((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_2_i32_i32_6317((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_10_Handle_ByteArray((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_3_3(this: *const Self) {
        let offset: i32 = 24;
        let value = *get_3_i32_i32_e24e((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_6_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_5_5(this: *const Self) {
        let offset: i32 = 32;
        let value = *get_5_i32_i32_979b((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_4_4(this: *const Self) {
        let offset: i32 = 28;
        let value = *get_4_i32_i32_55a1((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_6_6(this: *const Self) {
        let offset: i32 = 36;
        let value = *get_6_i32_i32_174e((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_7_7(this: *const Self) {
        let offset: i32 = 40;
        let value = *get_7_i32_i32_1996((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_8_8(this: *const Self) {
        let offset: i32 = 44;
        let value = *get_8_i32_i32_6614((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_9_9(this: *const Self) {
        let offset: i32 = 48;
        let value = *get_9_i32_i32_9b31((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_6_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_10_10(this: *const Self) {
        let offset: i32 = 52;
        let value = *get_10_i32_i32_9f64((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_11_11(this: *const Self) {
        let offset: i32 = 56;
        let value = *get_11_i32_i32_bc46((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_12_12(this: *const Self) {
        let offset: i32 = 60;
        let value = *get_12_i32_i32_5b12((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_13_13(this: *const Self) {
        let offset: i32 = 64;
        let value = *get_13_i32_i32_0b54((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_14_14(this: *const Self) {
        let offset: i32 = 68;
        let value = *get_14_i32_i32_f0f8((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_15_15(this: *const Self) {
        let offset: i32 = 72;
        let value = *get_15_i32_i32_813c((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_16_16(this: *const Self) {
        let offset: i32 = 76;
        let value = *get_16_i32_i32_2262((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_17_17(this: *const Self) {
        let offset: i32 = 80;
        let value = *get_17_i32_i32_4913((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_18_18(this: *const Self) {
        let offset: i32 = 84;
        let value = *get_18_i32_i32_488d((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_19_19(this: *const Self) {
        let offset: i32 = 88;
        let value = *get_19_i32_i32_f6bc((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_i32_d149((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_3_3(this: *const Self) {
        let offset: i32 = 24;
        let value = *get_3_i32_i32_8312((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_6_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_i32_a706((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_4_4(this: *const Self) {
        let offset: i32 = 28;
        let value = *get_4_i32_i32_04db((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_5_5(this: *const Self) {
        let offset: i32 = 32;
        let value = *get_5_i32_i32_bd57((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_2_i32_i32_de83((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_10_Handle_ByteArray((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_30_i32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_1_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_2_i32_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_29_i32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_1_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_2_i32_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_39_i32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_6_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_2_i32_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_41_i32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_6_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_2_i32_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_17_i32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_6_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_2_i32_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_47_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_33_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_48_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_51_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_49_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_52_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_50_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_53_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_18_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_5_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_31_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_11_i32_StackCheckFlag_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_i32_StackCheckFlag((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_7_i32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_i32_StackCheckFlag((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_8_StackCheckFlag((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_45_u32_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_0_u32_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_1_u32_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 12;
        let value = *get_2_u32_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_46_u32_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_0_u32_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_1_u32_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 12;
        let value = *get_2_u32_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_22_u32_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_u32_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_u32_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_2_u32_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_23_u32_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_u32_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_u32_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_2_u32_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_43_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_0_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_1_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_20_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_44_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_0_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_2_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_1_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_21_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u32((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_u32_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_u16_u16_u16_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u16((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 6;
        let value = *get_2_u16_u16_u16_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u16((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_u16_u16_u16_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u16((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_3_3(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_3_u16_u16_u16_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_25_u16_u16_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_u16_u16_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u16((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_2_u16_u16_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_u16_u16_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u16((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_26_u16_u16_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_u16_u16_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u16((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_2_2(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_2_u16_u16_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_u16_u16_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u16((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_28_u16_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_u16_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u16((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_u16_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_27_u16_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 2;
        let value = *get_0_u16_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_3_u16((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_u16_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_34_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_0_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_16_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_0_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_2_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_0_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_38_Label_ptr_Handle_ByteArray_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_0_Label_ptr_Handle_ByteArray((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 8;
        let value = *get_1_Label_ptr_Handle_ByteArray((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_10_Handle_ByteArray((*this).this_, value, offset);
    }
}

impl BytecodeWriter_Emit_19_c001_Lambda {
    #[inline]
    pub unsafe fn call_0_0(this: *const Self) {
        let offset: i32 = 1;
        let value = *get_0_StandardCharacterSet_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_9_StandardCharacterSet((*this).this_, value, offset);
    }

    #[inline]
    pub unsafe fn call_1_1(this: *const Self) {
        let offset: i32 = 4;
        let value = *get_1_StandardCharacterSet_Label_ptr((*this).arguments_tuple);
        BytecodeWriter::EmitOperand_4_Label_ptr((*this).this_, value, offset);
    }
}

impl BytecodeWriter {
    pub unsafe fn GetCheckedBasicOperandValue_6_i32(this: *mut Self, value: i32) -> i32 { value }

    pub unsafe fn GetCheckedBasicOperandValue_3_u32(this: *mut Self, value: u32) -> u16 { value as u16 }

    pub unsafe fn GetCheckedBasicOperandValue_3_u16(this: *mut Self, value: u16) -> u16 { value }

    pub unsafe fn GetCheckedBasicOperandValue_0_i32(this: *mut Self, value: i32) -> i16 { value as i16 }

    pub unsafe fn GetCheckedBasicOperandValue_0_i16(this: *mut Self, value: i16) -> i16 { value }

    pub unsafe fn GetCheckedBasicOperandValue_1_i32(this: *mut Self, value: i32) -> i32 { value }

    pub unsafe fn GetCheckedBasicOperandValue_4_u32(this: *mut Self, value: u32) -> u32 { value }

    pub unsafe fn GetCheckedBasicOperandValue_5_i32(this: *mut Self, value: i32) -> i16 { value as i16 }

    pub unsafe fn GetCheckedBasicOperandValue_5_i16(this: *mut Self, value: i16) -> i16 { value }

    pub unsafe fn GetCheckedBasicOperandValue_7_i32(this: *mut Self, value: i32) -> u16 { value as u16 }

    pub unsafe fn GetCheckedBasicOperandValue_7_u16(this: *mut Self, value: u16) -> u16 { value }

    pub unsafe fn GetCheckedBasicOperandValue_8_StackCheckFlag(
        this: *mut Self,
        value: RegExpMacroAssembler_StackCheckFlag,
    ) -> u8 {
        value
    }

    pub unsafe fn GetCheckedBasicOperandValue_9_StandardCharacterSet(
        this: *mut Self,
        value: StandardCharacterSet,
    ) -> i8 {
        value
    }

    pub unsafe fn GetCheckedBasicOperandValue_2_u32(this: *mut Self, value: u32) -> u32 { value }

    pub unsafe fn EmitOperand_6_i32(this: *mut Self, value: i32, offset: i32) {
        Self::Emit_i32(this, Self::GetCheckedBasicOperandValue_6_i32(this, value), offset);
    }

    pub unsafe fn EmitOperand_3_u32(this: *mut Self, value: u32, offset: i32) {
        Self::Emit_u16(this, Self::GetCheckedBasicOperandValue_3_u32(this, value), offset);
    }

    pub unsafe fn EmitOperand_3_u16(this: *mut Self, value: u16, offset: i32) {
        Self::Emit_u16(this, Self::GetCheckedBasicOperandValue_3_u16(this, value), offset);
    }

    pub unsafe fn EmitOperand_0_i32(this: *mut Self, value: i32, offset: i32) {
        Self::Emit_i16(this, Self::GetCheckedBasicOperandValue_0_i32(this, value), offset);
    }

    pub unsafe fn EmitOperand_0_i16(this: *mut Self, value: i16, offset: i32) {
        Self::Emit_i16(this, Self::GetCheckedBasicOperandValue_0_i16(this, value), offset);
    }

    pub unsafe fn EmitOperand_1_i32(this: *mut Self, value: i32, offset: i32) {
        Self::Emit_i32(this, Self::GetCheckedBasicOperandValue_1_i32(this, value), offset);
    }

    pub unsafe fn EmitOperand_4_u32(this: *mut Self, value: u32, offset: i32) {
        map_i32_i32_less_i32_9142::emplace_i32_i32(
            &raw mut (*this).jump_edges_.base,
            &mut (*this).pc_.wrapping_add(offset),
            &mut (value as i32),
        );
        Self::Emit_u32(this, Self::GetCheckedBasicOperandValue_4_u32(this, value), offset);
    }

    pub unsafe fn EmitOperand_5_i32(this: *mut Self, value: i32, offset: i32) {
        Self::Emit_i16(this, Self::GetCheckedBasicOperandValue_5_i32(this, value), offset);
    }

    pub unsafe fn EmitOperand_5_i16(this: *mut Self, value: i16, offset: i32) {
        Self::Emit_i16(this, Self::GetCheckedBasicOperandValue_5_i16(this, value), offset);
    }

    pub unsafe fn EmitOperand_7_i32(this: *mut Self, value: i32, offset: i32) {
        Self::Emit_u16(this, Self::GetCheckedBasicOperandValue_7_i32(this, value), offset);
    }

    pub unsafe fn EmitOperand_7_u16(this: *mut Self, value: u16, offset: i32) {
        Self::Emit_u16(this, Self::GetCheckedBasicOperandValue_7_u16(this, value), offset);
    }

    pub unsafe fn EmitOperand_8_StackCheckFlag(
        this: *mut Self,
        value: RegExpMacroAssembler_StackCheckFlag,
        offset: i32,
    ) {
        Self::Emit_u8(this, Self::GetCheckedBasicOperandValue_8_StackCheckFlag(this, value), offset);
    }

    pub unsafe fn EmitOperand_9_StandardCharacterSet(this: *mut Self, value: StandardCharacterSet, offset: i32) {
        Self::Emit_i8(this, Self::GetCheckedBasicOperandValue_9_StandardCharacterSet(this, value), offset);
    }

    pub unsafe fn EmitOperand_2_u32(this: *mut Self, value: u32, offset: i32) {
        Self::Emit_u32(this, Self::GetCheckedBasicOperandValue_2_u32(this, value), offset);
    }

    pub unsafe fn PatchJump(this: *mut Self, target: i32, absolute_offset: i32) {
        Self::OverwriteValue_u32(this, target as u32, absolute_offset);
        *map_i32_i32_less_i32_9142::op_index(&raw mut (*this).jump_edges_.base, &raw const absolute_offset) = target;
    }

    pub unsafe fn EmitOperand_4_Label_ptr(this: *mut Self, label: *mut Label, offset: i32) {
        let current_pc: i32 = (*this).pc_.wrapping_add(offset);
        let mut pos: i32 = 0;
        if (*label).is_bound() {
            pos = (*label).pos();
            map_i32_i32_less_i32_9142::__Cr_emplace_i32_ref_i32_ref_i32_ref_i32_ref_1185_94913(
                &raw mut (*this).jump_edges_.base,
                &raw const current_pc,
                &raw mut pos,
            );
        } else {
            if (*label).is_linked() {
                pos = (*label).pos();
            }
            Label::link_to(label, current_pc, Label::kFar);
        }
        Self::Emit_u32(this, pos as u32, offset);
    }

    pub unsafe fn EmitOperand_10_Handle_ByteArray(this: *mut Self, table: Handle_ByteArray, offset: i32) {
        let mut i: i32 = 0;
        while i < RegExpMacroAssembler::kTableSize {
            let mut byte: u8 = 0;
            for j in 0..kBitsPerByte {
                if PrimitiveArrayBase_ByteArray_u8::get(
                    table.op_arrow().op_arrow() as *const PrimitiveArrayBase_ByteArray_u8,
                    i.wrapping_add(j),
                ) != 0
                {
                    byte |= 1i32.wrapping_shl(j as u32) as u8;
                }
            }
            Self::Emit_u8(this, byte, offset.wrapping_add(i / kBitsPerByte));
            i = i.wrapping_add(kBitsPerByte);
        }
    }

    pub unsafe fn EmitOperand_10_const_u8_ptr(this: *mut Self, src: *const u8, offset: i32) {
        // The emitted table operand is 16 bytes long.
        let cursor = src as *const u32;
        for i in 0..BytecodeWriter_EmitOperand_10_const_u8_ptr_kWordCount {
            Self::Emit_u32(this, *cursor.offset(i as isize), offset.wrapping_add(i.wrapping_mul(kInt32Size)));
        }
    }
}

pub const BytecodeWriter_EmitOperand_10_const_u8_ptr_kWordCount: i32 =
    RegExpMacroAssembler::kTableSize / (kBitsPerByte * kInt32Size);

impl BytecodeGenerator {
    pub unsafe fn Emit_47_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_47_i32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_47_i32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_47_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_47_i32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_15_i32(this: *mut Self, args: i32) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_15_i32_Lambda { this_: this };
        BytecodeWriter::Emit_15_i32(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_15_i32_Lambda::call_i32(&raw const fix_label, args),
        );
    }

    pub unsafe fn Emit_9_i32_i32(this: *mut Self, args: i32, args_2: i32) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_9_i32_i32_Lambda { this_: this };
        BytecodeWriter::Emit_9_i32_i32(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_9_i32_i32_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_9_i32_i32_Lambda::call_i32(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_45_u32_u32_Label_ptr(this: *mut Self, args: u32, args_2: u32, args_3: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_45_u32_u32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_45_u32_u32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_45_u32_u32_Label_ptr_Lambda::call_u32(&raw const fix_label, args),
            BytecodeGenerator_Emit_45_u32_u32_Label_ptr_Lambda::call_u32(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_45_u32_u32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_3),
        );
    }

    pub unsafe fn Emit_46_u32_u32_Label_ptr(this: *mut Self, args: u32, args_2: u32, args_3: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_46_u32_u32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_46_u32_u32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_46_u32_u32_Label_ptr_Lambda::call_u32(&raw const fix_label, args),
            BytecodeGenerator_Emit_46_u32_u32_Label_ptr_Lambda::call_u32(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_46_u32_u32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_3),
        );
    }

    pub unsafe fn Emit_36_i32(this: *mut Self, args: i32) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_36_i32_Lambda { this_: this };
        BytecodeWriter::Emit_36_i32(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_36_i32_Lambda::call_i32(&raw const fix_label, args),
        );
    }

    pub unsafe fn Emit_43_u32_Label_ptr(this: *mut Self, args: u32, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_43_u32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_43_u32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_43_u32_Label_ptr_Lambda::call_u32(&raw const fix_label, args),
            BytecodeGenerator_Emit_43_u32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_32_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_32_i32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_32_i32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_32_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_32_i32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_38_Label_ptr_Handle_ByteArray(this: *mut Self, args: *mut Label, args_2: Handle_ByteArray) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_38_Label_ptr_Handle_ByteArray_Lambda { this_: this };
        BytecodeWriter::Emit_38_Label_ptr_Handle_ByteArray(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_38_Label_ptr_Handle_ByteArray_Lambda::call_Label_ptr(&raw const fix_label, args),
            BytecodeGenerator_Emit_38_Label_ptr_Handle_ByteArray_Lambda::call_Handle_ByteArray(
                &raw const fix_label,
                args_2,
            ),
        );
    }

    pub unsafe fn Emit_20_u32_Label_ptr(this: *mut Self, args: u32, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_20_u32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_20_u32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_20_u32_Label_ptr_Lambda::call_u32(&raw const fix_label, args),
            BytecodeGenerator_Emit_20_u32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_22_u32_u32_Label_ptr(this: *mut Self, args: u32, args_2: u32, args_3: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_22_u32_u32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_22_u32_u32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_22_u32_u32_Label_ptr_Lambda::call_u32(&raw const fix_label, args),
            BytecodeGenerator_Emit_22_u32_u32_Label_ptr_Lambda::call_u32(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_22_u32_u32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_3),
        );
    }

    pub unsafe fn Emit_28_u16_Label_ptr(this: *mut Self, args: u16, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_28_u16_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_28_u16_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_28_u16_Label_ptr_Lambda::call_u16(&raw const fix_label, args),
            BytecodeGenerator_Emit_28_u16_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_25_u16_u16_Label_ptr(this: *mut Self, args: u16, args_2: u16, args_3: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_25_u16_u16_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_25_u16_u16_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_25_u16_u16_Label_ptr_Lambda::call_u16(&raw const fix_label, args),
            BytecodeGenerator_Emit_25_u16_u16_Label_ptr_Lambda::call_u16(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_25_u16_u16_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_3),
        );
    }

    pub unsafe fn Emit_27_u16_Label_ptr(this: *mut Self, args: u16, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_27_u16_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_27_u16_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_27_u16_Label_ptr_Lambda::call_u16(&raw const fix_label, args),
            BytecodeGenerator_Emit_27_u16_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_26_u16_u16_Label_ptr(this: *mut Self, args: u16, args_2: u16, args_3: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_26_u16_u16_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_26_u16_u16_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_26_u16_u16_Label_ptr_Lambda::call_u16(&raw const fix_label, args),
            BytecodeGenerator_Emit_26_u16_u16_Label_ptr_Lambda::call_u16(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_26_u16_u16_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_3),
        );
    }

    pub unsafe fn Emit_34_Label_ptr(this: *mut Self, args: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_34_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_34_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_34_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args),
        );
    }

    pub unsafe fn Emit_44_u32_Label_ptr(this: *mut Self, args: u32, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_44_u32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_44_u32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_44_u32_Label_ptr_Lambda::call_u32(&raw const fix_label, args),
            BytecodeGenerator_Emit_44_u32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_33_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_33_i32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_33_i32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_33_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_33_i32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_48_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_48_i32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_48_i32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_48_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_48_i32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_51_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_51_i32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_51_i32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_51_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_51_i32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_49_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_49_i32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_49_i32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_49_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_49_i32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_52_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_52_i32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_52_i32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_52_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_52_i32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_50_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_50_i32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_50_i32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_50_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_50_i32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_53_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_53_i32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_53_i32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_53_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_53_i32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_21_u32_Label_ptr(this: *mut Self, args: u32, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_21_u32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_21_u32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_21_u32_Label_ptr_Lambda::call_u32(&raw const fix_label, args),
            BytecodeGenerator_Emit_21_u32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_23_u32_u32_Label_ptr(this: *mut Self, args: u32, args_2: u32, args_3: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_23_u32_u32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_23_u32_u32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_23_u32_u32_Label_ptr_Lambda::call_u32(&raw const fix_label, args),
            BytecodeGenerator_Emit_23_u32_u32_Label_ptr_Lambda::call_u32(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_23_u32_u32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_3),
        );
    }

    pub unsafe fn Emit_24_u16_u16_u16_Label_ptr(
        this: *mut Self,
        args: u16,
        args_2: u16,
        args_3: u16,
        args_4: *mut Label,
    ) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_24_u16_u16_u16_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_24_u16_u16_u16_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_24_u16_u16_u16_Label_ptr_Lambda::call_u16(&raw const fix_label, args),
            BytecodeGenerator_Emit_24_u16_u16_u16_Label_ptr_Lambda::call_u16(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_24_u16_u16_u16_Label_ptr_Lambda::call_u16(&raw const fix_label, args_3),
            BytecodeGenerator_Emit_24_u16_u16_u16_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_4),
        );
    }

    pub unsafe fn Emit_18_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_18_i32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_18_i32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_18_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_18_i32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_19_3ddf(this: *mut Self, args: StandardCharacterSet, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_19_3ddf_Lambda { this_: this };
        BytecodeWriter::Emit_19_c001(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_19_3ddf_Lambda::call_StandardCharacterSet(&raw const fix_label, args),
            BytecodeGenerator_Emit_19_3ddf_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_8_i32_i32(this: *mut Self, args: i32, args_2: i32) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_8_i32_i32_Lambda { this_: this };
        BytecodeWriter::Emit_8_i32_i32(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_8_i32_i32_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_8_i32_i32_Lambda::call_i32(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_13(this: *mut Self) {
        // Converts nullptr labels into our internal backtrack_ label.
        BytecodeWriter::Emit_13(&raw mut (*this).base_BytecodeWriter);
    }

    pub unsafe fn Emit_16_Label_ptr(this: *mut Self, args: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_16_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_16_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_16_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args),
        );
    }

    pub unsafe fn Emit_31_i32_Label_ptr(this: *mut Self, args: i32, args_2: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_31_i32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_31_i32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_31_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_31_i32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_30_i32_i32_Label_ptr(this: *mut Self, args: i32, args_2: i32, args_3: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_30_i32_i32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_30_i32_i32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_30_i32_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_30_i32_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_30_i32_i32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_3),
        );
    }

    pub unsafe fn Emit_29_i32_i32_Label_ptr(this: *mut Self, args: i32, args_2: i32, args_3: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_29_i32_i32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_29_i32_i32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_29_i32_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_29_i32_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_29_i32_i32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_3),
        );
    }

    pub unsafe fn Emit_39_i32_i32_Label_ptr(this: *mut Self, args: i32, args_2: i32, args_3: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_39_i32_i32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_39_i32_i32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_39_i32_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_39_i32_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_39_i32_i32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_3),
        );
    }

    pub unsafe fn Emit_40_i32(this: *mut Self, args: i32) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_40_i32_Lambda { this_: this };
        BytecodeWriter::Emit_40_i32(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_40_i32_Lambda::call_i32(&raw const fix_label, args),
        );
    }

    pub unsafe fn Emit_41_i32_i32_Label_ptr(this: *mut Self, args: i32, args_2: i32, args_3: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_41_i32_i32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_41_i32_i32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_41_i32_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_41_i32_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_41_i32_i32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_3),
        );
    }

    pub unsafe fn Emit_42_i32(this: *mut Self, args: i32) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_42_i32_Lambda { this_: this };
        BytecodeWriter::Emit_42_i32(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_42_i32_Lambda::call_i32(&raw const fix_label, args),
        );
    }

    pub unsafe fn Emit_17_i32_i32_Label_ptr(this: *mut Self, args: i32, args_2: i32, args_3: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_17_i32_i32_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_17_i32_i32_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_17_i32_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_17_i32_i32_Label_ptr_Lambda::call_i32(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_17_i32_i32_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args_3),
        );
    }

    pub unsafe fn Emit_37_i32(this: *mut Self, args: i32) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_37_i32_Lambda { this_: this };
        BytecodeWriter::Emit_37_i32(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_37_i32_Lambda::call_i32(&raw const fix_label, args),
        );
    }

    pub unsafe fn Emit_10(this: *mut Self) {
        // Converts nullptr labels into our internal backtrack_ label.
        BytecodeWriter::Emit_10(&raw mut (*this).base_BytecodeWriter);
    }

    pub unsafe fn Emit_12_i32(this: *mut Self, args: i32) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_12_i32_Lambda { this_: this };
        BytecodeWriter::Emit_12_i32(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_12_i32_Lambda::call_i32(&raw const fix_label, args),
        );
    }

    pub unsafe fn Emit_2_Label_ptr(this: *mut Self, args: *mut Label) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_2_Label_ptr_Lambda { this_: this };
        BytecodeWriter::Emit_2_Label_ptr(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_2_Label_ptr_Lambda::call_Label_ptr(&raw const fix_label, args),
        );
    }

    pub unsafe fn Emit_1(this: *mut Self) {
        // Converts nullptr labels into our internal backtrack_ label.
        BytecodeWriter::Emit_1(&raw mut (*this).base_BytecodeWriter);
    }

    pub unsafe fn Emit_11_i32_StackCheckFlag(this: *mut Self, args: i32, args_2: RegExpMacroAssembler_StackCheckFlag) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_11_i32_StackCheckFlag_Lambda { this_: this };
        BytecodeWriter::Emit_11_i32_StackCheckFlag(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_11_i32_StackCheckFlag_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_11_i32_StackCheckFlag_Lambda::call_StackCheckFlag(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_4_i32(this: *mut Self, args: i32) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_4_i32_Lambda { this_: this };
        BytecodeWriter::Emit_4_i32(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_4_i32_Lambda::call_i32(&raw const fix_label, args),
        );
    }

    pub unsafe fn Emit_6_i32(this: *mut Self, args: i32) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_6_i32_Lambda { this_: this };
        BytecodeWriter::Emit_6_i32(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_6_i32_Lambda::call_i32(&raw const fix_label, args),
        );
    }

    pub unsafe fn Emit_35_i32(this: *mut Self, args: i32) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_35_i32_Lambda { this_: this };
        BytecodeWriter::Emit_35_i32(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_35_i32_Lambda::call_i32(&raw const fix_label, args),
        );
    }

    pub unsafe fn Emit_7_i32_i32(this: *mut Self, args: i32, args_2: i32) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_7_i32_i32_Lambda { this_: this };
        BytecodeWriter::Emit_7_i32_i32(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_7_i32_i32_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_7_i32_i32_Lambda::call_i32(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_54_i32_i32_83fc(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: Handle_ByteArray,
        args_4: i32,
        args_5: *mut Label,
        args_6: *mut Label,
    ) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_54_i32_i32_83fc_Lambda { this_: this };
        BytecodeWriter::Emit_54_i32_i32_d4b5(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_54_i32_i32_83fc_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_54_i32_i32_83fc_Lambda::call_i32(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_54_i32_i32_83fc_Lambda::call_Handle_ByteArray(&raw const fix_label, args_3),
            BytecodeGenerator_Emit_54_i32_i32_83fc_Lambda::call_i32(&raw const fix_label, args_4),
            BytecodeGenerator_Emit_54_i32_i32_83fc_Lambda::call_Label_ptr(&raw const fix_label, args_5),
            BytecodeGenerator_Emit_54_i32_i32_83fc_Lambda::call_Label_ptr(&raw const fix_label, args_6),
        );
    }

    pub unsafe fn Emit_56_i32_i32_u32_fe3d(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: u32,
        args_4: i32,
        args_5: *mut Label,
        args_6: *mut Label,
    ) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_56_i32_i32_u32_fe3d_Lambda { this_: this };
        BytecodeWriter::Emit_56_i32_i32_u32_d910(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_56_i32_i32_u32_fe3d_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_56_i32_i32_u32_fe3d_Lambda::call_i32(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_56_i32_i32_u32_fe3d_Lambda::call_u32(&raw const fix_label, args_3),
            BytecodeGenerator_Emit_56_i32_i32_u32_fe3d_Lambda::call_i32(&raw const fix_label, args_4),
            BytecodeGenerator_Emit_56_i32_i32_u32_fe3d_Lambda::call_Label_ptr(&raw const fix_label, args_5),
            BytecodeGenerator_Emit_56_i32_i32_u32_fe3d_Lambda::call_Label_ptr(&raw const fix_label, args_6),
        );
    }

    pub unsafe fn Emit_55_i32_i32_u32_82e6(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: u32,
        args_4: u32,
        args_5: i32,
        args_6: *mut Label,
        args_7: *mut Label,
    ) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_55_i32_i32_u32_82e6_Lambda { this_: this };
        BytecodeWriter::Emit_55_i32_i32_u32_c59e(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_55_i32_i32_u32_82e6_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_55_i32_i32_u32_82e6_Lambda::call_i32(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_55_i32_i32_u32_82e6_Lambda::call_u32(&raw const fix_label, args_3),
            BytecodeGenerator_Emit_55_i32_i32_u32_82e6_Lambda::call_u32(&raw const fix_label, args_4),
            BytecodeGenerator_Emit_55_i32_i32_u32_82e6_Lambda::call_i32(&raw const fix_label, args_5),
            BytecodeGenerator_Emit_55_i32_i32_u32_82e6_Lambda::call_Label_ptr(&raw const fix_label, args_6),
            BytecodeGenerator_Emit_55_i32_i32_u32_82e6_Lambda::call_Label_ptr(&raw const fix_label, args_7),
        );
    }

    pub unsafe fn Emit_57_i32_i32_u32_3e0a(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: u32,
        args_4: u32,
        args_5: i32,
        args_6: *mut Label,
        args_7: *mut Label,
    ) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_57_i32_i32_u32_3e0a_Lambda { this_: this };
        BytecodeWriter::Emit_57_i32_i32_u32_2cfd(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_57_i32_i32_u32_3e0a_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_57_i32_i32_u32_3e0a_Lambda::call_i32(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_57_i32_i32_u32_3e0a_Lambda::call_u32(&raw const fix_label, args_3),
            BytecodeGenerator_Emit_57_i32_i32_u32_3e0a_Lambda::call_u32(&raw const fix_label, args_4),
            BytecodeGenerator_Emit_57_i32_i32_u32_3e0a_Lambda::call_i32(&raw const fix_label, args_5),
            BytecodeGenerator_Emit_57_i32_i32_u32_3e0a_Lambda::call_Label_ptr(&raw const fix_label, args_6),
            BytecodeGenerator_Emit_57_i32_i32_u32_3e0a_Lambda::call_Label_ptr(&raw const fix_label, args_7),
        );
    }

    pub unsafe fn Emit_59_i32_i32_u32_9c0c(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: u32,
        args_4: u32,
        args_5: i32,
        args_6: u32,
        args_7: u32,
        args_8: u32,
        args_9: u32,
        args_10: *mut Label,
        args_11: *mut Label,
        args_12: *mut Label,
    ) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_59_i32_i32_u32_9c0c_Lambda { this_: this };
        BytecodeWriter::Emit_59_i32_i32_u32_7bde(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_59_i32_i32_u32_9c0c_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_59_i32_i32_u32_9c0c_Lambda::call_i32(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_59_i32_i32_u32_9c0c_Lambda::call_u32(&raw const fix_label, args_3),
            BytecodeGenerator_Emit_59_i32_i32_u32_9c0c_Lambda::call_u32(&raw const fix_label, args_4),
            BytecodeGenerator_Emit_59_i32_i32_u32_9c0c_Lambda::call_i32(&raw const fix_label, args_5),
            BytecodeGenerator_Emit_59_i32_i32_u32_9c0c_Lambda::call_u32(&raw const fix_label, args_6),
            BytecodeGenerator_Emit_59_i32_i32_u32_9c0c_Lambda::call_u32(&raw const fix_label, args_7),
            BytecodeGenerator_Emit_59_i32_i32_u32_9c0c_Lambda::call_u32(&raw const fix_label, args_8),
            BytecodeGenerator_Emit_59_i32_i32_u32_9c0c_Lambda::call_u32(&raw const fix_label, args_9),
            BytecodeGenerator_Emit_59_i32_i32_u32_9c0c_Lambda::call_Label_ptr(&raw const fix_label, args_10),
            BytecodeGenerator_Emit_59_i32_i32_u32_9c0c_Lambda::call_Label_ptr(&raw const fix_label, args_11),
            BytecodeGenerator_Emit_59_i32_i32_u32_9c0c_Lambda::call_Label_ptr(&raw const fix_label, args_12),
        );
    }

    pub unsafe fn Emit_60_i32_i32_a6ee(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: Handle_ByteArray,
        args_4: i32,
        args_5: *mut Label,
        args_6: i32,
        args_7: u32,
        args_8: u32,
        args_9: i32,
        args_10: i32,
        args_11: i32,
        args_12: u32,
        args_13: u32,
        args_14: *mut Label,
        args_15: u32,
        args_16: u32,
        args_17: *mut Label,
        args_18: u32,
        args_19: u32,
        args_20: *mut Label,
    ) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda { this_: this };
        BytecodeWriter::Emit_60_i32_i32_68af(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_i32(&raw const fix_label, args_2),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_Handle_ByteArray(&raw const fix_label, args_3),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_i32(&raw const fix_label, args_4),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_Label_ptr(&raw const fix_label, args_5),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_i32(&raw const fix_label, args_6),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_u32(&raw const fix_label, args_7),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_u32(&raw const fix_label, args_8),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_i32(&raw const fix_label, args_9),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_i32(&raw const fix_label, args_10),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_i32(&raw const fix_label, args_11),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_u32(&raw const fix_label, args_12),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_u32(&raw const fix_label, args_13),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_Label_ptr(&raw const fix_label, args_14),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_u32(&raw const fix_label, args_15),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_u32(&raw const fix_label, args_16),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_Label_ptr(&raw const fix_label, args_17),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_u32(&raw const fix_label, args_18),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_u32(&raw const fix_label, args_19),
            BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda::call_Label_ptr(&raw const fix_label, args_20),
        );
    }

    pub unsafe fn Emit_14(this: *mut Self) {
        // Converts nullptr labels into our internal backtrack_ label.
        BytecodeWriter::Emit_14(&raw mut (*this).base_BytecodeWriter);
    }

    pub unsafe fn Emit_3_i32_i32(this: *mut Self, args: i32, args_2: i32) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_3_i32_i32_Lambda { this_: this };
        BytecodeWriter::Emit_3_i32_i32(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_3_i32_i32_Lambda::call_i32(&raw const fix_label, args),
            BytecodeGenerator_Emit_3_i32_i32_Lambda::call_i32(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn Emit_5_i32(this: *mut Self, args: i32) {
        // Converts nullptr labels into our internal backtrack_ label.
        let fix_label = BytecodeGenerator_Emit_5_i32_Lambda { this_: this };
        BytecodeWriter::Emit_5_i32(
            &raw mut (*this).base_BytecodeWriter,
            BytecodeGenerator_Emit_5_i32_Lambda::call_i32(&raw const fix_label, args),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_27_u16_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_30_i32_i32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_54_i32_i32_83fc_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_25_u16_u16_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_40_i32_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_22_u32_u32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_7_i32_i32_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_42_i32_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_23_u32_u32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_31_i32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_37_i32_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_26_u16_u16_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_34_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_53_i32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_56_i32_i32_u32_fe3d_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_55_i32_i32_u32_82e6_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_6_i32_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_57_i32_i32_u32_3e0a_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_45_u32_u32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_17_i32_i32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_47_i32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_49_i32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_3_i32_i32_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_28_u16_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_15_i32_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_29_i32_i32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_8_i32_i32_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_18_i32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_39_i32_i32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_20_u32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_16_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_36_i32_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_9_i32_i32_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_59_i32_i32_u32_9c0c_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_5_i32_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_44_u32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_48_i32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_4_i32_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_32_i32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_11_i32_StackCheckFlag_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_21_u32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_51_i32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_19_3ddf_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_50_i32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_12_i32_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_43_u32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_41_i32_i32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_35_i32_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_33_i32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_24_u16_u16_u16_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_2_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_46_u32_u32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_52_i32_Label_ptr_Lambda {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_Emit_38_Label_ptr_Handle_ByteArray_Lambda {
    pub this_: *mut BytecodeGenerator,
}

impl BytecodeGenerator_Emit_40_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_42_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_37_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_6_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_15_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_36_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_5_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_4_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_12_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_35_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_7_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_3_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_8_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_9_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_56_i32_i32_u32_fe3d_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }

    #[inline]
    pub unsafe fn call_u32(this: *const Self, arg: u32) -> u32 { arg }

    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_59_i32_i32_u32_9c0c_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }

    #[inline]
    pub unsafe fn call_u32(this: *const Self, arg: u32) -> u32 { arg }

    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_55_i32_i32_u32_82e6_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_57_i32_i32_u32_3e0a_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_55_i32_i32_u32_82e6_Lambda {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, arg: u32) -> u32 { arg }
}

impl BytecodeGenerator_Emit_57_i32_i32_u32_3e0a_Lambda {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, arg: u32) -> u32 { arg }
}

impl BytecodeGenerator_Emit_55_i32_i32_u32_82e6_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_57_i32_i32_u32_3e0a_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_60_i32_i32_a6ee_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }

    #[inline]
    pub unsafe fn call_u32(this: *const Self, arg: u32) -> u32 { arg }

    #[inline]
    pub unsafe fn call_Handle_ByteArray(this: *const Self, arg: Handle_ByteArray) -> Handle_ByteArray { arg }

    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_54_i32_i32_83fc_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }

    #[inline]
    pub unsafe fn call_Handle_ByteArray(this: *const Self, arg: Handle_ByteArray) -> Handle_ByteArray { arg }

    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_30_i32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_17_i32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_29_i32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_39_i32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_41_i32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_30_i32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_17_i32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_29_i32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_39_i32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_41_i32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_31_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_53_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_47_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_49_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_18_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_48_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_51_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_50_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_33_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_52_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }
}

impl BytecodeGenerator_Emit_31_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_53_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_47_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_49_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_18_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_48_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_32_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_51_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_50_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_33_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_52_i32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_11_i32_StackCheckFlag_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32) -> i32 { arg }

    #[inline]
    pub unsafe fn call_StackCheckFlag(
        this: *const Self,
        arg: RegExpMacroAssembler_StackCheckFlag,
    ) -> RegExpMacroAssembler_StackCheckFlag {
        arg
    }
}

impl BytecodeGenerator_Emit_22_u32_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, arg: u32) -> u32 { arg }
}

impl BytecodeGenerator_Emit_23_u32_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, arg: u32) -> u32 { arg }
}

impl BytecodeGenerator_Emit_45_u32_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, arg: u32) -> u32 { arg }
}

impl BytecodeGenerator_Emit_46_u32_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, arg: u32) -> u32 { arg }
}

impl BytecodeGenerator_Emit_22_u32_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_23_u32_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_45_u32_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_46_u32_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_20_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, arg: u32) -> u32 { arg }
}

impl BytecodeGenerator_Emit_44_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, arg: u32) -> u32 { arg }
}

impl BytecodeGenerator_Emit_21_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, arg: u32) -> u32 { arg }
}

impl BytecodeGenerator_Emit_43_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, arg: u32) -> u32 { arg }
}

impl BytecodeGenerator_Emit_20_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_44_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_21_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_43_u32_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_24_u16_u16_u16_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_u16(this: *const Self, arg: u16) -> u16 { arg }

    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_25_u16_u16_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_u16(this: *const Self, arg: u16) -> u16 { arg }
}

impl BytecodeGenerator_Emit_26_u16_u16_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_u16(this: *const Self, arg: u16) -> u16 { arg }
}

impl BytecodeGenerator_Emit_25_u16_u16_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_26_u16_u16_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_27_u16_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_u16(this: *const Self, arg: u16) -> u16 { arg }
}

impl BytecodeGenerator_Emit_28_u16_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_u16(this: *const Self, arg: u16) -> u16 { arg }
}

impl BytecodeGenerator_Emit_27_u16_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_28_u16_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_34_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_16_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_2_Label_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_38_Label_ptr_Handle_ByteArray_Lambda {
    #[inline]
    pub unsafe fn call_Handle_ByteArray(this: *const Self, arg: Handle_ByteArray) -> Handle_ByteArray { arg }

    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }
}

impl BytecodeGenerator_Emit_19_3ddf_Lambda {
    #[inline]
    pub unsafe fn call_Label_ptr(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack_ }
    }

    #[inline]
    pub unsafe fn call_StandardCharacterSet(this: *const Self, arg: StandardCharacterSet) -> StandardCharacterSet {
        arg
    }
}

impl BytecodeGenerator {
    pub unsafe fn Bind(this: *mut Self, l: *mut Label) {
        (*this).advance_current_end_ = Self::kInvalidPC;
        if (*l).is_linked() {
            let mut pos: i32 = (*l).pos();
            while pos != 0 {
                let mut fixup = pos;
                pos = *(ZoneVector_u8::data(&raw mut (*this).base_BytecodeWriter.buffer_).offset(fixup as isize)
                    as *mut i32);
                BytecodeWriter::OverwriteValue_u32(
                    &raw mut (*this).base_BytecodeWriter,
                    (*this).base_BytecodeWriter.pc_ as u32,
                    fixup,
                );
                map_i32_i32_less_i32_9142::__Cr_emplace_i32_ref_i32_ref_i32_ref_i32_ref_1185_05874(
                    BytecodeWriter::jump_edges(&raw mut (*this).base_BytecodeWriter) as *mut map_i32_i32_less_i32_9142,
                    &raw mut fixup,
                    &raw mut (*this).base_BytecodeWriter.pc_,
                );
            }
        }
        Label::bind_to(l, (*this).base_BytecodeWriter.pc_);
    }

    pub unsafe fn PopRegister(this: *mut Self, register_index: i32) { Self::Emit_12_i32(this, register_index); }

    pub unsafe fn PushRegister(
        this: *mut Self,
        register_index: i32,
        check_stack_limit: RegExpMacroAssembler_StackCheckFlag,
    ) {
        Self::Emit_11_i32_StackCheckFlag(this, register_index, check_stack_limit);
    }

    pub unsafe fn WriteCurrentPositionToRegister(this: *mut Self, register_index: i32, cp_offset: i32) {
        Self::Emit_3_i32_i32(this, register_index, cp_offset);
    }

    pub unsafe fn ClearRegisters(this: *mut Self, reg_from: i32, reg_to: i32) {
        Self::Emit_8_i32_i32(this, reg_from, reg_to);
    }

    pub unsafe fn ReadCurrentPositionFromRegister(this: *mut Self, register_index: i32) {
        Self::Emit_4_i32(this, register_index);
    }

    pub unsafe fn WriteStackPointerToRegister(this: *mut Self, register_index: i32) {
        Self::Emit_5_i32(this, register_index);
    }

    pub unsafe fn ReadStackPointerFromRegister(this: *mut Self, register_index: i32) {
        Self::Emit_6_i32(this, register_index);
    }

    pub unsafe fn SetCurrentPositionFromEnd(this: *mut Self, by: i32) { Self::Emit_35_i32(this, by); }

    pub unsafe fn SetRegister(this: *mut Self, register_index: i32, to: i32) {
        Self::Emit_7_i32_i32(this, register_index, to);
    }

    pub unsafe fn AdvanceRegister(this: *mut Self, register_index: i32, by: i32) {
        Self::Emit_9_i32_i32(this, register_index, by);
    }

    pub unsafe fn PopCurrentPosition(this: *mut Self) { Self::Emit_10(this); }

    pub unsafe fn PushCurrentPosition(this: *mut Self) { Self::Emit_1(this); }

    pub unsafe fn Backtrack(this: *mut Self) {
        let error_code: i32 = if RegExpMacroAssembler::can_fallback(this as *const RegExpMacroAssembler) {
            RegExp::RE_FALLBACK_TO_EXPERIMENTAL
        } else {
            RegExp::RE_FAILURE
        };
        Self::Emit_36_i32(this, error_code);
    }

    pub unsafe fn GoTo(this: *mut Self, label: *mut Label) {
        if (*this).advance_current_end_ == (*this).base_BytecodeWriter.pc_ {
            // Fuse the preceding AdvanceCurrentPosition into kAdvanceCpAndGoto.
            BytecodeWriter::ResetPc(&raw mut (*this).base_BytecodeWriter, (*this).advance_current_start_);
            Self::Emit_47_i32_Label_ptr(this, (*this).advance_current_offset_, label);
            (*this).advance_current_end_ = Self::kInvalidPC;
        } else {
            Self::Emit_16_Label_ptr(this, label);
        }
    }

    pub unsafe fn PushBacktrack(this: *mut Self, label: *mut Label) { Self::Emit_2_Label_ptr(this, label); }

    pub unsafe fn Succeed(this: *mut Self) -> bool {
        Self::Emit_14(this);
        false
    }

    pub unsafe fn Fail(this: *mut Self) { Self::Emit_13(this); }

    pub unsafe fn AdvanceCurrentPosition(this: *mut Self, by: i32) {
        (*this).advance_current_start_ = (*this).base_BytecodeWriter.pc_;
        (*this).advance_current_offset_ = by;
        Self::Emit_15_i32(this, by);
        (*this).advance_current_end_ = (*this).base_BytecodeWriter.pc_;
    }

    pub unsafe fn CheckFixedLengthLoop(this: *mut Self, on_tos_equals_current_position: *mut Label) {
        Self::Emit_34_Label_ptr(this, on_tos_equals_current_position);
    }

    pub unsafe fn CheckPosition(this: *mut Self, cp_offset: i32, on_outside_input: *mut Label) {
        Self::Emit_18_i32_Label_ptr(this, cp_offset, on_outside_input);
    }

    pub unsafe fn CheckSpecialClassRanges(this: *mut Self, type_: StandardCharacterSet, on_no_match: *mut Label) {
        Self::Emit_19_3ddf(this, type_, on_no_match);
    }

    pub unsafe fn LoadCurrentCharacterImpl(
        this: *mut Self,
        cp_offset: i32,
        on_failure: *mut Label,
        check_bounds: bool,
        characters: i32,
        bounds_check_offset: i32,
    ) {
        rt::check!(
            IsInRange_i32_i32(cp_offset, RegExpMacroAssembler::kMinCPOffset, RegExpMacroAssembler::kMaxCPOffset),
            V8_Fatal,
            c"base::IsInRange(cp_offset, kMinCPOffset, kMaxCPOffset)"
        );
        if check_bounds {
            if characters == 4 {
                Self::Emit_41_i32_i32_Label_ptr(this, cp_offset, bounds_check_offset, on_failure);
            } else if characters == 2 {
                Self::Emit_39_i32_i32_Label_ptr(this, cp_offset, bounds_check_offset, on_failure);
            } else {
                Self::Emit_17_i32_i32_Label_ptr(this, cp_offset, bounds_check_offset, on_failure);
            }
        } else if characters == 4 {
            Self::Emit_42_i32(this, cp_offset);
        } else if characters == 2 {
            Self::Emit_40_i32(this, cp_offset);
        } else {
            Self::Emit_37_i32(this, cp_offset);
        }
    }

    pub unsafe fn CheckCharacterLT(this: *mut Self, limit: u16, on_less: *mut Label) {
        Self::Emit_27_u16_Label_ptr(this, limit, on_less);
    }

    pub unsafe fn CheckCharacterGT(this: *mut Self, limit: u16, on_greater: *mut Label) {
        Self::Emit_28_u16_Label_ptr(this, limit, on_greater);
    }

    pub unsafe fn CheckCharacter(this: *mut Self, c: u32, on_equal: *mut Label) {
        if c > kMaxSingleCharValue as u32 {
            Self::Emit_43_u32_Label_ptr(this, c, on_equal);
        } else {
            Self::Emit_20_u32_Label_ptr(this, c, on_equal);
        }
    }

    pub unsafe fn CheckAtStart(this: *mut Self, cp_offset: i32, on_at_start: *mut Label) {
        Self::Emit_32_i32_Label_ptr(this, cp_offset, on_at_start);
    }

    pub unsafe fn CheckNotAtStart(this: *mut Self, cp_offset: i32, on_not_at_start: *mut Label) {
        Self::Emit_33_i32_Label_ptr(this, cp_offset, on_not_at_start);
    }

    pub unsafe fn CheckNotCharacter(this: *mut Self, c: u32, on_not_equal: *mut Label) {
        if c > kMaxSingleCharValue as u32 {
            Self::Emit_44_u32_Label_ptr(this, c, on_not_equal);
        } else {
            Self::Emit_21_u32_Label_ptr(this, c, on_not_equal);
        }
    }

    pub unsafe fn CheckCharacterAfterAnd(this: *mut Self, c: u32, mask: u32, on_equal: *mut Label) {
        // TODO(pthier): This is super hacky. We could still check for 4 characters
        // (with the last 2 being 0 after masking them), but not emit AndCheck4Chars.
        // This is rather confusing and should be changed.
        if c > kMaxSingleCharValue as u32 {
            Self::Emit_45_u32_u32_Label_ptr(this, c, mask, on_equal);
        } else {
            Self::Emit_22_u32_u32_Label_ptr(this, c, mask, on_equal);
        }
    }

    pub unsafe fn CheckNotCharacterAfterAnd(this: *mut Self, c: u32, mask: u32, on_not_equal: *mut Label) {
        // TODO(pthier): This is super hacky. We could still check for 4 characters
        // (with the last 2 being 0 after masking them), but not emit AndCheck4Chars.
        // This is rather confusing and should be changed.
        if c > kMaxSingleCharValue as u32 {
            Self::Emit_46_u32_u32_Label_ptr(this, c, mask, on_not_equal);
        } else {
            Self::Emit_23_u32_u32_Label_ptr(this, c, mask, on_not_equal);
        }
    }

    pub unsafe fn CheckNotCharacterAfterMinusAnd(
        this: *mut Self,
        c: u16,
        minus: u16,
        mask: u16,
        on_not_equal: *mut Label,
    ) {
        Self::Emit_24_u16_u16_u16_Label_ptr(this, c, minus, mask, on_not_equal);
    }

    pub unsafe fn CheckCharacterInRange(this: *mut Self, from: u16, to: u16, on_in_range: *mut Label) {
        Self::Emit_25_u16_u16_Label_ptr(this, from, to, on_in_range);
    }

    pub unsafe fn CheckCharacterNotInRange(this: *mut Self, from: u16, to: u16, on_not_in_range: *mut Label) {
        Self::Emit_26_u16_u16_Label_ptr(this, from, to, on_not_in_range);
    }

    pub unsafe fn CheckBitInTable(this: *mut Self, table: Handle_ByteArray, on_bit_set: *mut Label) {
        Self::Emit_38_Label_ptr_Handle_ByteArray(this, on_bit_set, table);
    }

    pub unsafe fn SkipUntilBitInTable(
        this: *mut Self,
        cp_offset: i32,
        table: Handle_ByteArray,
        nibble_table: Handle_ByteArray,
        advance_by: i32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        Self::Emit_54_i32_i32_83fc(this, cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match);
    }

    pub unsafe fn SkipUntilCharAnd(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        mask: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        Self::Emit_55_i32_i32_u32_82e6(
            this,
            cp_offset,
            advance_by,
            character,
            mask,
            bounds_check_offset,
            on_match,
            on_no_match,
        );
    }

    pub unsafe fn SkipUntilChar(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        Self::Emit_56_i32_i32_u32_fe3d(
            this,
            cp_offset,
            advance_by,
            character,
            bounds_check_offset,
            on_match,
            on_no_match,
        );
    }

    pub unsafe fn SkipUntilCharOrChar(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        char1: u32,
        char2: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        Self::Emit_57_i32_i32_u32_3e0a(
            this,
            cp_offset,
            advance_by,
            char1,
            char2,
            bounds_check_offset,
            on_match,
            on_no_match,
        );
    }

    pub unsafe fn SkipUntilGtOrNotBitInTable(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        table: Handle_ByteArray,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn SkipUntilOneOfMasked(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        both_chars: u32,
        both_mask: u32,
        max_offset: i32,
        chars1: u32,
        mask1: u32,
        chars2: u32,
        mask2: u32,
        on_match1: *mut Label,
        on_match2: *mut Label,
        on_failure: *mut Label,
    ) {
        Self::Emit_59_i32_i32_u32_9c0c(
            this, cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1,
            on_match2, on_failure,
        );
    }

    pub unsafe fn SkipUntilOneOfMasked3(this: *mut Self, args: *const RegExpMacroAssembler_SkipUntilOneOfMasked3Args) {
        // The nibble table is a native-only SIMD acceleration and has no bytecode
        // operand; it is reconstructed from the boolean table when the interpreter
        // tier compiles this bytecode.
        Self::Emit_60_i32_i32_a6ee(
            this,
            (*args).bc0_cp_offset,
            (*args).bc0_advance_by,
            (*args).bc0_table,
            (*args).bc1_bounds_check_offset,
            (*args).bc1_on_failure,
            (*args).bc1_cp_offset,
            (*args).bc2_characters,
            (*args).bc2_mask,
            (*args).bc3_by,
            (*args).bc4_bounds_check_offset,
            (*args).bc4_cp_offset,
            (*args).bc5_characters,
            (*args).bc5_mask,
            (*args).bc5_on_equal,
            (*args).bc6_characters,
            (*args).bc6_mask,
            (*args).bc6_on_equal,
            (*args).bc7_characters,
            (*args).bc7_mask,
            (*args).fallthrough_jump_target,
        );
    }

    pub unsafe fn CheckNotBackReference(
        this: *mut Self,
        start_reg: i32,
        read_backward: bool,
        on_not_equal: *mut Label,
    ) {
        if read_backward {
            Self::Emit_51_i32_Label_ptr(this, start_reg, on_not_equal);
        } else {
            Self::Emit_48_i32_Label_ptr(this, start_reg, on_not_equal);
        }
    }

    pub unsafe fn CheckNotBackReferenceIgnoreCase(
        this: *mut Self,
        start_reg: i32,
        read_backward: bool,
        unicode: bool,
        on_not_equal: *mut Label,
    ) {
        if read_backward {
            if unicode {
                Self::Emit_53_i32_Label_ptr(this, start_reg, on_not_equal);
            } else {
                Self::Emit_52_i32_Label_ptr(this, start_reg, on_not_equal);
            }
        } else if unicode {
            Self::Emit_50_i32_Label_ptr(this, start_reg, on_not_equal);
        } else {
            Self::Emit_49_i32_Label_ptr(this, start_reg, on_not_equal);
        }
    }

    pub unsafe fn IfRegisterLT(this: *mut Self, register_index: i32, comparand: i32, on_less_than: *mut Label) {
        Self::Emit_29_i32_i32_Label_ptr(this, register_index, comparand, on_less_than);
    }

    pub unsafe fn IfRegisterGE(this: *mut Self, register_index: i32, comparand: i32, on_greater_or_equal: *mut Label) {
        Self::Emit_30_i32_i32_Label_ptr(this, register_index, comparand, on_greater_or_equal);
    }

    pub unsafe fn IfRegisterEqPos(this: *mut Self, register_index: i32, on_equal: *mut Label) {
        Self::Emit_31_i32_Label_ptr(this, register_index, on_equal);
    }

    pub unsafe fn GetCode(this: *mut Self, re_data: DirectHandle_RegExpData, flags: Flags) -> DirectHandle_HeapObject {
        Self::Bind(this, &raw mut (*this).backtrack_);
        Self::Backtrack(this);
        let mut array = DirectHandle_TrustedByteArray::new();
        if (*v8_flags.p()).regexp_peephole_optimization.to_bool() {
            array = BytecodePeepholeOptimization::OptimizeBytecode(
                (*this).isolate_,
                RegExpMacroAssembler::zone(this as *const RegExpMacroAssembler),
                re_data,
                &raw mut (*this).base_BytecodeWriter,
            );
        } else {
            array = DirectHandle_TrustedByteArray::new_TrustedByteArray(FactoryBase_Factory::NewTrustedByteArray(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                (*this).base_BytecodeWriter.pc_ as u32,
                allocation_type::kTrusted,
            ));
            BytecodeWriter::CopyBufferTo(
                &raw const (*this).base_BytecodeWriter,
                PrimitiveArrayBase_TrustedByteArray_4388::begin(
                    array.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
                ),
            );
        }
        DirectHandle_HeapObject::new_TrustedByteArray(array)
    }
}

impl BytecodeWriter {
    pub unsafe fn CopyBufferTo(this: *const Self, a: *mut u8) {
        MemCopy(
            a as *mut rt::c_void,
            ZoneVector_u8::data_const(&raw const (*this).buffer_) as *const rt::c_void,
            Self::length(this) as usize,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter_vtable {
    pub destroy: unsafe fn(*mut BytecodeWriter),
    pub delete: unsafe fn(*mut BytecodeWriter),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter {
    pub vptr: *const rt::Table,
    pub buffer_: ZoneVector_u8,
    // The program counter. Always points at the beginning of a bytecode while
    // we generate the ByteArray. Points to the end when we are done.
    pub pc_: i32,
    // Stores jump edges emitted for the bytecode (used by
    // BytecodePeepholeOptimization).
    // Key: jump source (offset in buffer_ where jump destination is stored).
    // Value: jump destination (offset in buffer_ to jump to).
    pub jump_edges_: ZoneMap_i32_i32,
}

impl rt::Destroy for BytecodeWriter {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeWriter) { BytecodeWriter::dtor(this) }
}

pub static BytecodeWriter_VTABLE: rt::Const<(rt::VTable<BytecodeWriter_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeWriter_vtable {
        destroy: BytecodeWriter::dtor,
        delete: |p0| unsafe {
            BytecodeWriter::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl BytecodeWriter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const BytecodeWriter_VTABLE.0.0.slots as *const rt::Table;
        ZoneMap_i32_i32::dtor(&raw mut (*this).jump_edges_);
    }

    // Bytecode buffer access.
    // TODO(jgruber): Remove access to details, at least the non-const accessors.
    #[inline]
    pub unsafe fn pc(this: *const Self) -> i32 { (*this).pc_ }

    #[inline]
    pub unsafe fn buffer(this: *mut Self) -> *mut ZoneVector_u8 { &raw mut (*this).buffer_ }

    #[inline]
    pub unsafe fn buffer_const(this: *const Self) -> *const ZoneVector_u8 { &raw const (*this).buffer_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).pc_ as u32 }

    #[inline]
    pub unsafe fn jump_edges(this: *mut Self) -> *mut ZoneMap_i32_i32 { &raw mut (*this).jump_edges_ }

    #[inline]
    pub unsafe fn jump_edges_const(this: *const Self) -> *const ZoneMap_i32_i32 { &raw const (*this).jump_edges_ }

    // The buffer into which code and relocation info are generated.
    pub const kInitialBufferSizeInBytes: i32 = 1 * KB;

    pub const kMaxBufferGrowthInBytes: usize = (1 * MB) as usize;
}

// An assembler/generator for the Irregexp byte code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator {
    pub base_RegExpMacroAssembler: RegExpMacroAssembler,
    pub base_BytecodeWriter: BytecodeWriter,
    pub backtrack_: Label,
    pub advance_current_start_: i32,
    pub advance_current_offset_: i32,
    pub advance_current_end_: i32,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_vtable {
    pub destroy: unsafe fn(*mut BytecodeGenerator),
    pub delete: unsafe fn(*mut BytecodeGenerator),
    pub GetCode: unsafe fn(*mut BytecodeGenerator, usize, u32) -> DirectHandle_HeapObject,
    pub AbortedCodeGeneration: unsafe fn(*mut BytecodeGenerator),
    pub AdvanceCurrentPosition: unsafe fn(*mut BytecodeGenerator, i32),
    pub AdvanceRegister: unsafe fn(*mut BytecodeGenerator, i32, i32),
    pub Backtrack: unsafe fn(*mut BytecodeGenerator),
    pub Bind: unsafe fn(*mut BytecodeGenerator, *mut Label),
    pub CheckCharacter: unsafe fn(*mut BytecodeGenerator, u32, *mut Label),
    pub CheckCharacterAfterAnd: unsafe fn(*mut BytecodeGenerator, u32, u32, *mut Label),
    pub CheckCharacterGT: unsafe fn(*mut BytecodeGenerator, u16, *mut Label),
    pub CheckCharacterLT: unsafe fn(*mut BytecodeGenerator, u16, *mut Label),
    pub CheckFixedLengthLoop: unsafe fn(*mut BytecodeGenerator, *mut Label),
    pub CheckAtStart: unsafe fn(*mut BytecodeGenerator, i32, *mut Label),
    pub CheckNotAtStart: unsafe fn(*mut BytecodeGenerator, i32, *mut Label),
    pub CheckNotBackReference: unsafe fn(*mut BytecodeGenerator, i32, bool, *mut Label),
    pub CheckNotBackReferenceIgnoreCase: unsafe fn(*mut BytecodeGenerator, i32, bool, bool, *mut Label),
    pub CheckNotCharacter: unsafe fn(*mut BytecodeGenerator, u32, *mut Label),
    pub CheckNotCharacterAfterAnd: unsafe fn(*mut BytecodeGenerator, u32, u32, *mut Label),
    pub CheckNotCharacterAfterMinusAnd: unsafe fn(*mut BytecodeGenerator, u16, u16, u16, *mut Label),
    pub CheckCharacterInRange: unsafe fn(*mut BytecodeGenerator, u16, u16, *mut Label),
    pub CheckCharacterNotInRange: unsafe fn(*mut BytecodeGenerator, u16, u16, *mut Label),
    pub CheckCharacterInRangeArray:
        unsafe fn(*mut BytecodeGenerator, *const ZoneList_CharacterRange, *mut Label) -> bool,
    pub CheckCharacterNotInRangeArray:
        unsafe fn(*mut BytecodeGenerator, *const ZoneList_CharacterRange, *mut Label) -> bool,
    pub CheckBitInTable: unsafe fn(*mut BytecodeGenerator, usize, *mut Label),
    pub SkipUntilBitInTable: unsafe fn(*mut BytecodeGenerator, i32, usize, usize, i32, i32, *mut Label, *mut Label),
    pub SkipUntilBitInTableUseSimd: unsafe fn(*mut BytecodeGenerator, i32) -> bool,
    pub SkipUntilCharAnd: unsafe fn(*mut BytecodeGenerator, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilCharAndUseSimd: unsafe fn(*mut BytecodeGenerator, i32) -> bool,
    pub SkipUntilCharAndSimd: unsafe fn(*mut BytecodeGenerator, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilChar: unsafe fn(*mut BytecodeGenerator, i32, i32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilCharUseSimd: unsafe fn(*mut BytecodeGenerator, i32) -> bool,
    pub SkipUntilCharSimd: unsafe fn(*mut BytecodeGenerator, i32, i32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilCharOrChar: unsafe fn(*mut BytecodeGenerator, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilCharOrCharUseSimd: unsafe fn(*mut BytecodeGenerator, i32) -> bool,
    pub SkipUntilCharOrCharSimd: unsafe fn(*mut BytecodeGenerator, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilGtOrNotBitInTable:
        unsafe fn(*mut BytecodeGenerator, i32, i32, u32, usize, i32, *mut Label, *mut Label),
    pub SkipUntilOneOfMasked: unsafe fn(
        *mut BytecodeGenerator,
        i32,
        i32,
        u32,
        u32,
        i32,
        u32,
        u32,
        u32,
        u32,
        *mut Label,
        *mut Label,
        *mut Label,
    ),
    pub SkipUntilOneOfMasked3UseSimd:
        unsafe fn(*mut BytecodeGenerator, *const RegExpMacroAssembler_SkipUntilOneOfMasked3Args) -> bool,
    pub SkipUntilOneOfMasked3: unsafe fn(*mut BytecodeGenerator, *const RegExpMacroAssembler_SkipUntilOneOfMasked3Args),
    pub CanTableSwitchOnBits: unsafe fn(*mut BytecodeGenerator) -> bool,
    pub TableSwitchOnBits: unsafe fn(*mut BytecodeGenerator, i32, i32, *mut Label),
    pub EmitTableSwitchTable: unsafe fn(*mut BytecodeGenerator, *mut Label, Vector_const_Label_ptr),
    pub CheckPosition: unsafe fn(*mut BytecodeGenerator, i32, *mut Label),
    pub CheckSpecialClassRanges: unsafe fn(*mut BytecodeGenerator, StandardCharacterSet, *mut Label),
    pub BindJumpTarget: unsafe fn(*mut BytecodeGenerator, *mut Label),
    pub Fail: unsafe fn(*mut BytecodeGenerator),
    pub GoTo: unsafe fn(*mut BytecodeGenerator, *mut Label),
    pub IfRegisterGE: unsafe fn(*mut BytecodeGenerator, i32, i32, *mut Label),
    pub IfRegisterLT: unsafe fn(*mut BytecodeGenerator, i32, i32, *mut Label),
    pub IfRegisterEqPos: unsafe fn(*mut BytecodeGenerator, i32, *mut Label),
    pub LoadCurrentCharacterImpl: unsafe fn(*mut BytecodeGenerator, i32, *mut Label, bool, i32, i32),
    pub PopCurrentPosition: unsafe fn(*mut BytecodeGenerator),
    pub PopRegister: unsafe fn(*mut BytecodeGenerator, i32),
    pub PushBacktrack: unsafe fn(*mut BytecodeGenerator, *mut Label),
    pub PushCurrentPosition: unsafe fn(*mut BytecodeGenerator),
    pub PushRegister: unsafe fn(*mut BytecodeGenerator, i32, RegExpMacroAssembler_StackCheckFlag),
    pub ReadCurrentPositionFromRegister: unsafe fn(*mut BytecodeGenerator, i32),
    pub ReadStackPointerFromRegister: unsafe fn(*mut BytecodeGenerator, i32),
    pub SetCurrentPositionFromEnd: unsafe fn(*mut BytecodeGenerator, i32),
    pub SetRegister: unsafe fn(*mut BytecodeGenerator, i32, i32),
    pub Succeed: unsafe fn(*mut BytecodeGenerator) -> bool,
    pub WriteCurrentPositionToRegister: unsafe fn(*mut BytecodeGenerator, i32, i32),
    pub ClearRegisters: unsafe fn(*mut BytecodeGenerator, i32, i32),
    pub WriteStackPointerToRegister: unsafe fn(*mut BytecodeGenerator, i32),
    pub RecordComment: unsafe fn(*mut BytecodeGenerator, string_view),
    pub masm: unsafe fn(*mut BytecodeGenerator) -> *mut MacroAssembler,
    pub Implementation: unsafe fn(*mut BytecodeGenerator) -> RegExpMacroAssembler_IrregexpImplementation,
    pub set_backtrack_limit: unsafe fn(*mut BytecodeGenerator, u32),
    pub set_can_fallback: unsafe fn(*mut BytecodeGenerator, bool),
    pub set_fail_label: unsafe fn(*mut BytecodeGenerator, *mut Label),
    pub prologue_pushes_fail_label: unsafe fn(*const BytecodeGenerator) -> bool,
    pub set_global_mode: unsafe fn(*mut BytecodeGenerator, RegExpMacroAssembler_GlobalMode),
}

impl rt::Destroy for BytecodeGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator) { BytecodeGenerator::dtor(this) }
}

pub static BytecodeGenerator_VTABLE: rt::Const<(
    rt::VTable<BytecodeGenerator_vtable>,
    rt::VTable<BytecodeWriter_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeGenerator_vtable {
            destroy: BytecodeGenerator::dtor,
            delete: |p0| unsafe {
                BytecodeGenerator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCode: |p0, p1, p2| unsafe { BytecodeGenerator::GetCode(p0, rt::same_bytes(p1), rt::same_bytes(p2)) },
            AbortedCodeGeneration: |p0| unsafe {
                RegExpMacroAssembler::AbortedCodeGeneration(p0 as *mut RegExpMacroAssembler)
            },
            AdvanceCurrentPosition: BytecodeGenerator::AdvanceCurrentPosition,
            AdvanceRegister: BytecodeGenerator::AdvanceRegister,
            Backtrack: BytecodeGenerator::Backtrack,
            Bind: BytecodeGenerator::Bind,
            CheckCharacter: BytecodeGenerator::CheckCharacter,
            CheckCharacterAfterAnd: BytecodeGenerator::CheckCharacterAfterAnd,
            CheckCharacterGT: BytecodeGenerator::CheckCharacterGT,
            CheckCharacterLT: BytecodeGenerator::CheckCharacterLT,
            CheckFixedLengthLoop: BytecodeGenerator::CheckFixedLengthLoop,
            CheckAtStart: BytecodeGenerator::CheckAtStart,
            CheckNotAtStart: BytecodeGenerator::CheckNotAtStart,
            CheckNotBackReference: BytecodeGenerator::CheckNotBackReference,
            CheckNotBackReferenceIgnoreCase: BytecodeGenerator::CheckNotBackReferenceIgnoreCase,
            CheckNotCharacter: BytecodeGenerator::CheckNotCharacter,
            CheckNotCharacterAfterAnd: BytecodeGenerator::CheckNotCharacterAfterAnd,
            CheckNotCharacterAfterMinusAnd: BytecodeGenerator::CheckNotCharacterAfterMinusAnd,
            CheckCharacterInRange: BytecodeGenerator::CheckCharacterInRange,
            CheckCharacterNotInRange: BytecodeGenerator::CheckCharacterNotInRange,
            CheckCharacterInRangeArray: BytecodeGenerator::CheckCharacterInRangeArray,
            CheckCharacterNotInRangeArray: BytecodeGenerator::CheckCharacterNotInRangeArray,
            CheckBitInTable: |p0, p1, p2| unsafe { BytecodeGenerator::CheckBitInTable(p0, rt::same_bytes(p1), p2) },
            SkipUntilBitInTable: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                BytecodeGenerator::SkipUntilBitInTable(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), p4, p5, p6, p7)
            },
            SkipUntilBitInTableUseSimd: |p0, p1| unsafe {
                RegExpMacroAssembler::SkipUntilBitInTableUseSimd(p0 as *mut RegExpMacroAssembler, p1)
            },
            SkipUntilCharAnd: BytecodeGenerator::SkipUntilCharAnd,
            SkipUntilCharAndUseSimd: |p0, p1| unsafe {
                RegExpMacroAssembler::SkipUntilCharAndUseSimd(p0 as *mut RegExpMacroAssembler, p1)
            },
            SkipUntilCharAndSimd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::SkipUntilCharAndSimd(p0 as *mut RegExpMacroAssembler, p1, p2, p3, p4, p5, p6, p7)
            },
            SkipUntilChar: BytecodeGenerator::SkipUntilChar,
            SkipUntilCharUseSimd: |p0, p1| unsafe {
                RegExpMacroAssembler::SkipUntilCharUseSimd(p0 as *mut RegExpMacroAssembler, p1)
            },
            SkipUntilCharSimd: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                RegExpMacroAssembler::SkipUntilCharSimd(p0 as *mut RegExpMacroAssembler, p1, p2, p3, p4, p5, p6)
            },
            SkipUntilCharOrChar: BytecodeGenerator::SkipUntilCharOrChar,
            SkipUntilCharOrCharUseSimd: |p0, p1| unsafe {
                RegExpMacroAssembler::SkipUntilCharOrCharUseSimd(p0 as *mut RegExpMacroAssembler, p1)
            },
            SkipUntilCharOrCharSimd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::SkipUntilCharOrCharSimd(
                    p0 as *mut RegExpMacroAssembler,
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    p6,
                    p7,
                )
            },
            SkipUntilGtOrNotBitInTable: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                BytecodeGenerator::SkipUntilGtOrNotBitInTable(p0, p1, p2, p3, rt::same_bytes(p4), p5, p6, p7)
            },
            SkipUntilOneOfMasked: BytecodeGenerator::SkipUntilOneOfMasked,
            SkipUntilOneOfMasked3UseSimd: |p0, p1| unsafe {
                RegExpMacroAssembler::SkipUntilOneOfMasked3UseSimd(p0 as *mut RegExpMacroAssembler, p1)
            },
            SkipUntilOneOfMasked3: BytecodeGenerator::SkipUntilOneOfMasked3,
            CanTableSwitchOnBits: |p0| unsafe {
                RegExpMacroAssembler::CanTableSwitchOnBits(p0 as *mut RegExpMacroAssembler)
            },
            TableSwitchOnBits: |p0, p1, p2, p3| unsafe {
                RegExpMacroAssembler::TableSwitchOnBits(p0 as *mut RegExpMacroAssembler, p1, p2, p3)
            },
            EmitTableSwitchTable: |p0, p1, p2| unsafe {
                RegExpMacroAssembler::EmitTableSwitchTable(p0 as *mut RegExpMacroAssembler, p1, p2)
            },
            CheckPosition: BytecodeGenerator::CheckPosition,
            CheckSpecialClassRanges: BytecodeGenerator::CheckSpecialClassRanges,
            BindJumpTarget: |p0, p1| unsafe {
                RegExpMacroAssembler::BindJumpTarget(p0 as *mut RegExpMacroAssembler, p1)
            },
            Fail: BytecodeGenerator::Fail,
            GoTo: BytecodeGenerator::GoTo,
            IfRegisterGE: BytecodeGenerator::IfRegisterGE,
            IfRegisterLT: BytecodeGenerator::IfRegisterLT,
            IfRegisterEqPos: BytecodeGenerator::IfRegisterEqPos,
            LoadCurrentCharacterImpl: BytecodeGenerator::LoadCurrentCharacterImpl,
            PopCurrentPosition: BytecodeGenerator::PopCurrentPosition,
            PopRegister: BytecodeGenerator::PopRegister,
            PushBacktrack: BytecodeGenerator::PushBacktrack,
            PushCurrentPosition: BytecodeGenerator::PushCurrentPosition,
            PushRegister: BytecodeGenerator::PushRegister,
            ReadCurrentPositionFromRegister: BytecodeGenerator::ReadCurrentPositionFromRegister,
            ReadStackPointerFromRegister: BytecodeGenerator::ReadStackPointerFromRegister,
            SetCurrentPositionFromEnd: BytecodeGenerator::SetCurrentPositionFromEnd,
            SetRegister: BytecodeGenerator::SetRegister,
            Succeed: BytecodeGenerator::Succeed,
            WriteCurrentPositionToRegister: BytecodeGenerator::WriteCurrentPositionToRegister,
            ClearRegisters: BytecodeGenerator::ClearRegisters,
            WriteStackPointerToRegister: BytecodeGenerator::WriteStackPointerToRegister,
            RecordComment: BytecodeGenerator::RecordComment,
            masm: BytecodeGenerator::masm,
            Implementation: BytecodeGenerator::Implementation,
            set_backtrack_limit: |p0, p1| unsafe {
                RegExpMacroAssembler::set_backtrack_limit(p0 as *mut RegExpMacroAssembler, p1)
            },
            set_can_fallback: |p0, p1| unsafe {
                RegExpMacroAssembler::set_can_fallback(p0 as *mut RegExpMacroAssembler, p1)
            },
            set_fail_label: |p0, p1| unsafe {
                RegExpMacroAssembler::set_fail_label(p0 as *mut RegExpMacroAssembler, p1)
            },
            prologue_pushes_fail_label: |p0| unsafe {
                RegExpMacroAssembler::prologue_pushes_fail_label(p0 as *const RegExpMacroAssembler)
            },
            set_global_mode: |p0, p1| unsafe {
                RegExpMacroAssembler::set_global_mode(p0 as *mut RegExpMacroAssembler, p1)
            },
        },
    },
    rt::VTable {
        offset_to_top: -56,
        type_info: std::ptr::null(),
        slots: BytecodeWriter_vtable {
            destroy: |p0| unsafe { BytecodeGenerator::dtor((p0 as *mut u8).sub(56) as *mut BytecodeGenerator) },
            delete: |p0| unsafe {
                BytecodeGenerator::dtor((p0 as *mut u8).sub(56) as *mut BytecodeGenerator);
                rt::operator_delete((p0 as *mut u8).sub(56) as *mut rt::c_void);
            },
        },
    },
));

impl BytecodeGenerator {
    #[inline]
    pub unsafe fn CheckCharacterInRangeArray(
        this: *mut Self,
        ranges: *const ZoneList_CharacterRange,
        on_in_range: *mut Label,
    ) -> bool {
        // Disabled in the interpreter, because 1) there is no constant pool that
        // could store the ByteArray pointer, 2) bytecode size limits are not as
        // restrictive as code (e.g. branch distances on arm), 3) bytecode for
        // large character classes is already quite compact.
        // TODO(jgruber): Consider using BytecodeArrays (with a constant pool)
        // instead of plain ByteArrays; then we could implement
        // CheckCharacterInRangeArray in the interpreter.
        false
    }

    #[inline]
    pub unsafe fn CheckCharacterNotInRangeArray(
        this: *mut Self,
        ranges: *const ZoneList_CharacterRange,
        on_not_in_range: *mut Label,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn RecordComment(this: *mut Self, comment: string_view) {}

    #[inline]
    pub unsafe fn masm(this: *mut Self) -> *mut MacroAssembler { std::ptr::null_mut::<MacroAssembler>() }

    // Tracks a just-emitted AdvanceCurrentPosition so the next GoTo can fuse
    // both into a single kAdvanceCpAndGoto bytecode.
    pub const kInvalidPC: i32 = -1;
}
