// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-bytecode-peephole.cc, src/regexp/regexp-bytecode-peephole.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::allocation_type;
use crate::src::copies::base::lazy_instance::LeakyObject_BytecodePeepholeSequences;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_BytecodeArgumentCheck_ptr, op_eq___wrap_iter_const_BytecodeArgumentCheck_ptr_ref,
};
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_1d81, unique_ptr_BytecodeSequenceNode};
use crate::src::copies::lib::__optional::optional::{__Cr_optional_Bytecode_bb8ed, optional_ZoneVector_u8};
use crate::src::copies::lib::__vector::vector::{
    vector_BytecodeArgument, vector_BytecodeArgumentCheck, vector_BytecodeArgumentMapping,
};
use crate::src::copies::lib::list::{
    __list_iterator_u32_void_ptr, list_u32_ZoneAllocator_u32, op_ne___list_iterator_u32_void_ptr_ref,
};
use crate::src::copies::lib::map::{
    __map_const_iterator_7d36, __map_iterator_8192, map_i32_i32_less_i32_9142, op_ne___map_const_iterator_7d36_ref,
    op_ne___map_iterator_8192_ref,
};
use crate::src::copies::lib::unordered_map::{
    op_eq___hash_map_const_iterator_174e_ref, op_eq___hash_map_iterator_fcba_ref, unordered_map_Bytecode_ba85,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle_RegExpData, DirectHandle_TrustedByteArray};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_TrustedByteArray_4388;
use crate::src::objects::js_regexp::RegExpData;
use crate::src::objects::string::String_;
use crate::src::regexp::regexp_ast::StandardCharacterSet;
use crate::src::regexp::regexp_bytecode_generator::BytecodeWriter;
use crate::src::regexp::regexp_bytecodes::{
    Bytecode, BytecodeOperandType, Bytecodes, RegExpBytecodeDisassemble, bytecode, bytecode_operand_type,
};
use crate::src::regexp::regexp_macro_assembler::RegExpMacroAssembler_StackCheckFlag;
use crate::src::utils::memcopy::MemCopy;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneLinkedList_u32, ZoneMap_i32_i32, ZoneVector_u8};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArgument {
    // TODO(jgruber): This should store {offset,type} as well.
    // TODO(jgruber): Consider changing offset_ to be relative to the current
    // bytecode instead of the start of the bytecode sequence that is being
    // optimized. It is confusing that src/dst offsets have different semantics.
    pub offset_: i32,
    pub length_: i32,
}

impl BytecodeArgument {
    #[inline]
    pub unsafe fn new(offset: i32, length: i32) -> Self { Self { offset_: offset, length_: length } }

    #[inline]
    pub unsafe fn offset(self) -> i32 { self.offset_ }

    #[inline]
    pub unsafe fn length(self) -> i32 { self.length_ }
}

// Describes a bytecode operand for use in a peephole sequence.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpInfo {
    pub offset: u16,
    pub type_: BytecodeOperandType,
}

impl OpInfo {
    #[inline]
    pub unsafe fn size(self) -> i32 { Bytecodes::Size_BytecodeOperandType(self.type_) as i32 }

    // Usage:
    //   OpInfo::Get<BytecodeOperands<BYTECODE>,
    //   BytecodeOperands<BYTECODE>::Operand::OPERAND>()
    #[inline]
    pub unsafe fn Get_BytecodeOperands_47_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_47_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_47_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_47_1() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_47_1_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_47_1_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_45_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_45_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_45_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_45_1() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_45_1_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_45_1_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_45_2() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_45_2_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_45_2_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_46_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_46_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_46_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_46_1() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_46_1_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_46_1_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_46_2() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_46_2_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_46_2_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_38_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_38_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_38_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_38_1() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_38_1_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_38_1_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_20_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_20_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_20_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_20_1() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_20_1_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_20_1_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_22_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_22_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_22_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_22_1() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_22_1_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_22_1_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_22_2() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_22_2_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_22_2_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_28_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_28_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_28_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_28_1() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_28_1_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_28_1_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_16_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_16_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_16_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_41_1() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_41_1_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_41_1_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_41_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_41_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_41_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_41_2() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_41_2_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_41_2_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_17_1() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_17_1_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_17_1_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_17_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_17_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_17_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_17_2() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_17_2_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_17_2_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_54_1() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_54_1_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_54_1_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_54_3() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_54_3_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_54_3_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_54_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_54_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_54_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_54_4() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_54_4_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_54_4_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_54_5() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_54_5_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_54_5_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_54_2() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_54_2_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_54_2_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_56_1() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_56_1_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_56_1_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_56_3() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_56_3_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_56_3_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_56_2() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_56_2_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_56_2_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_56_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_56_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_56_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_56_4() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_56_4_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_56_4_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_56_5() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_56_5_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_56_5_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_55_1() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_55_1_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_55_1_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_55_4() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_55_4_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_55_4_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_55_2() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_55_2_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_55_2_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_55_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_55_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_55_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_55_3() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_55_3_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_55_3_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_55_5() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_55_5_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_55_5_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_55_6() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_55_6_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_55_6_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_57_1() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_57_1_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_57_1_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_57_4() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_57_4_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_57_4_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_57_2() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_57_2_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_57_2_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_57_3() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_57_3_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_57_3_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_57_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_57_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_57_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_57_5() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_57_5_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_57_5_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_57_6() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_57_6_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_57_6_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_58_1() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_58_1_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_58_1_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_58_4() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_58_4_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_58_4_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_58_2() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_58_2_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_58_2_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_58_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_58_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_58_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_58_5() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_58_5_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_58_5_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_58_6() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_58_6_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_58_6_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_58_3() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_58_3_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_58_3_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_1() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_60_1_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_60_1_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_60_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_60_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_2() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_60_2_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_60_2_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_3() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_60_3_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_60_3_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_5() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_60_5_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_60_5_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_4() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_60_4_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_60_4_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_6() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_60_6_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_60_6_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_7() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_60_7_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_60_7_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_8() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_60_8_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_60_8_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_9() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_60_9_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_60_9_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_10() -> Self {
        Self {
            offset: OpInfo_Get_BytecodeOperands_60_10_kOffset as u16,
            type_: OpInfo_Get_BytecodeOperands_60_10_kType,
        }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_11() -> Self {
        Self {
            offset: OpInfo_Get_BytecodeOperands_60_11_kOffset as u16,
            type_: OpInfo_Get_BytecodeOperands_60_11_kType,
        }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_12() -> Self {
        Self {
            offset: OpInfo_Get_BytecodeOperands_60_12_kOffset as u16,
            type_: OpInfo_Get_BytecodeOperands_60_12_kType,
        }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_13() -> Self {
        Self {
            offset: OpInfo_Get_BytecodeOperands_60_13_kOffset as u16,
            type_: OpInfo_Get_BytecodeOperands_60_13_kType,
        }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_14() -> Self {
        Self {
            offset: OpInfo_Get_BytecodeOperands_60_14_kOffset as u16,
            type_: OpInfo_Get_BytecodeOperands_60_14_kType,
        }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_15() -> Self {
        Self {
            offset: OpInfo_Get_BytecodeOperands_60_15_kOffset as u16,
            type_: OpInfo_Get_BytecodeOperands_60_15_kType,
        }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_16() -> Self {
        Self {
            offset: OpInfo_Get_BytecodeOperands_60_16_kOffset as u16,
            type_: OpInfo_Get_BytecodeOperands_60_16_kType,
        }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_17() -> Self {
        Self {
            offset: OpInfo_Get_BytecodeOperands_60_17_kOffset as u16,
            type_: OpInfo_Get_BytecodeOperands_60_17_kType,
        }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_18() -> Self {
        Self {
            offset: OpInfo_Get_BytecodeOperands_60_18_kOffset as u16,
            type_: OpInfo_Get_BytecodeOperands_60_18_kType,
        }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_60_19() -> Self {
        Self {
            offset: OpInfo_Get_BytecodeOperands_60_19_kOffset as u16,
            type_: OpInfo_Get_BytecodeOperands_60_19_kType,
        }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_59_1() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_59_1_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_59_1_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_59_2() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_59_2_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_59_2_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_59_3() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_59_3_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_59_3_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_59_5() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_59_5_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_59_5_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_59_7() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_59_7_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_59_7_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_59_0() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_59_0_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_59_0_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_59_6() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_59_6_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_59_6_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_59_8() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_59_8_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_59_8_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_59_4() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_59_4_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_59_4_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_59_11() -> Self {
        Self {
            offset: OpInfo_Get_BytecodeOperands_59_11_kOffset as u16,
            type_: OpInfo_Get_BytecodeOperands_59_11_kType,
        }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_59_9() -> Self {
        Self { offset: OpInfo_Get_BytecodeOperands_59_9_kOffset as u16, type_: OpInfo_Get_BytecodeOperands_59_9_kType }
    }

    #[inline]
    pub unsafe fn Get_BytecodeOperands_59_10() -> Self {
        Self {
            offset: OpInfo_Get_BytecodeOperands_59_10_kOffset as u16,
            type_: OpInfo_Get_BytecodeOperands_59_10_kType,
        }
    }
}

pub const OpInfo_Get_BytecodeOperands_57_4_kOffset: i32 = 12;

pub const OpInfo_Get_BytecodeOperands_46_2_kOffset: i32 = 12;

pub const OpInfo_Get_BytecodeOperands_45_2_kOffset: i32 = 12;

pub const OpInfo_Get_BytecodeOperands_55_4_kOffset: i32 = 12;

pub const OpInfo_Get_BytecodeOperands_59_3_kOffset: i32 = 12;

pub const OpInfo_Get_BytecodeOperands_56_4_kOffset: i32 = 12;

pub const OpInfo_Get_BytecodeOperands_59_4_kOffset: i32 = 16;

pub const OpInfo_Get_BytecodeOperands_56_5_kOffset: i32 = 16;

pub const OpInfo_Get_BytecodeOperands_55_5_kOffset: i32 = 16;

pub const OpInfo_Get_BytecodeOperands_57_5_kOffset: i32 = 16;

pub const OpInfo_Get_BytecodeOperands_55_6_kOffset: i32 = 20;

pub const OpInfo_Get_BytecodeOperands_57_6_kOffset: i32 = 20;

pub const OpInfo_Get_BytecodeOperands_59_5_kOffset: i32 = 20;

pub const OpInfo_Get_BytecodeOperands_54_3_kOffset: i32 = 24;

pub const OpInfo_Get_BytecodeOperands_60_3_kOffset: i32 = 24;

pub const OpInfo_Get_BytecodeOperands_58_4_kOffset: i32 = 24;

pub const OpInfo_Get_BytecodeOperands_59_6_kOffset: i32 = 24;

pub const OpInfo_Get_BytecodeOperands_58_5_kOffset: i32 = 28;

pub const OpInfo_Get_BytecodeOperands_60_4_kOffset: i32 = 28;

pub const OpInfo_Get_BytecodeOperands_54_4_kOffset: i32 = 28;

pub const OpInfo_Get_BytecodeOperands_59_7_kOffset: i32 = 28;

pub const OpInfo_Get_BytecodeOperands_28_0_kOffset: i32 = 2;

pub const OpInfo_Get_BytecodeOperands_20_0_kOffset: i32 = 2;

pub const OpInfo_Get_BytecodeOperands_58_0_kOffset: i32 = 2;

pub const OpInfo_Get_BytecodeOperands_47_0_kOffset: i32 = 2;

pub const OpInfo_Get_BytecodeOperands_17_0_kOffset: i32 = 2;

pub const OpInfo_Get_BytecodeOperands_54_0_kOffset: i32 = 2;

pub const OpInfo_Get_BytecodeOperands_22_0_kOffset: i32 = 2;

pub const OpInfo_Get_BytecodeOperands_55_0_kOffset: i32 = 2;

pub const OpInfo_Get_BytecodeOperands_41_0_kOffset: i32 = 2;

pub const OpInfo_Get_BytecodeOperands_60_0_kOffset: i32 = 2;

pub const OpInfo_Get_BytecodeOperands_59_0_kOffset: i32 = 2;

pub const OpInfo_Get_BytecodeOperands_56_0_kOffset: i32 = 2;

pub const OpInfo_Get_BytecodeOperands_57_0_kOffset: i32 = 2;

pub const OpInfo_Get_BytecodeOperands_59_8_kOffset: i32 = 32;

pub const OpInfo_Get_BytecodeOperands_60_5_kOffset: i32 = 32;

pub const OpInfo_Get_BytecodeOperands_54_5_kOffset: i32 = 32;

pub const OpInfo_Get_BytecodeOperands_58_6_kOffset: i32 = 32;

pub const OpInfo_Get_BytecodeOperands_59_9_kOffset: i32 = 36;

pub const OpInfo_Get_BytecodeOperands_60_6_kOffset: i32 = 36;

pub const OpInfo_Get_BytecodeOperands_59_10_kOffset: i32 = 40;

pub const OpInfo_Get_BytecodeOperands_60_7_kOffset: i32 = 40;

pub const OpInfo_Get_BytecodeOperands_59_11_kOffset: i32 = 44;

pub const OpInfo_Get_BytecodeOperands_60_8_kOffset: i32 = 44;

pub const OpInfo_Get_BytecodeOperands_60_9_kOffset: i32 = 48;

pub const OpInfo_Get_BytecodeOperands_56_1_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_54_1_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_22_1_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_28_1_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_16_0_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_47_1_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_20_1_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_45_0_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_17_1_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_38_0_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_59_1_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_46_0_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_58_1_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_60_1_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_55_1_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_57_1_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_41_1_kOffset: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_60_10_kOffset: i32 = 52;

pub const OpInfo_Get_BytecodeOperands_60_11_kOffset: i32 = 56;

pub const OpInfo_Get_BytecodeOperands_60_12_kOffset: i32 = 60;

pub const OpInfo_Get_BytecodeOperands_60_13_kOffset: i32 = 64;

pub const OpInfo_Get_BytecodeOperands_60_14_kOffset: i32 = 68;

pub const OpInfo_Get_BytecodeOperands_58_2_kOffset: i32 = 6;

pub const OpInfo_Get_BytecodeOperands_55_2_kOffset: i32 = 6;

pub const OpInfo_Get_BytecodeOperands_56_2_kOffset: i32 = 6;

pub const OpInfo_Get_BytecodeOperands_57_2_kOffset: i32 = 6;

pub const OpInfo_Get_BytecodeOperands_60_15_kOffset: i32 = 72;

pub const OpInfo_Get_BytecodeOperands_60_16_kOffset: i32 = 76;

pub const OpInfo_Get_BytecodeOperands_60_17_kOffset: i32 = 80;

pub const OpInfo_Get_BytecodeOperands_60_18_kOffset: i32 = 84;

pub const OpInfo_Get_BytecodeOperands_60_19_kOffset: i32 = 88;

pub const OpInfo_Get_BytecodeOperands_46_1_kOffset: i32 = 8;

pub const OpInfo_Get_BytecodeOperands_59_2_kOffset: i32 = 8;

pub const OpInfo_Get_BytecodeOperands_60_2_kOffset: i32 = 8;

pub const OpInfo_Get_BytecodeOperands_56_3_kOffset: i32 = 8;

pub const OpInfo_Get_BytecodeOperands_17_2_kOffset: i32 = 8;

pub const OpInfo_Get_BytecodeOperands_55_3_kOffset: i32 = 8;

pub const OpInfo_Get_BytecodeOperands_22_2_kOffset: i32 = 8;

pub const OpInfo_Get_BytecodeOperands_41_2_kOffset: i32 = 8;

pub const OpInfo_Get_BytecodeOperands_38_1_kOffset: i32 = 8;

pub const OpInfo_Get_BytecodeOperands_54_2_kOffset: i32 = 8;

pub const OpInfo_Get_BytecodeOperands_57_3_kOffset: i32 = 8;

pub const OpInfo_Get_BytecodeOperands_45_1_kOffset: i32 = 8;

pub const OpInfo_Get_BytecodeOperands_58_3_kOffset: i32 = 8;

pub const OpInfo_Get_BytecodeOperands_38_1_kType: BytecodeOperandType = bytecode_operand_type::kBitTable;

pub const OpInfo_Get_BytecodeOperands_60_2_kType: BytecodeOperandType = bytecode_operand_type::kBitTable;

pub const OpInfo_Get_BytecodeOperands_58_3_kType: BytecodeOperandType = bytecode_operand_type::kBitTable;

pub const OpInfo_Get_BytecodeOperands_54_2_kType: BytecodeOperandType = bytecode_operand_type::kBitTable;

pub const OpInfo_Get_BytecodeOperands_57_4_kType: BytecodeOperandType = bytecode_operand_type::kBoundsCheckOffset;

pub const OpInfo_Get_BytecodeOperands_41_1_kType: BytecodeOperandType = bytecode_operand_type::kBoundsCheckOffset;

pub const OpInfo_Get_BytecodeOperands_17_1_kType: BytecodeOperandType = bytecode_operand_type::kBoundsCheckOffset;

pub const OpInfo_Get_BytecodeOperands_58_4_kType: BytecodeOperandType = bytecode_operand_type::kBoundsCheckOffset;

pub const OpInfo_Get_BytecodeOperands_56_3_kType: BytecodeOperandType = bytecode_operand_type::kBoundsCheckOffset;

pub const OpInfo_Get_BytecodeOperands_54_3_kType: BytecodeOperandType = bytecode_operand_type::kBoundsCheckOffset;

pub const OpInfo_Get_BytecodeOperands_59_4_kType: BytecodeOperandType = bytecode_operand_type::kBoundsCheckOffset;

pub const OpInfo_Get_BytecodeOperands_60_3_kType: BytecodeOperandType = bytecode_operand_type::kBoundsCheckOffset;

pub const OpInfo_Get_BytecodeOperands_60_9_kType: BytecodeOperandType = bytecode_operand_type::kBoundsCheckOffset;

pub const OpInfo_Get_BytecodeOperands_55_4_kType: BytecodeOperandType = bytecode_operand_type::kBoundsCheckOffset;

pub const OpInfo_Get_BytecodeOperands_28_0_kType: BytecodeOperandType = bytecode_operand_type::kChar;

pub const OpInfo_Get_BytecodeOperands_22_0_kType: BytecodeOperandType = bytecode_operand_type::kChar;

pub const OpInfo_Get_BytecodeOperands_55_2_kType: BytecodeOperandType = bytecode_operand_type::kChar;

pub const OpInfo_Get_BytecodeOperands_58_2_kType: BytecodeOperandType = bytecode_operand_type::kChar;

pub const OpInfo_Get_BytecodeOperands_20_0_kType: BytecodeOperandType = bytecode_operand_type::kChar;

pub const OpInfo_Get_BytecodeOperands_57_2_kType: BytecodeOperandType = bytecode_operand_type::kChar;

pub const OpInfo_Get_BytecodeOperands_56_2_kType: BytecodeOperandType = bytecode_operand_type::kChar;

pub const OpInfo_Get_BytecodeOperands_57_3_kType: BytecodeOperandType = bytecode_operand_type::kChar;

pub const OpInfo_Get_BytecodeOperands_60_19_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_56_5_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_54_4_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_28_1_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_60_4_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_59_10_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_58_6_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_60_16_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_60_13_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_45_2_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_55_6_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_38_0_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_57_5_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_17_2_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_59_9_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_54_5_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_47_1_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_55_5_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_58_5_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_59_11_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_46_2_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_22_2_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_41_2_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_57_6_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_16_0_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_20_1_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_56_4_kType: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const OpInfo_Get_BytecodeOperands_41_0_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_57_0_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_60_1_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_60_10_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_54_0_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_47_0_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_59_0_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_56_0_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_59_1_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_17_0_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_55_1_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_55_0_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_60_0_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_57_1_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_58_1_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_60_8_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_54_1_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_58_0_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_56_1_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_60_5_kType: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const OpInfo_Get_BytecodeOperands_55_3_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_59_3_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_60_17_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_60_14_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_59_2_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_46_1_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_22_1_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_59_7_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_45_0_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_60_11_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_60_15_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_59_6_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_60_18_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_45_1_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_59_5_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_46_0_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_60_7_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_60_6_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_59_8_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

pub const OpInfo_Get_BytecodeOperands_60_12_kType: BytecodeOperandType = bytecode_operand_type::kUint32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArgumentMapping {
    pub base: BytecodeArgument,
    pub type_: BytecodeArgumentMapping_Type,
    pub op_info_: OpInfo,
}

pub type BytecodeArgumentMapping_Type = u8;
pub mod bytecode_argument_mapping_type {
    pub const kDefault: u8 = 0;
    pub const kOffsetAfterSequence: u8 = 1;
}

impl BytecodeArgumentMapping {
    #[inline]
    pub unsafe fn new_i32(offset: i32, length: i32, op_info: OpInfo) -> Self {
        Self {
            base: BytecodeArgument::new(offset, length),
            type_: bytecode_argument_mapping_type::kDefault,
            op_info_: op_info,
        }
    }

    #[inline]
    pub unsafe fn new(type_: BytecodeArgumentMapping_Type, op_info: OpInfo) -> Self {
        Self { base: BytecodeArgument::new(-1, -1), type_, op_info_: op_info }
    }

    #[inline]
    pub unsafe fn type_(self) -> BytecodeArgumentMapping_Type { self.type_ }

    #[inline]
    pub unsafe fn new_offset(self) -> i32 { self.op_info_.offset as i32 }

    #[inline]
    pub unsafe fn new_operand_type(self) -> BytecodeOperandType { self.op_info_.type_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArgumentCheck {
    pub base: BytecodeArgument,
    pub type_: BytecodeArgumentCheck_CheckType,
    pub check_offset: i32,
    pub check_length: i32,
}

pub type BytecodeArgumentCheck_CheckType = u32;
impl BytecodeArgumentCheck {
    pub const kCheckAddress: BytecodeArgumentCheck_CheckType = 0;
    pub const kCheckValue: BytecodeArgumentCheck_CheckType = 1;

    #[inline]
    pub unsafe fn new(offset: i32, length: i32, check_offset: i32) -> Self {
        Self { base: BytecodeArgument::new(offset, length), type_: Self::kCheckAddress, check_offset, check_length: 0 }
    }

    #[inline]
    pub unsafe fn new_i32(offset: i32, length: i32, check_offset: i32, check_length: i32) -> Self {
        Self { base: BytecodeArgument::new(offset, length), type_: Self::kCheckValue, check_offset, check_length }
    }
}

// Trie-Node for storing bytecode sequences we want to optimize.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeSequenceNode {
    pub bytecode_: __Cr_optional_Bytecode_bb8ed,
    pub bytecode_replacement_: __Cr_optional_Bytecode_bb8ed,
    pub index_in_sequence_: i32,
    pub start_offset_: i32,
    pub parent_: *mut BytecodeSequenceNode,
    pub children_: unordered_map_Bytecode_ba85,
    pub argument_mapping_: vector_BytecodeArgumentMapping,
    pub argument_check_: vector_BytecodeArgumentCheck,
    pub argument_ignored_: vector_BytecodeArgument,
    // True, iff the node has been fully created (including conditions). This
    // implies that it is invalid to add further conditions.
    // Note that it currently *is* valid to define the replacement bytecode and
    // its arguments mappings after a node has been sealed.
    pub sealed_: bool,
}

impl BytecodeSequenceNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_BytecodeArgument::dtor(&raw mut (*this).argument_ignored_);
        vector_BytecodeArgumentCheck::dtor(&raw mut (*this).argument_check_);
        vector_BytecodeArgumentMapping::dtor(&raw mut (*this).argument_mapping_);
        unordered_map_Bytecode_ba85::dtor(&raw mut (*this).children_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodePeepholeSequences {
    pub sequences_: BytecodeSequenceNode,
}

impl BytecodePeepholeSequences {
    #[inline]
    pub unsafe fn sequences(this: *const Self) -> *const BytecodeSequenceNode { &raw const (*this).sequences_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodePeephole {
    pub dst_writer_: *mut BytecodeWriter,
    pub src_writer_: *const BytecodeWriter,
    // TODO(jgruber): We should also replace all of these raw offsets with
    // OpInfo. That should allow us to not expose the "raw" Emit publicly in the
    // Writer.
    // Number of times a jump destination is used within the bytecode.
    // Key: Jump destination (offset in old bytecode).
    // Value: Number of times jump destination is used.
    pub jump_usage_counts_: ZoneMap_i32_i32,
    // Maps offsets in old bytecode to fixups of destinations (delta to new
    // bytecode).
    // Key: Offset in old bytecode from where the fixup is valid.
    // Value: Delta to map jump destinations from old bytecode to new bytecode in
    // bytes.
    pub jump_destination_fixups_: ZoneMap_i32_i32,
    pub zone_: *mut Zone,
    // Points at the first pc in src_writer that has not yet been emitted. Used
    // for batch copying unchanged regions of the incoming bytecodes.
    pub next_src_pc_to_emit_: i32,
}

impl rt::Destroy for BytecodePeephole {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodePeephole) { BytecodePeephole::dtor(this) }
}

impl BytecodePeephole {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneMap_i32_i32::dtor(&raw mut (*this).jump_destination_fixups_);
        ZoneMap_i32_i32::dtor(&raw mut (*this).jump_usage_counts_);
    }
}

pub unsafe fn GetValue_i32(buffer: *const u8, pos: i32) -> i32 { *(buffer.offset(pos as isize) as *const i32) }

pub unsafe fn GetValue_i16(buffer: *const u8, pos: i32) -> i16 { *(buffer.offset(pos as isize) as *const i16) }

pub unsafe fn GetValue_u8(buffer: *const u8, pos: i32) -> u8 { *buffer.offset(pos as isize) }

pub unsafe fn GetArgumentValue(bytecode: *const u8, offset: i32, length: i32) -> i32 {
    match length {
        1 => GetValue_u8(bytecode, offset) as i32,
        2 => GetValue_i16(bytecode, offset) as i32,
        4 => GetValue_i32(bytecode, offset),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

impl BytecodeSequenceNode {
    pub unsafe fn ctor(this: *mut Self, bytecode: __Cr_optional_Bytecode_bb8ed) {
        (*this).bytecode_ = bytecode;
        (*this).bytecode_replacement_ = __Cr_optional_Bytecode_bb8ed::new(nullopt);
        (*this).index_in_sequence_ = 0;
        (*this).start_offset_ = 0;
        (*this).parent_ = std::ptr::null_mut::<Self>();
        (*this).children_ = unordered_map_Bytecode_ba85::new();
        (*this).argument_mapping_ = vector_BytecodeArgumentMapping::new();
        (*this).argument_check_ = vector_BytecodeArgumentCheck::new();
        (*this).argument_ignored_ = vector_BytecodeArgument::new();
        (*this).sealed_ = false;
    }

    pub unsafe fn FollowedBy(this: *mut Self, bytecode: Bytecode) -> *mut Self {
        (*this).sealed_ = true;
        if op_eq___hash_map_iterator_fcba_ref(
            unordered_map_Bytecode_ba85::find(&raw mut (*this).children_, &raw const bytecode),
            unordered_map_Bytecode_ba85::end(&raw mut (*this).children_),
        ) {
            let mut new_node = make_unique_1d81(bytecode);
            let _new_node = rt::guard(&raw mut new_node);
            // If node is not the first in the sequence, set offsets and parent.
            if (*this).bytecode_.base.base.base.base.base.has_value() {
                (*new_node.op_arrow()).start_offset_ = (*this).start_offset_.wrapping_add(Bytecodes::Size_Bytecode(
                    *__Cr_optional_Bytecode_bb8ed::value(&raw mut (*this).bytecode_),
                ) as i32);
                (*new_node.op_arrow()).index_in_sequence_ = (*this).index_in_sequence_.wrapping_add(1);
                (*new_node.op_arrow()).parent_ = this;
            }
            unique_ptr_BytecodeSequenceNode::op_assign(
                unordered_map_Bytecode_ba85::op_index(&raw mut (*this).children_, &raw const bytecode),
                &raw mut new_node,
            );
        }
        let node: *mut Self =
            (*unordered_map_Bytecode_ba85::op_index(&raw mut (*this).children_, &raw const bytecode)).get();
        node
    }

    pub unsafe fn ReplaceWith(this: *mut Self, bytecode: Bytecode) -> *mut Self {
        (*this).bytecode_replacement_ = __Cr_optional_Bytecode_bb8ed::new_Bytecode_ref_0(bytecode);
        this
    }

    pub unsafe fn MapArgument(
        this: *mut Self,
        to_op_info: OpInfo,
        from_bytecode_sequence_index: i32,
        from_op_info: OpInfo,
    ) -> *mut Self {
        let src_offset = from_op_info.offset as i32;
        let src_size: i32 = from_op_info.size();
        let ref_node: *mut Self = Self::GetNodeByIndexInSequence(this, from_bytecode_sequence_index);
        let offset_from_start_of_sequence: i32 = (*ref_node).start_offset_.wrapping_add(src_offset);
        vector_BytecodeArgumentMapping::push_back(
            &raw mut (*this).argument_mapping_,
            &mut BytecodeArgumentMapping::new_i32(offset_from_start_of_sequence, src_size, to_op_info),
        );
        this
    }

    pub unsafe fn EmitOffsetAfterSequence(this: *mut Self, op_info: OpInfo) -> *mut Self {
        vector_BytecodeArgumentMapping::push_back(
            &raw mut (*this).argument_mapping_,
            &mut BytecodeArgumentMapping::new(bytecode_argument_mapping_type::kOffsetAfterSequence, op_info),
        );
        this
    }

    pub unsafe fn IfArgumentEqualsOffset(this: *mut Self, op_info: OpInfo, check_byte_offset: i32) -> *mut Self {
        let size: i32 = op_info.size();
        let offset = op_info.offset as i32;
        let offset_from_start_of_sequence: i32 = (*this).start_offset_.wrapping_add(offset);
        vector_BytecodeArgumentCheck::push_back(
            &raw mut (*this).argument_check_,
            &mut BytecodeArgumentCheck::new(offset_from_start_of_sequence, size, check_byte_offset),
        );
        this
    }

    pub unsafe fn IfArgumentEqualsValueAtOffset(
        this: *mut Self,
        this_op_info: OpInfo,
        other_bytecode_index_in_sequence: i32,
        other_op_info: OpInfo,
    ) -> *mut Self {
        let size_1: i32 = this_op_info.size();
        let size_2: i32 = other_op_info.size();
        let ref_node: *mut Self = Self::GetNodeByIndexInSequence(this, other_bytecode_index_in_sequence);
        let offset_from_start_of_sequence: i32 = (*this).start_offset_.wrapping_add(this_op_info.offset as i32);
        let other_offset_from_start_of_sequence: i32 =
            (*ref_node).start_offset_.wrapping_add(other_op_info.offset as i32);
        vector_BytecodeArgumentCheck::push_back(
            &raw mut (*this).argument_check_,
            &mut BytecodeArgumentCheck::new_i32(
                offset_from_start_of_sequence,
                size_1,
                other_offset_from_start_of_sequence,
                size_2,
            ),
        );
        this
    }

    pub unsafe fn IgnoreArgument(this: *mut Self, bytecode_index_in_sequence: i32, op_info: OpInfo) -> *mut Self {
        let size: i32 = op_info.size();
        let offset = op_info.offset as i32;
        let ref_node: *mut Self = Self::GetNodeByIndexInSequence(this, bytecode_index_in_sequence);
        let offset_from_start_of_sequence: i32 = (*ref_node).start_offset_.wrapping_add(offset);
        vector_BytecodeArgument::push_back(
            &raw mut (*this).argument_ignored_,
            &mut BytecodeArgument::new(offset_from_start_of_sequence, size),
        );
        this
    }

    pub unsafe fn CheckArguments(this: *const Self, bytecode: *const u8, pc: i32) -> bool {
        let mut is_valid: bool = true;
        let mut check_iter = vector_BytecodeArgumentCheck::begin(&raw const (*this).argument_check_);
        while !{
            let a_2 = vector_BytecodeArgumentCheck::end_const(&raw const (*this).argument_check_);
            op_eq___wrap_iter_const_BytecodeArgumentCheck_ptr_ref(check_iter, a_2)
        } && is_valid
        {
            let value = GetArgumentValue(
                bytecode,
                pc.wrapping_add((*check_iter.op_arrow()).base.offset()),
                (*check_iter.op_arrow()).base.length(),
            );
            if (*check_iter.op_arrow()).type_ as i32 == BytecodeArgumentCheck::kCheckAddress as i32 {
                is_valid &= value == pc.wrapping_add((*check_iter.op_arrow()).check_offset);
            } else if (*check_iter.op_arrow()).type_ as i32 == BytecodeArgumentCheck::kCheckValue as i32 {
                let other_value = GetArgumentValue(
                    bytecode,
                    pc.wrapping_add((*check_iter.op_arrow()).check_offset),
                    (*check_iter.op_arrow()).check_length,
                );
                is_valid &= value == other_value;
            } else {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            __wrap_iter_const_BytecodeArgumentCheck_ptr::op_post_inc(&raw mut check_iter, 0);
        }
        is_valid
    }

    pub unsafe fn IsSequence(this: *const Self) -> bool {
        (*this).bytecode_replacement_.base.base.base.base.base.has_value()
    }

    pub unsafe fn SequenceLength(this: *const Self) -> i32 {
        (*this).start_offset_.wrapping_add(Bytecodes::Size_Bytecode(*__Cr_optional_Bytecode_bb8ed::value_const(
            &raw const (*this).bytecode_,
        )) as i32)
    }

    pub unsafe fn OptimizedBytecode(this: *const Self) -> Bytecode {
        *__Cr_optional_Bytecode_bb8ed::value_const(&raw const (*this).bytecode_replacement_)
    }

    pub unsafe fn Find(this: *const Self, bytecode: Bytecode) -> *mut Self {
        let found = unordered_map_Bytecode_ba85::find_const(&raw const (*this).children_, &raw const bytecode);
        if op_eq___hash_map_const_iterator_174e_ref(
            found,
            unordered_map_Bytecode_ba85::end_const(&raw const (*this).children_),
        ) {
            return std::ptr::null_mut::<Self>();
        }
        (*found.op_arrow()).second.get()
    }

    pub unsafe fn ArgumentSize(this: *const Self) -> usize {
        vector_BytecodeArgumentMapping::size(&raw const (*this).argument_mapping_)
    }

    pub unsafe fn ArgumentMapping(this: *const Self, index: usize) -> BytecodeArgumentMapping {
        *vector_BytecodeArgumentMapping::at(&raw const (*this).argument_mapping_, index)
    }

    pub unsafe fn GetNodeByIndexInSequence(this: *mut Self, index_in_sequence: i32) -> *mut Self {
        if index_in_sequence < (*this).index_in_sequence_ {
            Self::GetNodeByIndexInSequence((*this).parent_, index_in_sequence)
        } else {
            this
        }
    }
}

impl BytecodePeepholeSequences {
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeSequenceNode::ctor(&raw mut (*this).sequences_, __Cr_optional_Bytecode_bb8ed::new(nullopt));
        Self::DefineStandardSequences(this);
    }

    pub unsafe fn CreateSequence(this: *mut Self, bytecode: Bytecode) -> *mut BytecodeSequenceNode {
        BytecodeSequenceNode::FollowedBy(&raw mut (*this).sequences_, bytecode)
    }
}

impl BytecodePeephole {
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        src_writer: *const BytecodeWriter,
        dst_writer: *mut BytecodeWriter,
    ) {
        (*this).dst_writer_ = dst_writer;
        (*this).src_writer_ = src_writer;
        ZoneMap_i32_i32::ctor(&raw mut (*this).jump_usage_counts_, zone);
        ZoneMap_i32_i32::ctor(&raw mut (*this).jump_destination_fixups_, zone);
        (*this).zone_ = zone;
        (*this).next_src_pc_to_emit_ = 0;
        ZoneVector_u8::reserve(
            BytecodeWriter::buffer((*this).dst_writer_),
            BytecodeWriter::length((*this).src_writer_) as usize,
        );
        // Prepare jump usage counts.
        let range_1: *const ZoneMap_i32_i32 = BytecodeWriter::jump_edges_const((*this).src_writer_);
        let mut begin_1 = map_i32_i32_less_i32_9142::begin_const(range_1 as *const map_i32_i32_less_i32_9142);
        let end_1 = map_i32_i32_less_i32_9142::end_const(range_1 as *const map_i32_i32_less_i32_9142);
        while op_ne___map_const_iterator_7d36_ref(begin_1, end_1) {
            let jump_edge = *__map_const_iterator_7d36::op_deref(&raw const begin_1);
            let jump_destination = jump_edge.second;
            let p_1 = map_i32_i32_less_i32_9142::op_index(
                &raw mut (*this).jump_usage_counts_.base,
                &raw const jump_destination,
            );
            *p_1 = (*p_1).wrapping_add(1);
            __map_const_iterator_7d36::op_inc(&raw mut begin_1);
        }
        // Sentinel fixups at beginning of bytecode (position -1) so we don't have to
        // check for end of iterator inside the fixup loop.
        // In general fixups are deltas of original offsets of jump
        // sources/destinations (in the old bytecode) to find them in the new
        // bytecode. All jump targets are fixed after the new bytecode is fully
        // emitted in the internal buffer.
        map_i32_i32_less_i32_9142::emplace_i32_i32(&raw mut (*this).jump_destination_fixups_.base, &mut -1, &mut 0);
        map_i32_i32_less_i32_9142::emplace_i32_i32(
            &raw mut (*this).jump_destination_fixups_.base,
            &mut (BytecodeWriter::length((*this).src_writer_) as i32),
            &mut 0,
        );
    }
}

impl BytecodePeepholeSequences {
    pub unsafe fn DefineStandardSequences(this: *mut Self) {
        BytecodeSequenceNode::IgnoreArgument(
            BytecodeSequenceNode::MapArgument(
                BytecodeSequenceNode::MapArgument(
                    BytecodeSequenceNode::MapArgument(
                        BytecodeSequenceNode::MapArgument(
                            BytecodeSequenceNode::MapArgument(
                                BytecodeSequenceNode::MapArgument(
                                    BytecodeSequenceNode::ReplaceWith(
                                        BytecodeSequenceNode::IfArgumentEqualsOffset(
                                            BytecodeSequenceNode::FollowedBy(
                                                BytecodeSequenceNode::FollowedBy(
                                                    Self::CreateSequence(this, bytecode::kLoadCurrentCharacter),
                                                    bytecode::kCheckBitInTable,
                                                ),
                                                bytecode::kAdvanceCpAndGoto,
                                            ),
                                            OpInfo::Get_BytecodeOperands_47_1(),
                                            0,
                                        ),
                                        BytecodePeepholeSequences_DefineStandardSequences_Target_586,
                                    ),
                                    OpInfo::Get_BytecodeOperands_54_0(),
                                    0,
                                    OpInfo::Get_BytecodeOperands_17_0(),
                                ),
                                OpInfo::Get_BytecodeOperands_54_1(),
                                2,
                                OpInfo::Get_BytecodeOperands_47_0(),
                            ),
                            OpInfo::Get_BytecodeOperands_54_2(),
                            1,
                            OpInfo::Get_BytecodeOperands_38_1(),
                        ),
                        OpInfo::Get_BytecodeOperands_54_3(),
                        0,
                        OpInfo::Get_BytecodeOperands_17_1(),
                    ),
                    OpInfo::Get_BytecodeOperands_54_4(),
                    1,
                    OpInfo::Get_BytecodeOperands_38_0(),
                ),
                OpInfo::Get_BytecodeOperands_54_5(),
                0,
                OpInfo::Get_BytecodeOperands_17_2(),
            ),
            2,
            OpInfo::Get_BytecodeOperands_47_1(),
        );
        BytecodeSequenceNode::IgnoreArgument(
            BytecodeSequenceNode::MapArgument(
                BytecodeSequenceNode::MapArgument(
                    BytecodeSequenceNode::MapArgument(
                        BytecodeSequenceNode::MapArgument(
                            BytecodeSequenceNode::MapArgument(
                                BytecodeSequenceNode::MapArgument(
                                    BytecodeSequenceNode::MapArgument(
                                        BytecodeSequenceNode::ReplaceWith(
                                            BytecodeSequenceNode::IfArgumentEqualsOffset(
                                                BytecodeSequenceNode::FollowedBy(
                                                    BytecodeSequenceNode::FollowedBy(
                                                        Self::CreateSequence(this, bytecode::kLoadCurrentCharacter),
                                                        bytecode::kCheckCharacterAfterAnd,
                                                    ),
                                                    bytecode::kAdvanceCpAndGoto,
                                                ),
                                                OpInfo::Get_BytecodeOperands_47_1(),
                                                0,
                                            ),
                                            BytecodePeepholeSequences_DefineStandardSequences_Target_603,
                                        ),
                                        OpInfo::Get_BytecodeOperands_55_0(),
                                        0,
                                        OpInfo::Get_BytecodeOperands_17_0(),
                                    ),
                                    OpInfo::Get_BytecodeOperands_55_1(),
                                    2,
                                    OpInfo::Get_BytecodeOperands_47_0(),
                                ),
                                OpInfo::Get_BytecodeOperands_55_2(),
                                1,
                                OpInfo::Get_BytecodeOperands_22_0(),
                            ),
                            OpInfo::Get_BytecodeOperands_55_3(),
                            1,
                            OpInfo::Get_BytecodeOperands_22_1(),
                        ),
                        OpInfo::Get_BytecodeOperands_55_4(),
                        0,
                        OpInfo::Get_BytecodeOperands_17_1(),
                    ),
                    OpInfo::Get_BytecodeOperands_55_5(),
                    1,
                    OpInfo::Get_BytecodeOperands_22_2(),
                ),
                OpInfo::Get_BytecodeOperands_55_6(),
                0,
                OpInfo::Get_BytecodeOperands_17_2(),
            ),
            2,
            OpInfo::Get_BytecodeOperands_47_1(),
        );
        // TODO(pthier): It might make sense for short sequences like this one to only
        // optimize them if the resulting optimization is not longer than the current
        // one. This could be the case if there are jumps inside the sequence and we
        // have to replicate parts of the sequence. A method to mark such sequences
        // might be useful.
        BytecodeSequenceNode::IgnoreArgument(
            BytecodeSequenceNode::MapArgument(
                BytecodeSequenceNode::MapArgument(
                    BytecodeSequenceNode::MapArgument(
                        BytecodeSequenceNode::MapArgument(
                            BytecodeSequenceNode::MapArgument(
                                BytecodeSequenceNode::MapArgument(
                                    BytecodeSequenceNode::ReplaceWith(
                                        BytecodeSequenceNode::IfArgumentEqualsOffset(
                                            BytecodeSequenceNode::FollowedBy(
                                                BytecodeSequenceNode::FollowedBy(
                                                    Self::CreateSequence(this, bytecode::kLoadCurrentCharacter),
                                                    bytecode::kCheckCharacter,
                                                ),
                                                bytecode::kAdvanceCpAndGoto,
                                            ),
                                            OpInfo::Get_BytecodeOperands_47_1(),
                                            0,
                                        ),
                                        BytecodePeepholeSequences_DefineStandardSequences_Target_626,
                                    ),
                                    OpInfo::Get_BytecodeOperands_56_0(),
                                    0,
                                    OpInfo::Get_BytecodeOperands_17_0(),
                                ),
                                OpInfo::Get_BytecodeOperands_56_1(),
                                2,
                                OpInfo::Get_BytecodeOperands_47_0(),
                            ),
                            OpInfo::Get_BytecodeOperands_56_2(),
                            1,
                            OpInfo::Get_BytecodeOperands_20_0(),
                        ),
                        OpInfo::Get_BytecodeOperands_56_3(),
                        0,
                        OpInfo::Get_BytecodeOperands_17_1(),
                    ),
                    OpInfo::Get_BytecodeOperands_56_4(),
                    1,
                    OpInfo::Get_BytecodeOperands_20_1(),
                ),
                OpInfo::Get_BytecodeOperands_56_5(),
                0,
                OpInfo::Get_BytecodeOperands_17_2(),
            ),
            2,
            OpInfo::Get_BytecodeOperands_47_1(),
        );
        BytecodeSequenceNode::IgnoreArgument(
            BytecodeSequenceNode::IgnoreArgument(
                BytecodeSequenceNode::MapArgument(
                    BytecodeSequenceNode::MapArgument(
                        BytecodeSequenceNode::MapArgument(
                            BytecodeSequenceNode::MapArgument(
                                BytecodeSequenceNode::MapArgument(
                                    BytecodeSequenceNode::MapArgument(
                                        BytecodeSequenceNode::MapArgument(
                                            BytecodeSequenceNode::ReplaceWith(
                                                BytecodeSequenceNode::IfArgumentEqualsOffset(
                                                    BytecodeSequenceNode::FollowedBy(
                                                        BytecodeSequenceNode::IfArgumentEqualsValueAtOffset(
                                                            BytecodeSequenceNode::FollowedBy(
                                                                BytecodeSequenceNode::FollowedBy(
                                                                    Self::CreateSequence(
                                                                        this,
                                                                        bytecode::kLoadCurrentCharacter,
                                                                    ),
                                                                    bytecode::kCheckCharacter,
                                                                ),
                                                                bytecode::kCheckCharacter,
                                                            ),
                                                            OpInfo::Get_BytecodeOperands_20_1(),
                                                            1,
                                                            OpInfo::Get_BytecodeOperands_20_1(),
                                                        ),
                                                        bytecode::kAdvanceCpAndGoto,
                                                    ),
                                                    OpInfo::Get_BytecodeOperands_47_1(),
                                                    0,
                                                ),
                                                BytecodePeepholeSequences_DefineStandardSequences_Target_643,
                                            ),
                                            OpInfo::Get_BytecodeOperands_57_0(),
                                            0,
                                            OpInfo::Get_BytecodeOperands_17_0(),
                                        ),
                                        OpInfo::Get_BytecodeOperands_57_1(),
                                        3,
                                        OpInfo::Get_BytecodeOperands_47_0(),
                                    ),
                                    OpInfo::Get_BytecodeOperands_57_2(),
                                    1,
                                    OpInfo::Get_BytecodeOperands_20_0(),
                                ),
                                OpInfo::Get_BytecodeOperands_57_3(),
                                2,
                                OpInfo::Get_BytecodeOperands_20_0(),
                            ),
                            OpInfo::Get_BytecodeOperands_57_4(),
                            0,
                            OpInfo::Get_BytecodeOperands_17_1(),
                        ),
                        OpInfo::Get_BytecodeOperands_57_5(),
                        1,
                        OpInfo::Get_BytecodeOperands_20_1(),
                    ),
                    OpInfo::Get_BytecodeOperands_57_6(),
                    0,
                    OpInfo::Get_BytecodeOperands_17_2(),
                ),
                2,
                OpInfo::Get_BytecodeOperands_20_1(),
            ),
            3,
            OpInfo::Get_BytecodeOperands_47_1(),
        );
        BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::ReplaceWith(BytecodeSequenceNode::IfArgumentEqualsOffset(BytecodeSequenceNode::FollowedBy(BytecodeSequenceNode::IfArgumentEqualsValueAtOffset(BytecodeSequenceNode::FollowedBy(BytecodeSequenceNode::IfArgumentEqualsOffset(BytecodeSequenceNode::FollowedBy(BytecodeSequenceNode::IfArgumentEqualsOffset(BytecodeSequenceNode::FollowedBy(Self::CreateSequence(this, bytecode::kLoadCurrentCharacter), bytecode::kCheckCharacterGT), OpInfo::Get_BytecodeOperands_28_1(), 60), bytecode::kCheckBitInTable), OpInfo::Get_BytecodeOperands_38_0(), 52), bytecode::kGoTo), OpInfo::Get_BytecodeOperands_16_0(), 1, OpInfo::Get_BytecodeOperands_28_1()), bytecode::kAdvanceCpAndGoto), OpInfo::Get_BytecodeOperands_47_1(), 0), BytecodePeepholeSequences_DefineStandardSequences_Target_665), OpInfo::Get_BytecodeOperands_58_0(), 0, OpInfo::Get_BytecodeOperands_17_0()), OpInfo::Get_BytecodeOperands_58_1(), 4, OpInfo::Get_BytecodeOperands_47_0()), OpInfo::Get_BytecodeOperands_58_2(), 1, OpInfo::Get_BytecodeOperands_28_0()), OpInfo::Get_BytecodeOperands_58_3(), 2, OpInfo::Get_BytecodeOperands_38_1()), OpInfo::Get_BytecodeOperands_58_4(), 0, OpInfo::Get_BytecodeOperands_17_1()), OpInfo::Get_BytecodeOperands_58_5(), 1, OpInfo::Get_BytecodeOperands_28_1()), OpInfo::Get_BytecodeOperands_58_6(), 0, OpInfo::Get_BytecodeOperands_17_2()), 2, OpInfo::Get_BytecodeOperands_38_0()), 3, OpInfo::Get_BytecodeOperands_16_0()), 4, OpInfo::Get_BytecodeOperands_47_1());
        BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::EmitOffsetAfterSequence(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::ReplaceWith(BytecodeSequenceNode::IfArgumentEqualsOffset(BytecodeSequenceNode::FollowedBy(BytecodeSequenceNode::FollowedBy(BytecodeSequenceNode::IfArgumentEqualsOffset(BytecodeSequenceNode::FollowedBy(BytecodeSequenceNode::IfArgumentEqualsOffset(BytecodeSequenceNode::FollowedBy(Self::CreateSequence(this, bytecode::kLoad4CurrentChars), bytecode::kAndCheck4Chars), OpInfo::Get_BytecodeOperands_45_2(), 0x24), bytecode::kAdvanceCpAndGoto), OpInfo::Get_BytecodeOperands_47_1(), 0), bytecode::kAndCheck4Chars), bytecode::kAndCheckNot4Chars), OpInfo::Get_BytecodeOperands_46_2(), 0x1c), BytecodePeepholeSequences_DefineStandardSequences_Target_697), OpInfo::Get_BytecodeOperands_59_0(), 0, OpInfo::Get_BytecodeOperands_41_0()), OpInfo::Get_BytecodeOperands_59_1(), 2, OpInfo::Get_BytecodeOperands_47_0()), OpInfo::Get_BytecodeOperands_59_2(), 1, OpInfo::Get_BytecodeOperands_45_0()), OpInfo::Get_BytecodeOperands_59_3(), 1, OpInfo::Get_BytecodeOperands_45_1()), OpInfo::Get_BytecodeOperands_59_4(), 0, OpInfo::Get_BytecodeOperands_41_1()), OpInfo::Get_BytecodeOperands_59_5(), 3, OpInfo::Get_BytecodeOperands_45_0()), OpInfo::Get_BytecodeOperands_59_6(), 3, OpInfo::Get_BytecodeOperands_45_1()), OpInfo::Get_BytecodeOperands_59_7(), 4, OpInfo::Get_BytecodeOperands_46_0()), OpInfo::Get_BytecodeOperands_59_8(), 4, OpInfo::Get_BytecodeOperands_46_1()), OpInfo::Get_BytecodeOperands_59_9(), 3, OpInfo::Get_BytecodeOperands_45_2()), OpInfo::Get_BytecodeOperands_59_10()), OpInfo::Get_BytecodeOperands_59_11(), 0, OpInfo::Get_BytecodeOperands_41_2()), 2, OpInfo::Get_BytecodeOperands_47_1()), 1, OpInfo::Get_BytecodeOperands_45_2());
        // The original bytecode sequence for kSkipUntilOneOfMasked3 is:
        //
        // sequence offset name
        // bc0   0  SkipUntilBitInTable
        // bc1  24  Load4CurrentChars
        // bc2  30  AndCheck4Chars
        // bc3  40  AdvanceCpAndGoto
        // bc4  48  Load4CurrentChars
        // bc5  54  AndCheck4Chars
        // bc6  64  AndCheck4Chars
        // bc7  74  AndCheckNot4Chars
        let s0: *mut BytecodeSequenceNode = BytecodeSequenceNode::IfArgumentEqualsOffset(
            BytecodeSequenceNode::IfArgumentEqualsOffset(
                Self::CreateSequence(this, bytecode::kSkipUntilBitInTable),
                OpInfo::Get_BytecodeOperands_54_4(),
                BytecodePeepholeSequences_DefineStandardSequences_kOffsetOfBc1Load4CurrentChars,
            ),
            OpInfo::Get_BytecodeOperands_54_5(),
            BytecodePeepholeSequences_DefineStandardSequences_kOffsetOfBc1Load4CurrentChars,
        );
        let s1: *mut BytecodeSequenceNode = BytecodeSequenceNode::IfArgumentEqualsOffset(
            BytecodeSequenceNode::FollowedBy(
                BytecodeSequenceNode::FollowedBy(s0, bytecode::kLoad4CurrentChars),
                bytecode::kAndCheck4Chars,
            ),
            OpInfo::Get_BytecodeOperands_45_2(),
            BytecodePeepholeSequences_DefineStandardSequences_kOffsetOfBc4Load4CurrentChars,
        );
        let s2: *mut BytecodeSequenceNode = BytecodeSequenceNode::IfArgumentEqualsOffset(
            BytecodeSequenceNode::FollowedBy(s1, bytecode::kAdvanceCpAndGoto),
            OpInfo::Get_BytecodeOperands_47_1(),
            BytecodePeepholeSequences_DefineStandardSequences_kOffsetOfBc0SkipUntilBitInTable,
        );
        let s3: *mut BytecodeSequenceNode = BytecodeSequenceNode::IfArgumentEqualsOffset(
            BytecodeSequenceNode::FollowedBy(
                BytecodeSequenceNode::FollowedBy(
                    BytecodeSequenceNode::FollowedBy(
                        BytecodeSequenceNode::IfArgumentEqualsOffset(
                            BytecodeSequenceNode::FollowedBy(s2, bytecode::kLoad4CurrentChars),
                            OpInfo::Get_BytecodeOperands_41_2(),
                            BytecodePeepholeSequences_DefineStandardSequences_kOffsetOfBc3AdvanceCpAndGoto,
                        ),
                        bytecode::kAndCheck4Chars,
                    ),
                    bytecode::kAndCheck4Chars,
                ),
                bytecode::kAndCheckNot4Chars,
            ),
            OpInfo::Get_BytecodeOperands_46_2(),
            BytecodePeepholeSequences_DefineStandardSequences_kOffsetOfBc3AdvanceCpAndGoto,
        );
        BytecodeSequenceNode::EmitOffsetAfterSequence(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::ReplaceWith(s3, BytecodePeepholeSequences_DefineStandardSequences_Target_741), OpInfo::Get_BytecodeOperands_60_0(), 0, OpInfo::Get_BytecodeOperands_54_0()), OpInfo::Get_BytecodeOperands_60_1(), 0, OpInfo::Get_BytecodeOperands_54_1()), OpInfo::Get_BytecodeOperands_60_2(), 0, OpInfo::Get_BytecodeOperands_54_2()), 0, OpInfo::Get_BytecodeOperands_54_4()), 0, OpInfo::Get_BytecodeOperands_54_5()), 0, OpInfo::Get_BytecodeOperands_54_3()), OpInfo::Get_BytecodeOperands_60_3(), 1, OpInfo::Get_BytecodeOperands_41_1()), OpInfo::Get_BytecodeOperands_60_4(), 1, OpInfo::Get_BytecodeOperands_41_2()), OpInfo::Get_BytecodeOperands_60_5(), 1, OpInfo::Get_BytecodeOperands_41_0()), OpInfo::Get_BytecodeOperands_60_6(), 2, OpInfo::Get_BytecodeOperands_45_0()), OpInfo::Get_BytecodeOperands_60_7(), 2, OpInfo::Get_BytecodeOperands_45_1()), 2, OpInfo::Get_BytecodeOperands_45_2()), OpInfo::Get_BytecodeOperands_60_8(), 3, OpInfo::Get_BytecodeOperands_47_0()), 3, OpInfo::Get_BytecodeOperands_47_1()), OpInfo::Get_BytecodeOperands_60_9(), 4, OpInfo::Get_BytecodeOperands_41_1()), OpInfo::Get_BytecodeOperands_60_10(), 4, OpInfo::Get_BytecodeOperands_41_0()), 4, OpInfo::Get_BytecodeOperands_41_2()), OpInfo::Get_BytecodeOperands_60_11(), 5, OpInfo::Get_BytecodeOperands_45_0()), OpInfo::Get_BytecodeOperands_60_12(), 5, OpInfo::Get_BytecodeOperands_45_1()), OpInfo::Get_BytecodeOperands_60_13(), 5, OpInfo::Get_BytecodeOperands_45_2()), OpInfo::Get_BytecodeOperands_60_14(), 6, OpInfo::Get_BytecodeOperands_45_0()), OpInfo::Get_BytecodeOperands_60_15(), 6, OpInfo::Get_BytecodeOperands_45_1()), OpInfo::Get_BytecodeOperands_60_16(), 6, OpInfo::Get_BytecodeOperands_45_2()), OpInfo::Get_BytecodeOperands_60_17(), 7, OpInfo::Get_BytecodeOperands_46_0()), OpInfo::Get_BytecodeOperands_60_18(), 7, OpInfo::Get_BytecodeOperands_46_1()), 7, OpInfo::Get_BytecodeOperands_46_2()), OpInfo::Get_BytecodeOperands_60_19());
    }
}

pub const BytecodePeepholeSequences_DefineStandardSequences_Target_586: Bytecode = bytecode::kSkipUntilBitInTable;

pub const BytecodePeepholeSequences_DefineStandardSequences_Target_603: Bytecode = bytecode::kSkipUntilCharAnd;

pub const BytecodePeepholeSequences_DefineStandardSequences_Target_626: Bytecode = bytecode::kSkipUntilChar;

pub const BytecodePeepholeSequences_DefineStandardSequences_Target_643: Bytecode = bytecode::kSkipUntilCharOrChar;

pub const BytecodePeepholeSequences_DefineStandardSequences_Target_665: Bytecode =
    bytecode::kSkipUntilGtOrNotBitInTable;

pub const BytecodePeepholeSequences_DefineStandardSequences_Target_697: Bytecode = bytecode::kSkipUntilOneOfMasked;

pub const BytecodePeepholeSequences_DefineStandardSequences_kOffsetOfBc0SkipUntilBitInTable: i32 = 0;

pub const BytecodePeepholeSequences_DefineStandardSequences_kOffsetOfBc1Load4CurrentChars: i32 = 0x24;

pub const BytecodePeepholeSequences_DefineStandardSequences_kOffsetOfBc3AdvanceCpAndGoto: i32 = 0x40;

pub const BytecodePeepholeSequences_DefineStandardSequences_Target_741: Bytecode = bytecode::kSkipUntilOneOfMasked3;

pub const BytecodePeepholeSequences_DefineStandardSequences_kOffsetOfBc4Load4CurrentChars: i32 = 0x48;

impl BytecodePeephole {
    pub unsafe fn OptimizeBytecode(
        zone: *mut Zone,
        src_writer: *const BytecodeWriter,
        dst_writer: *mut BytecodeWriter,
    ) -> bool {
        let mut p = rt::room!(Self);
        Self::ctor(&raw mut p, zone, src_writer, dst_writer);
        let _p = rt::guard(&raw mut p);
        let bytecode = ZoneVector_u8::data_const(BytecodeWriter::buffer_const(src_writer));
        // TODO(375937549): Convert length to uint32_t.
        let length = BytecodeWriter::length(src_writer) as i32;
        let mut old_pc: i32 = 0;
        let mut did_optimize: bool = false;
        while old_pc < length {
            let replaced_len = Self::TryOptimizeSequence(&raw mut p, bytecode, length, old_pc);
            if replaced_len > 0 {
                old_pc = old_pc.wrapping_add(replaced_len);
                did_optimize = true;
            } else {
                let bc_len = Bytecodes::Size(*bytecode.offset(old_pc as isize)) as i32;
                old_pc = old_pc.wrapping_add(bc_len);
            }
        }
        if did_optimize {
            // If we optimized anything, we must flush the remaining unoptimized bytes.
            // If we didn't optimize anything, we leave the dst_writer empty and the
            // caller will continue using src_writer (effectively a no-op pass).
            if old_pc > p.next_src_pc_to_emit_ {
                BytecodeWriter::EmitRawBytecodeStream_BytecodeWriter_ptr(
                    dst_writer,
                    src_writer,
                    p.next_src_pc_to_emit_,
                    old_pc.wrapping_sub(p.next_src_pc_to_emit_),
                );
            }
            Self::FixJumps(&raw mut p);
        }
        did_optimize
    }
}

pub static GetStandardSequences_object: rt::Global<LeakyObject_BytecodePeepholeSequences> = rt::Global::zeroed();

pub static GetStandardSequences_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetStandardSequences() -> *mut BytecodePeepholeSequences {
    if GetStandardSequences_object_guard.begin() {
        LeakyObject_BytecodePeepholeSequences::ctor(GetStandardSequences_object.p());
        GetStandardSequences_object_guard.end();
    }
    LeakyObject_BytecodePeepholeSequences::get(GetStandardSequences_object.p())
}

impl BytecodePeephole {
    pub unsafe fn TryOptimizeSequence(
        this: *mut Self,
        bytecode: *const u8,
        bytecode_length: i32,
        start_pc: i32,
    ) -> i32 {
        let mut seq_node = BytecodePeepholeSequences::sequences(GetStandardSequences());
        let mut valid_seq_end: *const BytecodeSequenceNode = std::ptr::null::<BytecodeSequenceNode>();
        let mut current_pc = start_pc;
        // Check for the longest valid sequence matching any of the pre-defined
        // sequences in the Trie data structure.
        while current_pc < bytecode_length {
            seq_node = BytecodeSequenceNode::Find(seq_node, Bytecodes::FromByte(*bytecode.offset(current_pc as isize)));
            if seq_node.is_null() {
                break;
            }
            if !BytecodeSequenceNode::CheckArguments(seq_node, bytecode, start_pc) {
                break;
            }
            if BytecodeSequenceNode::IsSequence(seq_node) {
                valid_seq_end = seq_node;
            }
            current_pc = current_pc.wrapping_add(Bytecodes::Size(*bytecode.offset(current_pc as isize)) as i32);
        }
        if !valid_seq_end.is_null() {
            Self::EmitOptimization(this, start_pc, bytecode, valid_seq_end);
            return BytecodeSequenceNode::SequenceLength(valid_seq_end);
        }
        0
    }

    pub unsafe fn EmitOptimization(
        this: *mut Self,
        start_pc: i32,
        bytecode: *const u8,
        last_node: *const BytecodeSequenceNode,
    ) {
        // Flush any sequence of bytecodes which we haven't emitted yet.
        if start_pc > (*this).next_src_pc_to_emit_ {
            BytecodeWriter::EmitRawBytecodeStream_BytecodeWriter_ptr(
                (*this).dst_writer_,
                (*this).src_writer_,
                (*this).next_src_pc_to_emit_,
                start_pc.wrapping_sub((*this).next_src_pc_to_emit_),
            );
        }
        let sequence_length = BytecodeSequenceNode::SequenceLength(last_node);
        (*this).next_src_pc_to_emit_ = start_pc.wrapping_add(sequence_length);
        // Update usage counts for all jumps originating in the sequence we are about
        // to replace. Counts for the target locations are decremented here. Emitting
        // kJumpTarget below will again increment for newly emitted destinations.
        let mut edge_it = map_i32_i32_less_i32_9142::lower_bound_const(
            BytecodeWriter::jump_edges_const((*this).src_writer_) as *const map_i32_i32_less_i32_9142,
            &raw const start_pc,
        );
        while op_ne___map_const_iterator_7d36_ref(
            edge_it,
            map_i32_i32_less_i32_9142::end_const(
                BytecodeWriter::jump_edges_const((*this).src_writer_) as *const map_i32_i32_less_i32_9142
            ),
        ) && (*__map_const_iterator_7d36::op_arrow(&raw const edge_it)).first
            < start_pc.wrapping_add(sequence_length)
        {
            let target = (*__map_const_iterator_7d36::op_arrow(&raw const edge_it)).second;
            let count_it = map_i32_i32_less_i32_9142::find(&raw mut (*this).jump_usage_counts_.base, &raw const target);
            let p_1 = &raw mut (*__map_iterator_8192::op_arrow(&raw const count_it)).second;
            *p_1 = (*p_1).wrapping_sub(1);
            __map_const_iterator_7d36::op_post_inc(&raw mut edge_it, 0);
        }
        let optimized_start_pc = Self::pc(this);
        // List of offsets in the optimized sequence that need to be patched to the
        // offset value right after the optimized sequence.
        let mut after_sequence_offsets = rt::room!(ZoneLinkedList_u32);
        ZoneLinkedList_u32::ctor(&raw mut after_sequence_offsets, Self::zone(this));
        let _after_sequence_offsets = rt::guard(&raw mut after_sequence_offsets);
        let bc = BytecodeSequenceNode::OptimizedBytecode(last_node);
        BytecodeWriter::EmitBytecode((*this).dst_writer_, bc);
        let mut arg_idx: usize = 0;
        while arg_idx < BytecodeSequenceNode::ArgumentSize(last_node) {
            let arg_map = BytecodeSequenceNode::ArgumentMapping(last_node, arg_idx);
            if arg_map.type_() == bytecode_argument_mapping_type::kDefault {
                if arg_map.new_operand_type() == bytecode_operand_type::kJumpTarget {
                    let target =
                        GetArgumentValue(bytecode, start_pc.wrapping_add(arg_map.base.offset()), arg_map.base.length());
                    let p_2 = map_i32_i32_less_i32_9142::op_index(
                        &raw mut (*this).jump_usage_counts_.base,
                        &raw const target,
                    );
                    *p_2 = (*p_2).wrapping_add(1);
                }
                Self::EmitArgument(this, start_pc, bytecode, arg_map);
            } else {
                list_u32_ZoneAllocator_u32::push_back(
                    &raw mut after_sequence_offsets.base,
                    &mut (optimized_start_pc.wrapping_add(arg_map.new_offset()) as u32),
                );
                // Reserve space to overwrite later with the pc after this sequence.
                BytecodeWriter::Emit_u32((*this).dst_writer_, 0, arg_map.new_offset());
            }
            arg_idx = arg_idx.wrapping_add(1);
        }
        // Final alignment.
        BytecodeWriter::Finalize((*this).dst_writer_, bc);
        let mut fixup_length: i32 = (Bytecodes::Size_Bytecode(bc) as i32).wrapping_sub(sequence_length);
        // Check if there are any jumps inside the old sequence.
        // If so we have to keep the bytecodes that are jumped to around.
        let mut jump_destination_candidate =
            map_i32_i32_less_i32_9142::upper_bound(&raw mut (*this).jump_usage_counts_.base, &raw const start_pc);
        let mut jump_candidate_destination =
            (*__map_iterator_8192::op_arrow(&raw const jump_destination_candidate)).first;
        let mut jump_candidate_count = (*__map_iterator_8192::op_arrow(&raw const jump_destination_candidate)).second;
        // Jump destinations only jumped to from inside the sequence will be ignored.
        while op_ne___map_iterator_8192_ref(
            jump_destination_candidate,
            map_i32_i32_less_i32_9142::end(&raw mut (*this).jump_usage_counts_.base),
        ) && jump_candidate_count == 0
        {
            __map_iterator_8192::op_inc(&raw mut jump_destination_candidate);
            jump_candidate_destination = (*__map_iterator_8192::op_arrow(&raw const jump_destination_candidate)).first;
            jump_candidate_count = (*__map_iterator_8192::op_arrow(&raw const jump_destination_candidate)).second;
        }
        let mut preserve_from: i32 = start_pc.wrapping_add(sequence_length);
        if op_ne___map_iterator_8192_ref(
            jump_destination_candidate,
            map_i32_i32_less_i32_9142::end(&raw mut (*this).jump_usage_counts_.base),
        ) && jump_candidate_destination < start_pc.wrapping_add(sequence_length)
        {
            preserve_from = jump_candidate_destination;
            // Check if any jump in the sequence we are preserving has a jump
            // destination inside the optimized sequence before the current position we
            // want to preserve. If so we have to preserve all bytecodes starting at
            // this jump destination.
            let mut jump_iter = map_i32_i32_less_i32_9142::lower_bound_const(
                BytecodeWriter::jump_edges_const((*this).src_writer_) as *const map_i32_i32_less_i32_9142,
                &raw const preserve_from,
            );
            while op_ne___map_const_iterator_7d36_ref(
                jump_iter,
                map_i32_i32_less_i32_9142::end_const(
                    BytecodeWriter::jump_edges_const((*this).src_writer_) as *const map_i32_i32_less_i32_9142
                ),
            ) && (*__map_const_iterator_7d36::op_arrow(&raw const jump_iter)).first
                < start_pc.wrapping_add(sequence_length)
            {
                let jump_destination = (*__map_const_iterator_7d36::op_arrow(&raw const jump_iter)).second;
                if jump_destination > start_pc && jump_destination < preserve_from {
                    preserve_from = jump_destination;
                }
                __map_const_iterator_7d36::op_inc(&raw mut jump_iter);
            }
            // We preserve everything to the end of the sequence. This is conservative
            // since it would be enough to preserve all bytecodes up to an unconditional
            // jump.
            let preserve_length: i32 = start_pc.wrapping_add(sequence_length).wrapping_sub(preserve_from);
            fixup_length = fixup_length.wrapping_add(preserve_length);
            // All jump targets after the start of the optimized sequence need to be
            // fixed relative to the length of the optimized sequence including
            // bytecodes we preserved.
            Self::AddJumpDestinationFixup(this, fixup_length, start_pc.wrapping_add(1));
            // Jumps to the sequence we preserved need absolute fixup as they could
            // occur before or after the sequence.
            Self::SetJumpDestinationFixup(this, Self::pc(this).wrapping_sub(preserve_from), preserve_from);
            BytecodeWriter::EmitRawBytecodeStream_BytecodeWriter_ptr(
                (*this).dst_writer_,
                (*this).src_writer_,
                preserve_from,
                preserve_length,
            );
        } else {
            Self::AddJumpDestinationFixup(this, fixup_length, start_pc.wrapping_add(1));
        }
        let mut begin_1 = list_u32_ZoneAllocator_u32::begin(&raw mut after_sequence_offsets.base);
        let end_1 = list_u32_ZoneAllocator_u32::end(&raw mut after_sequence_offsets.base);
        while op_ne___list_iterator_u32_void_ptr_ref(begin_1, end_1) {
            let mut offset = *begin_1.op_deref();
            BytecodeWriter::OverwriteValue_u32((*this).dst_writer_, Self::pc(this) as u32, offset as i32);
            // Register the offset in jump_edges_ so that subsequent peephole passes
            // adjust it when bytecodes shift.
            map_i32_i32_less_i32_9142::emplace_u32_ref_i32(
                BytecodeWriter::jump_edges((*this).dst_writer_) as *mut map_i32_i32_less_i32_9142,
                &raw mut offset,
                &mut start_pc.wrapping_add(sequence_length),
            );
            __list_iterator_u32_void_ptr::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn AddJumpDestinationFixup(this: *mut Self, fixup: i32, pos: i32) {
        let mut previous_fixup =
            map_i32_i32_less_i32_9142::lower_bound(&raw mut (*this).jump_destination_fixups_.base, &raw const pos);
        let previous_fixup_value =
            (*__map_iterator_8192::op_arrow(__map_iterator_8192::op_dec(&raw mut previous_fixup))).second;
        *map_i32_i32_less_i32_9142::op_index(&raw mut (*this).jump_destination_fixups_.base, &raw const pos) =
            previous_fixup_value.wrapping_add(fixup);
    }

    pub unsafe fn SetJumpDestinationFixup(this: *mut Self, mut fixup: i32, mut pos: i32) {
        let mut previous_fixup =
            map_i32_i32_less_i32_9142::lower_bound(&raw mut (*this).jump_destination_fixups_.base, &raw const pos);
        let mut previous_fixup_value =
            (*__map_iterator_8192::op_arrow(__map_iterator_8192::op_dec(&raw mut previous_fixup))).second;
        map_i32_i32_less_i32_9142::__Cr_emplace_i32_ref_i32_ref_i32_ref_i32_ref_1185_05874(
            &raw mut (*this).jump_destination_fixups_.base,
            &raw mut pos,
            &raw mut fixup,
        );
        map_i32_i32_less_i32_9142::emplace_i32_i32_ref(
            &raw mut (*this).jump_destination_fixups_.base,
            &mut pos.wrapping_add(1),
            &raw mut previous_fixup_value,
        );
    }

    pub unsafe fn FixJumps(this: *mut Self) {
        let range_1: *mut ZoneMap_i32_i32 = BytecodeWriter::jump_edges((*this).dst_writer_);
        let mut begin_1 = map_i32_i32_less_i32_9142::begin(range_1 as *mut map_i32_i32_less_i32_9142);
        let end_1 = map_i32_i32_less_i32_9142::end(range_1 as *mut map_i32_i32_less_i32_9142);
        while op_ne___map_iterator_8192_ref(begin_1, end_1) {
            let jump_edge = *__map_iterator_8192::op_deref(&raw const begin_1);
            let jump_source = jump_edge.first;
            let jump_destination = jump_edge.second;
            let fixed_jump_destination: i32 = jump_destination.wrapping_add(
                (*__map_iterator_8192::op_arrow(__map_iterator_8192::op_dec(
                    &mut map_i32_i32_less_i32_9142::upper_bound(
                        &raw mut (*this).jump_destination_fixups_.base,
                        &raw const jump_destination,
                    ),
                )))
                .second,
            );
            if jump_destination != fixed_jump_destination {
                BytecodeWriter::PatchJump((*this).dst_writer_, fixed_jump_destination, jump_source);
            }
            __map_iterator_8192::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn EmitArgument(this: *mut Self, start_pc: i32, bytecode: *const u8, arg: BytecodeArgumentMapping) {
        let type_: BytecodeOperandType = arg.new_operand_type();
        match type_ {
            bytecode_operand_type::kInt16 => {
                let value =
                    GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length()) as i16;
                BytecodeWriter::EmitOperand_0_i16((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kInt32 => {
                let value = GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length());
                BytecodeWriter::EmitOperand_1_i32((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kUint32 => {
                let value =
                    GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length()) as u32;
                BytecodeWriter::EmitOperand_2_u32((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kChar => {
                let value =
                    GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length()) as u16;
                BytecodeWriter::EmitOperand_3_u16((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kJumpTarget => {
                let value =
                    GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length()) as u32;
                BytecodeWriter::EmitOperand_4_u32((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kOffset => {
                let value =
                    GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length()) as i16;
                BytecodeWriter::EmitOperand_5_i16((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kBoundsCheckOffset => {
                let value = GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length());
                BytecodeWriter::EmitOperand_6_i32((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kRegister => {
                let value =
                    GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length()) as u16;
                BytecodeWriter::EmitOperand_7_u16((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kStackCheckFlag => {
                let value = GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length())
                    as RegExpMacroAssembler_StackCheckFlag;
                BytecodeWriter::EmitOperand_8_StackCheckFlag((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kStandardCharacterSet => {
                let value = GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length())
                    as StandardCharacterSet;
                BytecodeWriter::EmitOperand_9_StandardCharacterSet((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kBitTable => {
                BytecodeWriter::EmitOperand_10_const_u8_ptr(
                    (*this).dst_writer_,
                    bytecode.offset(start_pc as isize).offset(arg.base.offset() as isize),
                    arg.new_offset(),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn pc(this: *const Self) -> i32 { BytecodeWriter::pc((*this).dst_writer_) }

    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }
}

impl BytecodePeepholeOptimization {
    // static
    pub unsafe fn OptimizeBytecode(
        isolate: *mut Isolate,
        mut zone: *mut Zone,
        re_data: DirectHandle_RegExpData,
        src_writer: *mut BytecodeWriter,
    ) -> DirectHandle_TrustedByteArray {
        let mut dst_writer = rt::room!(BytecodeWriter);
        BytecodeWriter::ctor(&raw mut dst_writer, zone);
        let _dst_writer = rt::guard(&raw mut dst_writer);
        // Preserve the original bytecode for tracing if needed.
        let mut original_bytecode = optional_ZoneVector_u8::new();
        let _original_bytecode = rt::guard(&raw mut original_bytecode);
        if FlagValues::trace_regexp_peephole_optimization.to_bool() {
            let src_buffer: *const ZoneVector_u8 = BytecodeWriter::buffer(src_writer);
            let begin = ZoneVector_u8::begin(src_buffer);
            optional_ZoneVector_u8::emplace_u8_ptr_ref_c4e3(
                &raw mut original_bytecode,
                &raw const begin,
                &mut begin.offset(BytecodeWriter::length(src_writer) as isize),
                &raw mut zone,
            );
        }
        let did_optimize = BytecodePeephole::OptimizeBytecode(zone, src_writer, &raw mut dst_writer);
        // The result is in dst_writer iff a peephole rule fired; otherwise the
        // unchanged input bytecode is still in src_writer.
        let result: *mut BytecodeWriter = if did_optimize { &raw mut dst_writer } else { src_writer };
        let optimized_bytecode = ZoneVector_u8::data(BytecodeWriter::buffer(result)) as *const u8;
        let optimized_length = BytecodeWriter::length(result);
        let array = DirectHandle_TrustedByteArray::new_TrustedByteArray(FactoryBase_Factory::NewTrustedByteArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            optimized_length,
            allocation_type::kTrusted,
        ));
        MemCopy(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                array.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            ) as *mut rt::c_void,
            optimized_bytecode as *const rt::c_void,
            optimized_length as usize,
        );
        if did_optimize && FlagValues::trace_regexp_peephole_optimization.to_bool() {
            let mut pattern_cstring = String_::ToCString(
                RegExpData::escaped_source(re_data.op_arrow().op_arrow().op_arrow()).op_arrow(),
                std::ptr::null_mut::<usize>(),
            );
            let _pattern_cstring = rt::guard(&raw mut pattern_cstring);
            PrintF(c"Original Bytecode:\n".as_ptr(), rt::va!());
            RegExpBytecodeDisassemble(
                ZoneVector_u8::data(optional_ZoneVector_u8::op_arrow(&raw mut original_bytecode)),
                ZoneVector_u8::size(optional_ZoneVector_u8::op_arrow(&raw mut original_bytecode)) as u32,
                pattern_cstring.get(),
            );
            PrintF(c"Optimized Bytecode:\n".as_ptr(), rt::va!());
            RegExpBytecodeDisassemble(
                PrimitiveArrayBase_TrustedByteArray_4388::begin(
                    array.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
                ),
                optimized_length,
                pattern_cstring.get(),
            );
        }
        array
    }
}

// Peephole optimization for regexp interpreter bytecode.
// Pre-defined bytecode sequences occuring in the bytecode generated by the
// BytecodeGenerator can be optimized into a single bytecode.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodePeepholeOptimization {
    pub _empty: u8,
}
