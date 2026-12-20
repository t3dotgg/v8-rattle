// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-bytecode-peephole.cc, src/regexp/regexp-bytecode-peephole.h

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::unique_ptr::unique_ptr_BytecodeSequenceNode;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_ZoneVector_u8};
use crate::lib::__tree::{__tree_const_iterator_5da7, __tree_iterator_730f, __tree_node___value_type_i32_i32_void_ptr};
use crate::lib::__vector::vector::{vector_BytecodeArgument, vector_BytecodeArgumentCheck, vector_BytecodeArgumentMapping};
use crate::lib::list::{__Cr_op_ne_T_T_62e59, __list_iterator, list_u32_ZoneAllocator_u32};
use crate::lib::map::{
    __Cr_op_ne_T_T_02a41, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator, map_i32_i32_less_i32_9142,
};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, unordered_map_Bytecode_ba85};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, kSystemPointerSize};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_BytecodeSequenceNode_0;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase_TrustedByteArray_4388, TrustedByteArray};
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
use crate::src::zone::zone_containers::{ZoneLinkedList, ZoneVector, internal_ZoneMap_10317};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArgument {
    /// TODO(jgruber): This should store {offset,type} as well.
    /// TODO(jgruber): Consider changing offset_ to be relative to the current
    /// bytecode instead of the start of the bytecode sequence that is being
    /// optimized. It is confusing that src/dst offsets have different semantics.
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

/// Describes a bytecode operand for use in a peephole sequence.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpInfo {
    pub offset: u16,
    pub type_: BytecodeOperandType,
}

impl OpInfo {
    #[inline]
    pub unsafe fn size(self) -> i32 { Bytecodes::Size_BytecodeOperandType(self.type_) as i32 }

    /// Usage:
    ///   OpInfo::Get<BytecodeOperands<BYTECODE>,
    ///   BytecodeOperands<BYTECODE>::Operand::OPERAND>()
    #[inline]
    pub unsafe fn Get<const N: i32, const M: u8>() -> Self { Self { offset: N as u16, type_: M } }
}

pub const local_OpInfo_Get_kOffset_58_ae04b: i32 = 12;

pub const local_OpInfo_Get_kOffset_58_5f649: i32 = 16;

pub const local_OpInfo_Get_kOffset_58_f8384: i32 = 20;

pub const local_OpInfo_Get_kOffset_58_4a4b9: i32 = 24;

pub const local_OpInfo_Get_kOffset_58_c8fa2: i32 = 28;

pub const local_OpInfo_Get_kOffset_58_c7c40: i32 = 2;

pub const local_OpInfo_Get_kOffset_58_77780: i32 = 32;

pub const local_OpInfo_Get_kOffset_58_c69c9: i32 = 36;

pub const local_OpInfo_Get_kOffset_58_1c864: i32 = 40;

pub const local_OpInfo_Get_kOffset_58_2d8e1: i32 = 44;

pub const OpInfo_Get_BytecodeOperands_60_9_kOffset: i32 = 48;

pub const local_OpInfo_Get_kOffset_58_242fa: i32 = 4;

pub const OpInfo_Get_BytecodeOperands_60_10_kOffset: i32 = 52;

pub const OpInfo_Get_BytecodeOperands_60_11_kOffset: i32 = 56;

pub const OpInfo_Get_BytecodeOperands_60_12_kOffset: i32 = 60;

pub const OpInfo_Get_BytecodeOperands_60_13_kOffset: i32 = 64;

pub const OpInfo_Get_BytecodeOperands_60_14_kOffset: i32 = 68;

pub const local_OpInfo_Get_kOffset_58_f10f6: i32 = 6;

pub const OpInfo_Get_BytecodeOperands_60_15_kOffset: i32 = 72;

pub const OpInfo_Get_BytecodeOperands_60_16_kOffset: i32 = 76;

pub const OpInfo_Get_BytecodeOperands_60_17_kOffset: i32 = 80;

pub const OpInfo_Get_BytecodeOperands_60_18_kOffset: i32 = 84;

pub const OpInfo_Get_BytecodeOperands_60_19_kOffset: i32 = 88;

pub const local_OpInfo_Get_kOffset_58_3ce9e: i32 = 8;

pub const local_OpInfo_Get_kType_59_9f0cc: BytecodeOperandType = bytecode_operand_type::kBitTable;

pub const local_OpInfo_Get_kType_59_e8a31: BytecodeOperandType = bytecode_operand_type::kBoundsCheckOffset;

pub const local_OpInfo_Get_kType_59_2ee74: BytecodeOperandType = bytecode_operand_type::kChar;

pub const local_OpInfo_Get_kType_59_10732: BytecodeOperandType = bytecode_operand_type::kJumpTarget;

pub const local_OpInfo_Get_kType_59_bccbe: BytecodeOperandType = bytecode_operand_type::kOffset;

pub const local_OpInfo_Get_kType_59_22032: BytecodeOperandType = bytecode_operand_type::kUint32;

const _: () = assert!(size_of::<OpInfo>() <= kSystemPointerSize as usize);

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

/// Trie-Node for storing bytecode sequences we want to optimize.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeSequenceNode {
    pub bytecode_: __Cr_optional_15d95<u8>,
    pub bytecode_replacement_: __Cr_optional_15d95<u8>,
    pub index_in_sequence_: i32,
    pub start_offset_: i32,
    pub parent_: *mut BytecodeSequenceNode,
    pub children_: unordered_map_Bytecode_ba85,
    pub argument_mapping_: vector_BytecodeArgumentMapping,
    pub argument_check_: vector_BytecodeArgumentCheck,
    pub argument_ignored_: vector_BytecodeArgument,
    /// True, iff the node has been fully created (including conditions). This
    /// implies that it is invalid to add further conditions.
    /// Note that it currently *is* valid to define the replacement bytecode and
    /// its arguments mappings after a node has been sealed.
    pub sealed_: bool,
}

impl BytecodeSequenceNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_BytecodeArgument::__Cr_dtor_6810b(&raw mut (*this).argument_ignored_);
        vector_BytecodeArgumentCheck::__Cr_dtor_6810b(&raw mut (*this).argument_check_);
        vector_BytecodeArgumentMapping::__Cr_dtor_6810b(&raw mut (*this).argument_mapping_);
        unordered_map_Bytecode_ba85::__Cr_dtor_da1fb(&raw mut (*this).children_);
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
    /// TODO(jgruber): We should also replace all of these raw offsets with
    /// OpInfo. That should allow us to not expose the "raw" Emit publicly in the
    /// Writer.
    /// Number of times a jump destination is used within the bytecode.
    /// Key: Jump destination (offset in old bytecode).
    /// Value: Number of times jump destination is used.
    pub jump_usage_counts_: internal_ZoneMap_10317<i32, i32>,
    /// Maps offsets in old bytecode to fixups of destinations (delta to new
    /// bytecode).
    /// Key: Offset in old bytecode from where the fixup is valid.
    /// Value: Delta to map jump destinations from old bytecode to new bytecode in
    /// bytes.
    pub jump_destination_fixups_: internal_ZoneMap_10317<i32, i32>,
    pub zone_: *mut Zone,
    /// Points at the first pc in src_writer that has not yet been emitted. Used
    /// for batch copying unchanged regions of the incoming bytecodes.
    pub next_src_pc_to_emit_: i32,
}

impl rt::Destroy for BytecodePeephole {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodePeephole) { BytecodePeephole::dtor(this) }
}

impl BytecodePeephole {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_ZoneMap_10317::<i32, i32>::dtor(&raw mut (*this).jump_destination_fixups_);
        internal_ZoneMap_10317::<i32, i32>::dtor(&raw mut (*this).jump_usage_counts_);
    }
}

pub unsafe fn GetValue<T: Copy>(buffer: *const u8, pos: i32) -> T { *(buffer.offset(pos as isize) as *const T) }

pub unsafe fn GetValue_u8(buffer: *const u8, pos: i32) -> u8 { *buffer.offset(pos as isize) }

pub unsafe fn GetArgumentValue(bytecode: *const u8, offset: i32, length: i32) -> i32 {
    match length {
        1 => GetValue_u8(bytecode, offset) as i32,
        2 => GetValue::<i16>(bytecode, offset) as i32,
        4 => GetValue::<i32>(bytecode, offset),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

impl BytecodeSequenceNode {
    pub unsafe fn ctor(this: *mut Self, bytecode: __Cr_optional_15d95<u8>) {
        (*this).bytecode_ = bytecode;
        (*this).bytecode_replacement_ = __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt);
        (*this).index_in_sequence_ = 0;
        (*this).start_offset_ = 0;
        (*this).parent_ = std::ptr::null_mut::<Self>();
        (*this).children_ = unordered_map_Bytecode_ba85::new();
        (*this).argument_mapping_ = vector_BytecodeArgumentMapping::new();
        (*this).argument_check_ = vector_BytecodeArgumentCheck::new();
        (*this).argument_ignored_ = vector_BytecodeArgument::new();
        (*this).sealed_ = false;
    }

    /// Adds a new node as child of the current node if it isn't a child already.
    pub unsafe fn FollowedBy(this: *mut Self, bytecode: Bytecode) -> *mut Self {
        (*this).sealed_ = true;
        if __Cr_op_eq_T_T_95895::<Bytecode, unique_ptr_BytecodeSequenceNode>(
            unordered_map_Bytecode_ba85::find_Bytecode_ref(&raw mut (*this).children_, &raw const bytecode),
            unordered_map_Bytecode_ba85::end(&raw mut (*this).children_),
        ) {
            let mut new_node =
                make_unique_BytecodeSequenceNode_0(__Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(bytecode));
            let _new_node = rt::guard(&raw mut new_node);
            // If node is not the first in the sequence, set offsets and parent.
            if (*this).bytecode_.base.base.base.base.base.__Cr_has_value_const_bef97() {
                (*new_node.op_arrow()).start_offset_ = (*this).start_offset_.wrapping_add(Bytecodes::Size_Bytecode(
                    *__Cr_optional_15d95::<u8>::__Cr_value_f7c19(&raw mut (*this).bytecode_),
                ) as i32);
                (*new_node.op_arrow()).index_in_sequence_ = (*this).index_in_sequence_.wrapping_add(1);
                (*new_node.op_arrow()).parent_ = this;
            }
            unique_ptr_BytecodeSequenceNode::op_assign_unique_ptr_BytecodeSequenceNode_ref(
                unordered_map_Bytecode_ba85::op_index_Bytecode_ref(&raw mut (*this).children_, &raw const bytecode),
                &raw mut new_node,
            );
        }
        let node =
            (*unordered_map_Bytecode_ba85::op_index_Bytecode_ref(&raw mut (*this).children_, &raw const bytecode))
                .get();
        // If this fails, the node was previously created as part of another
        // sequence. We can reuse it, but only if there are no condition for both the
        // previous and the current use.
        // TODO(jgruber): We could also reuse the node if non-empty previous and
        // current conditions are identical, but that's harder to check.
        // TODO(jgruber): Ideally conditions would become part of the tree (ie nodes
        // with different conditions are siblings), but this changes runtime behavior
        // of the peephole scanning algorithm to DFS. Sequence creation would also
        // need to handle deduplication. All possible, but not trivial.
        node
    }

    /// Marks the end of a sequence and sets optimized bytecode to replace all
    /// bytecodes of the sequence with.
    pub unsafe fn ReplaceWith(this: *mut Self, bytecode: Bytecode) -> *mut Self {
        (*this).bytecode_replacement_ = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(bytecode);
        this
    }

    /// Maps arguments of bytecodes in the sequence to the optimized bytecode.
    /// Order of invocation determines order of arguments in the optimized
    /// bytecode.
    /// Invoking this method is only allowed on nodes that mark the end of a valid
    /// sequence (i.e. after ReplaceWith()).
    /// to_op_info: Operand info of the argument in the optimized bytecode.
    /// from_bytecode_sequence_index: Zero-based index of the referred bytecode
    /// within the sequence (e.g. the bytecode passed to CreateSequence() has
    /// index 0).
    /// from_op_info: Operand info of the argument in the referred bytecode.
    pub unsafe fn MapArgument(
        this: *mut Self,
        to_op_info: OpInfo,
        from_bytecode_sequence_index: i32,
        from_op_info: OpInfo,
    ) -> *mut Self {
        let src_offset = from_op_info.offset as i32;
        let src_size = from_op_info.size();
        let ref_node = Self::GetNodeByIndexInSequence(this, from_bytecode_sequence_index);
        let offset_from_start_of_sequence = (*ref_node).start_offset_.wrapping_add(src_offset);
        vector_BytecodeArgumentMapping::__Cr_push_back_T_780bf(
            &raw mut (*this).argument_mapping_,
            BytecodeArgumentMapping::new_i32(offset_from_start_of_sequence, src_size, to_op_info),
        );
        this
    }

    /// Emits the offset after the whole sequence.
    /// This should be used for every sequence that doesn't end in an unconditional
    /// jump. The offset isn't statically known, as bytecodes might be preserved
    /// after the sequence if they were jump targets from bytecodes outside the
    /// sequence. The emitted offset is after these potentially preserved
    /// bytecodes.
    pub unsafe fn EmitOffsetAfterSequence(this: *mut Self, op_info: OpInfo) -> *mut Self {
        vector_BytecodeArgumentMapping::__Cr_push_back_T_780bf(
            &raw mut (*this).argument_mapping_,
            BytecodeArgumentMapping::new(bytecode_argument_mapping_type::kOffsetAfterSequence, op_info),
        );
        this
    }

    /// Adds a check to the sequence node making it only a valid sequence when the
    /// argument of the current bytecode at the specified offset matches the offset
    /// to check against.
    /// op_info: Operand info of the argument to check.
    /// check_byte_offset: Zero-based offset relative to the beginning of the
    /// sequence that needs to match the value given by argument_offset. (e.g.
    /// check_byte_offset 0 matches the address of the first bytecode in the
    /// sequence).
    pub unsafe fn IfArgumentEqualsOffset(this: *mut Self, op_info: OpInfo, check_byte_offset: i32) -> *mut Self {
        let size = op_info.size();
        let offset = op_info.offset as i32;
        let offset_from_start_of_sequence = (*this).start_offset_.wrapping_add(offset);
        vector_BytecodeArgumentCheck::__Cr_push_back_T_6da8b(
            &raw mut (*this).argument_check_,
            &mut BytecodeArgumentCheck::new(offset_from_start_of_sequence, size, check_byte_offset),
        );
        this
    }

    /// Adds a check to the sequence node making it only a valid sequence when the
    /// argument of the current bytecode at the specified offset matches the
    /// argument of another bytecode in the sequence.
    /// This is similar to IfArgumentEqualsOffset, except that this method matches
    /// the values of both arguments.
    pub unsafe fn IfArgumentEqualsValueAtOffset(
        this: *mut Self,
        this_op_info: OpInfo,
        other_bytecode_index_in_sequence: i32,
        other_op_info: OpInfo,
    ) -> *mut Self {
        let size_1 = this_op_info.size();
        let size_2 = other_op_info.size();
        let ref_node = Self::GetNodeByIndexInSequence(this, other_bytecode_index_in_sequence);
        let offset_from_start_of_sequence = (*this).start_offset_.wrapping_add(this_op_info.offset as i32);
        let other_offset_from_start_of_sequence = (*ref_node).start_offset_.wrapping_add(other_op_info.offset as i32);
        vector_BytecodeArgumentCheck::__Cr_push_back_T_6da8b(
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

    /// Marks an argument as unused.
    /// All arguments that are not mapped explicitly have to be marked as unused.
    /// bytecode_index_in_sequence: Zero-based index of the referred bytecode
    /// within the sequence (e.g. the bytecode passed to CreateSequence() has
    /// index 0).
    /// op_info: Operand info of the argument to ignore.
    pub unsafe fn IgnoreArgument(this: *mut Self, bytecode_index_in_sequence: i32, op_info: OpInfo) -> *mut Self {
        let size = op_info.size();
        let offset = op_info.offset as i32;
        let ref_node = Self::GetNodeByIndexInSequence(this, bytecode_index_in_sequence);
        let offset_from_start_of_sequence = (*ref_node).start_offset_.wrapping_add(offset);
        vector_BytecodeArgument::__Cr_push_back_T_780bf(
            &raw mut (*this).argument_ignored_,
            BytecodeArgument::new(offset_from_start_of_sequence, size),
        );
        this
    }

    /// Checks if the current node is valid for the sequence. I.e. all conditions
    /// set by IfArgumentEqualsOffset and IfArgumentEquals are fulfilled by this
    /// node for the actual bytecode sequence.
    pub unsafe fn CheckArguments(this: *const Self, bytecode: *const u8, pc: i32) -> bool {
        let mut is_valid = true;
        let mut check_iter = vector_BytecodeArgumentCheck::begin_const(&raw const (*this).argument_check_);
        while !__Cr_op_eq_T_T_1f82b::<BytecodeArgumentCheck>(
            check_iter,
            vector_BytecodeArgumentCheck::end_const(&raw const (*this).argument_check_),
        ) && is_valid
        {
            let value = GetArgumentValue(
                bytecode,
                pc.wrapping_add((*check_iter.op_arrow()).base.offset()),
                (*check_iter.op_arrow()).base.length(),
            );
            if (*check_iter.op_arrow()).type_ == BytecodeArgumentCheck::kCheckAddress {
                is_valid &= value == pc.wrapping_add((*check_iter.op_arrow()).check_offset);
            } else if (*check_iter.op_arrow()).type_ == BytecodeArgumentCheck::kCheckValue {
                let other_value = GetArgumentValue(
                    bytecode,
                    pc.wrapping_add((*check_iter.op_arrow()).check_offset),
                    (*check_iter.op_arrow()).check_length,
                );
                is_valid &= value == other_value;
            } else {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            __wrap_iter::<*const BytecodeArgumentCheck>::__Cr_op_post_inc_i32_051b7(&raw mut check_iter, 0);
        }
        is_valid
    }

    /// Returns whether this node marks the end of a valid sequence (i.e. can be
    /// replaced with an optimized bytecode).
    pub unsafe fn IsSequence(this: *const Self) -> bool {
        (*this).bytecode_replacement_.base.base.base.base.base.__Cr_has_value_const_bef97()
    }

    /// Returns the length of the sequence in bytes.
    pub unsafe fn SequenceLength(this: *const Self) -> i32 {
        (*this).start_offset_.wrapping_add(Bytecodes::Size_Bytecode(*__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(
            &raw const (*this).bytecode_,
        )) as i32)
    }

    /// Returns the optimized bytecode for the node.
    pub unsafe fn OptimizedBytecode(this: *const Self) -> Bytecode {
        *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const (*this).bytecode_replacement_)
    }

    /// Returns the child of the current node matching the given bytecode or
    /// nullptr if no such child is found.
    pub unsafe fn Find(this: *const Self, bytecode: Bytecode) -> *mut Self {
        let found =
            unordered_map_Bytecode_ba85::find_Bytecode_ref_const(&raw const (*this).children_, &raw const bytecode);
        if __Cr_op_eq_T_T_7a4cb::<Bytecode, unique_ptr_BytecodeSequenceNode>(
            found,
            unordered_map_Bytecode_ba85::end_const(&raw const (*this).children_),
        ) {
            return std::ptr::null_mut::<Self>();
        }
        (*found.op_arrow()).second.get()
    }

    /// Returns number of arguments mapped to the current node.
    /// Invoking this method is only allowed on nodes that mark the end of a valid
    /// sequence (i.e. if IsSequence())
    pub unsafe fn ArgumentSize(this: *const Self) -> usize {
        vector_BytecodeArgumentMapping::size(&raw const (*this).argument_mapping_)
    }

    /// Returns the argument-mapping of the argument at index.
    /// Invoking this method is only allowed on nodes that mark the end of a valid
    /// sequence (i.e. if IsSequence())
    pub unsafe fn ArgumentMapping(this: *const Self, index: usize) -> BytecodeArgumentMapping {
        *vector_BytecodeArgumentMapping::__Cr_at_usize_const_2bde3(&raw const (*this).argument_mapping_, index)
    }

    /// Returns a node in the sequence specified by its index within the sequence.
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
        BytecodeSequenceNode::ctor(
            &raw mut (*this).sequences_,
            __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt),
        );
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
        internal_ZoneMap_10317::<i32, i32>::ctor(&raw mut (*this).jump_usage_counts_, zone);
        internal_ZoneMap_10317::<i32, i32>::ctor(&raw mut (*this).jump_destination_fixups_, zone);
        (*this).zone_ = zone;
        (*this).next_src_pc_to_emit_ = 0;
        ZoneVector::<u8>::internal_reserve_usize_880ad(
            BytecodeWriter::buffer((*this).dst_writer_),
            BytecodeWriter::length((*this).src_writer_) as usize,
        );
        // Prepare jump usage counts.
        let range_1 = BytecodeWriter::jump_edges_const((*this).src_writer_);
        let mut begin_1 = map_i32_i32_less_i32_9142::begin_const(range_1 as *const map_i32_i32_less_i32_9142);
        let end_1 = map_i32_i32_less_i32_9142::end_const(range_1 as *const map_i32_i32_less_i32_9142);
        while __Cr_op_ne_T_T_02a41::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(begin_1, end_1) {
            let jump_edge =
                *__map_const_iterator::<__tree_const_iterator_5da7>::__Cr_op_deref_const_cfabb(&raw const begin_1);
            let jump_destination = jump_edge.second;
            let p_1 = map_i32_i32_less_i32_9142::__Cr_op_index_i32_ref_73ce8(
                &raw mut (*this).jump_usage_counts_.base,
                &raw const jump_destination,
            );
            *p_1 = (*p_1).wrapping_add(1);
            __map_const_iterator::<__tree_const_iterator_5da7>::op_inc(&raw mut begin_1);
        }
        // Sentinel fixups at beginning of bytecode (position -1) so we don't have to
        // check for end of iterator inside the fixup loop.
        // In general fixups are deltas of original offsets of jump
        // sources/destinations (in the old bytecode) to find them in the new
        // bytecode. All jump targets are fixed after the new bytecode is fully
        // emitted in the internal buffer.
        map_i32_i32_less_i32_9142::__Cr_emplace_i32_ref_T_1185_fd7fd::<i32, i32>(
            &raw mut (*this).jump_destination_fixups_.base,
            &mut -1,
            &mut 0,
        );
        // Sentinel fixups at end of (old) bytecode so we don't have to check for
        // end of iterator inside the fixup loop.
        map_i32_i32_less_i32_9142::__Cr_emplace_i32_ref_T_1185_fd7fd::<i32, i32>(
            &raw mut (*this).jump_destination_fixups_.base,
            &mut (BytecodeWriter::length((*this).src_writer_) as i32),
            &mut 0,
        );
    }
}

impl BytecodePeepholeSequences {
    pub unsafe fn DefineStandardSequences(this: *mut Self) {
        // Commonly used sequences can be found by creating regexp bytecode traces
        // (--trace-regexp-bytecodes) and using v8/tools/regexp-sequences.py.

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
                                            OpInfo::Get::<
                                                { local_OpInfo_Get_kOffset_58_242fa },
                                                { local_OpInfo_Get_kType_59_10732 },
                                            >(),
                                            0,
                                        ),
                                        BytecodePeepholeSequences_DefineStandardSequences_Target_586,
                                    ),
                                    OpInfo::Get::<
                                        { local_OpInfo_Get_kOffset_58_c7c40 },
                                        { local_OpInfo_Get_kType_59_bccbe },
                                    >(),
                                    0,
                                    OpInfo::Get::<
                                        { local_OpInfo_Get_kOffset_58_c7c40 },
                                        { local_OpInfo_Get_kType_59_bccbe },
                                    >(),
                                ),
                                OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_bccbe }>(
                                ),
                                2,
                                OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_bccbe }>(
                                ),
                            ),
                            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_9f0cc }>(),
                            1,
                            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_9f0cc }>(),
                        ),
                        OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_4a4b9 }, { local_OpInfo_Get_kType_59_e8a31 }>(),
                        0,
                        OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_e8a31 }>(),
                    ),
                    OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c8fa2 }, { local_OpInfo_Get_kType_59_10732 }>(),
                    1,
                    OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>(),
                ),
                OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_77780 }, { local_OpInfo_Get_kType_59_10732 }>(),
                0,
                OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_10732 }>(),
            ),
            2,
            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>(),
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
                                                OpInfo::Get::<
                                                    { local_OpInfo_Get_kOffset_58_242fa },
                                                    { local_OpInfo_Get_kType_59_10732 },
                                                >(),
                                                0,
                                            ),
                                            BytecodePeepholeSequences_DefineStandardSequences_Target_603,
                                        ),
                                        OpInfo::Get::<
                                            { local_OpInfo_Get_kOffset_58_c7c40 },
                                            { local_OpInfo_Get_kType_59_bccbe },
                                        >(),
                                        0,
                                        OpInfo::Get::<
                                            { local_OpInfo_Get_kOffset_58_c7c40 },
                                            { local_OpInfo_Get_kType_59_bccbe },
                                        >(),
                                    ),
                                    OpInfo::Get::<
                                        { local_OpInfo_Get_kOffset_58_242fa },
                                        { local_OpInfo_Get_kType_59_bccbe },
                                    >(),
                                    2,
                                    OpInfo::Get::<
                                        { local_OpInfo_Get_kOffset_58_c7c40 },
                                        { local_OpInfo_Get_kType_59_bccbe },
                                    >(),
                                ),
                                OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_f10f6 }, { local_OpInfo_Get_kType_59_2ee74 }>(
                                ),
                                1,
                                OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_2ee74 }>(
                                ),
                            ),
                            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_22032 }>(),
                            1,
                            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_22032 }>(),
                        ),
                        OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_ae04b }, { local_OpInfo_Get_kType_59_e8a31 }>(),
                        0,
                        OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_e8a31 }>(),
                    ),
                    OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_5f649 }, { local_OpInfo_Get_kType_59_10732 }>(),
                    1,
                    OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_10732 }>(),
                ),
                OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_f8384 }, { local_OpInfo_Get_kType_59_10732 }>(),
                0,
                OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_10732 }>(),
            ),
            2,
            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>(),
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
                                            OpInfo::Get::<
                                                { local_OpInfo_Get_kOffset_58_242fa },
                                                { local_OpInfo_Get_kType_59_10732 },
                                            >(),
                                            0,
                                        ),
                                        BytecodePeepholeSequences_DefineStandardSequences_Target_626,
                                    ),
                                    OpInfo::Get::<
                                        { local_OpInfo_Get_kOffset_58_c7c40 },
                                        { local_OpInfo_Get_kType_59_bccbe },
                                    >(),
                                    0,
                                    OpInfo::Get::<
                                        { local_OpInfo_Get_kOffset_58_c7c40 },
                                        { local_OpInfo_Get_kType_59_bccbe },
                                    >(),
                                ),
                                OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_bccbe }>(
                                ),
                                2,
                                OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_bccbe }>(
                                ),
                            ),
                            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_f10f6 }, { local_OpInfo_Get_kType_59_2ee74 }>(),
                            1,
                            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_2ee74 }>(),
                        ),
                        OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_e8a31 }>(),
                        0,
                        OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_e8a31 }>(),
                    ),
                    OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_ae04b }, { local_OpInfo_Get_kType_59_10732 }>(),
                    1,
                    OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>(),
                ),
                OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_5f649 }, { local_OpInfo_Get_kType_59_10732 }>(),
                0,
                OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_10732 }>(),
            ),
            2,
            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>(),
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
                                                            OpInfo::Get::<
                                                                { local_OpInfo_Get_kOffset_58_242fa },
                                                                { local_OpInfo_Get_kType_59_10732 },
                                                            >(
                                                            ),
                                                            1,
                                                            OpInfo::Get::<
                                                                { local_OpInfo_Get_kOffset_58_242fa },
                                                                { local_OpInfo_Get_kType_59_10732 },
                                                            >(
                                                            ),
                                                        ),
                                                        bytecode::kAdvanceCpAndGoto,
                                                    ),
                                                    OpInfo::Get::<
                                                        { local_OpInfo_Get_kOffset_58_242fa },
                                                        { local_OpInfo_Get_kType_59_10732 },
                                                    >(),
                                                    0,
                                                ),
                                                BytecodePeepholeSequences_DefineStandardSequences_Target_643,
                                            ),
                                            OpInfo::Get::<
                                                { local_OpInfo_Get_kOffset_58_c7c40 },
                                                { local_OpInfo_Get_kType_59_bccbe },
                                            >(),
                                            0,
                                            OpInfo::Get::<
                                                { local_OpInfo_Get_kOffset_58_c7c40 },
                                                { local_OpInfo_Get_kType_59_bccbe },
                                            >(),
                                        ),
                                        OpInfo::Get::<
                                            { local_OpInfo_Get_kOffset_58_242fa },
                                            { local_OpInfo_Get_kType_59_bccbe },
                                        >(),
                                        3,
                                        OpInfo::Get::<
                                            { local_OpInfo_Get_kOffset_58_c7c40 },
                                            { local_OpInfo_Get_kType_59_bccbe },
                                        >(),
                                    ),
                                    OpInfo::Get::<
                                        { local_OpInfo_Get_kOffset_58_f10f6 },
                                        { local_OpInfo_Get_kType_59_2ee74 },
                                    >(),
                                    1,
                                    OpInfo::Get::<
                                        { local_OpInfo_Get_kOffset_58_c7c40 },
                                        { local_OpInfo_Get_kType_59_2ee74 },
                                    >(),
                                ),
                                OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_2ee74 }>(
                                ),
                                2,
                                OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_2ee74 }>(
                                ),
                            ),
                            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_ae04b }, { local_OpInfo_Get_kType_59_e8a31 }>(),
                            0,
                            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_e8a31 }>(),
                        ),
                        OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_5f649 }, { local_OpInfo_Get_kType_59_10732 }>(),
                        1,
                        OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>(),
                    ),
                    OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_f8384 }, { local_OpInfo_Get_kType_59_10732 }>(),
                    0,
                    OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_10732 }>(),
                ),
                2,
                OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>(),
            ),
            3,
            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>(),
        );
        // Sequence is only valid if the jump target of kCheckCharacterGT is the
        // first bytecode AFTER the whole sequence.
        // Sequence is only valid if the jump target of kCheckBitInTable is
        // the kAdvanceCpAndGoto bytecode at the end of the sequence.
        // Sequence is only valid if the jump target of kGoTo is the same as the
        // jump target of kCheckCharacterGT (i.e. both jump to the first
        // bytecode AFTER the whole sequence.
        BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::ReplaceWith(BytecodeSequenceNode::IfArgumentEqualsOffset(BytecodeSequenceNode::FollowedBy(BytecodeSequenceNode::IfArgumentEqualsValueAtOffset(BytecodeSequenceNode::FollowedBy(BytecodeSequenceNode::IfArgumentEqualsOffset(BytecodeSequenceNode::FollowedBy(BytecodeSequenceNode::IfArgumentEqualsOffset(BytecodeSequenceNode::FollowedBy(Self::CreateSequence(this, bytecode::kLoadCurrentCharacter), bytecode::kCheckCharacterGT), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>(), 60), bytecode::kCheckBitInTable), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>(), 52), bytecode::kGoTo), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>(), 1, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>()), bytecode::kAdvanceCpAndGoto), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>(), 0), BytecodePeepholeSequences_DefineStandardSequences_Target_665), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_bccbe }>(), 0, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_bccbe }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_bccbe }>(), 4, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_bccbe }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_f10f6 }, { local_OpInfo_Get_kType_59_2ee74 }>(), 1, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_2ee74 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_9f0cc }>(), 2, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_9f0cc }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_4a4b9 }, { local_OpInfo_Get_kType_59_e8a31 }>(), 0, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_e8a31 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c8fa2 }, { local_OpInfo_Get_kType_59_10732 }>(), 1, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_77780 }, { local_OpInfo_Get_kType_59_10732 }>(), 0, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_10732 }>()), 2, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>()), 3, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>()), 4, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>());
        // Jump target is the offset of the next AndCheck4Chars (right after
        // AdvanceCpAndGoto).
        // Jump target is AdvanceCpAndGoto.
        BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::EmitOffsetAfterSequence(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::ReplaceWith(BytecodeSequenceNode::IfArgumentEqualsOffset(BytecodeSequenceNode::FollowedBy(BytecodeSequenceNode::FollowedBy(BytecodeSequenceNode::IfArgumentEqualsOffset(BytecodeSequenceNode::FollowedBy(BytecodeSequenceNode::IfArgumentEqualsOffset(BytecodeSequenceNode::FollowedBy(Self::CreateSequence(this, bytecode::kLoad4CurrentChars), bytecode::kAndCheck4Chars), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_ae04b }, { local_OpInfo_Get_kType_59_10732 }>(), 0x24), bytecode::kAdvanceCpAndGoto), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>(), 0), bytecode::kAndCheck4Chars), bytecode::kAndCheckNot4Chars), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_ae04b }, { local_OpInfo_Get_kType_59_10732 }>(), 0x1c), BytecodePeepholeSequences_DefineStandardSequences_Target_697), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_bccbe }>(), 0, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_bccbe }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_bccbe }>(), 2, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_bccbe }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_22032 }>(), 1, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_22032 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_ae04b }, { local_OpInfo_Get_kType_59_22032 }>(), 1, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_22032 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_5f649 }, { local_OpInfo_Get_kType_59_e8a31 }>(), 0, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_e8a31 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_f8384 }, { local_OpInfo_Get_kType_59_22032 }>(), 3, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_22032 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_4a4b9 }, { local_OpInfo_Get_kType_59_22032 }>(), 3, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_22032 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c8fa2 }, { local_OpInfo_Get_kType_59_22032 }>(), 4, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_22032 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_77780 }, { local_OpInfo_Get_kType_59_22032 }>(), 4, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_22032 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c69c9 }, { local_OpInfo_Get_kType_59_10732 }>(), 3, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_ae04b }, { local_OpInfo_Get_kType_59_10732 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_1c864 }, { local_OpInfo_Get_kType_59_10732 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_2d8e1 }, { local_OpInfo_Get_kType_59_10732 }>(), 0, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_10732 }>()), 2, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>()), 1, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_ae04b }, { local_OpInfo_Get_kType_59_10732 }>());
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
        let s0 = BytecodeSequenceNode::IfArgumentEqualsOffset(
            BytecodeSequenceNode::IfArgumentEqualsOffset(
                Self::CreateSequence(this, bytecode::kSkipUntilBitInTable),
                OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c8fa2 }, { local_OpInfo_Get_kType_59_10732 }>(),
                BytecodePeepholeSequences_DefineStandardSequences_kOffsetOfBc1Load4CurrentChars,
            ),
            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_77780 }, { local_OpInfo_Get_kType_59_10732 }>(),
            BytecodePeepholeSequences_DefineStandardSequences_kOffsetOfBc1Load4CurrentChars,
        );
        let s1 = BytecodeSequenceNode::IfArgumentEqualsOffset(
            BytecodeSequenceNode::FollowedBy(
                BytecodeSequenceNode::FollowedBy(s0, bytecode::kLoad4CurrentChars),
                bytecode::kAndCheck4Chars,
            ),
            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_ae04b }, { local_OpInfo_Get_kType_59_10732 }>(),
            BytecodePeepholeSequences_DefineStandardSequences_kOffsetOfBc4Load4CurrentChars,
        );
        let s2 = BytecodeSequenceNode::IfArgumentEqualsOffset(
            BytecodeSequenceNode::FollowedBy(s1, bytecode::kAdvanceCpAndGoto),
            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>(),
            BytecodePeepholeSequences_DefineStandardSequences_kOffsetOfBc0SkipUntilBitInTable,
        );
        let s3 = BytecodeSequenceNode::IfArgumentEqualsOffset(
            BytecodeSequenceNode::FollowedBy(
                BytecodeSequenceNode::FollowedBy(
                    BytecodeSequenceNode::FollowedBy(
                        BytecodeSequenceNode::IfArgumentEqualsOffset(
                            BytecodeSequenceNode::FollowedBy(s2, bytecode::kLoad4CurrentChars),
                            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_10732 }>(),
                            BytecodePeepholeSequences_DefineStandardSequences_kOffsetOfBc3AdvanceCpAndGoto,
                        ),
                        bytecode::kAndCheck4Chars,
                    ),
                    bytecode::kAndCheck4Chars,
                ),
                bytecode::kAndCheckNot4Chars,
            ),
            OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_ae04b }, { local_OpInfo_Get_kType_59_10732 }>(),
            BytecodePeepholeSequences_DefineStandardSequences_kOffsetOfBc3AdvanceCpAndGoto,
        );
        BytecodeSequenceNode::EmitOffsetAfterSequence(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::IgnoreArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::MapArgument(BytecodeSequenceNode::ReplaceWith(s3, BytecodePeepholeSequences_DefineStandardSequences_Target_741), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_bccbe }>(), 0, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_bccbe }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_bccbe }>(), 0, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_bccbe }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_9f0cc }>(), 0, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_9f0cc }>()), 0, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c8fa2 }, { local_OpInfo_Get_kType_59_10732 }>()), 0, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_77780 }, { local_OpInfo_Get_kType_59_10732 }>()), 0, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_4a4b9 }, { local_OpInfo_Get_kType_59_e8a31 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_4a4b9 }, { local_OpInfo_Get_kType_59_e8a31 }>(), 1, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_e8a31 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c8fa2 }, { local_OpInfo_Get_kType_59_10732 }>(), 1, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_10732 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_77780 }, { local_OpInfo_Get_kType_59_bccbe }>(), 1, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_bccbe }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c69c9 }, { local_OpInfo_Get_kType_59_22032 }>(), 2, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_22032 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_1c864 }, { local_OpInfo_Get_kType_59_22032 }>(), 2, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_22032 }>()), 2, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_ae04b }, { local_OpInfo_Get_kType_59_10732 }>()), OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_2d8e1 }, { local_OpInfo_Get_kType_59_bccbe }>(), 3, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_bccbe }>()), 3, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_10732 }>()), OpInfo::Get::<{ OpInfo_Get_BytecodeOperands_60_9_kOffset }, { local_OpInfo_Get_kType_59_e8a31 }>(), 4, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_e8a31 }>()), OpInfo::Get::<{ OpInfo_Get_BytecodeOperands_60_10_kOffset }, { local_OpInfo_Get_kType_59_bccbe }>(), 4, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_c7c40 }, { local_OpInfo_Get_kType_59_bccbe }>()), 4, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_10732 }>()), OpInfo::Get::<{ OpInfo_Get_BytecodeOperands_60_11_kOffset }, { local_OpInfo_Get_kType_59_22032 }>(), 5, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_22032 }>()), OpInfo::Get::<{ OpInfo_Get_BytecodeOperands_60_12_kOffset }, { local_OpInfo_Get_kType_59_22032 }>(), 5, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_22032 }>()), OpInfo::Get::<{ OpInfo_Get_BytecodeOperands_60_13_kOffset }, { local_OpInfo_Get_kType_59_10732 }>(), 5, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_ae04b }, { local_OpInfo_Get_kType_59_10732 }>()), OpInfo::Get::<{ OpInfo_Get_BytecodeOperands_60_14_kOffset }, { local_OpInfo_Get_kType_59_22032 }>(), 6, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_22032 }>()), OpInfo::Get::<{ OpInfo_Get_BytecodeOperands_60_15_kOffset }, { local_OpInfo_Get_kType_59_22032 }>(), 6, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_22032 }>()), OpInfo::Get::<{ OpInfo_Get_BytecodeOperands_60_16_kOffset }, { local_OpInfo_Get_kType_59_10732 }>(), 6, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_ae04b }, { local_OpInfo_Get_kType_59_10732 }>()), OpInfo::Get::<{ OpInfo_Get_BytecodeOperands_60_17_kOffset }, { local_OpInfo_Get_kType_59_22032 }>(), 7, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_242fa }, { local_OpInfo_Get_kType_59_22032 }>()), OpInfo::Get::<{ OpInfo_Get_BytecodeOperands_60_18_kOffset }, { local_OpInfo_Get_kType_59_22032 }>(), 7, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_3ce9e }, { local_OpInfo_Get_kType_59_22032 }>()), 7, OpInfo::Get::<{ local_OpInfo_Get_kOffset_58_ae04b }, { local_OpInfo_Get_kType_59_10732 }>()), OpInfo::Get::<{ OpInfo_Get_BytecodeOperands_60_19_kOffset }, { local_OpInfo_Get_kType_59_10732 }>());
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
    /// Parses bytecode and fills the internal buffer with the potentially
    /// optimized bytecode. Returns true when optimizations were performed, false
    /// otherwise.
    pub unsafe fn OptimizeBytecode(
        zone: *mut Zone,
        src_writer: *const BytecodeWriter,
        dst_writer: *mut BytecodeWriter,
    ) -> bool {
        rt::local!(p, Self);
        Self::ctor(p, zone, src_writer, dst_writer);
        let _p = rt::guard(p);
        let bytecode = ZoneVector::<u8>::data_const(BytecodeWriter::buffer_const(src_writer));
        // TODO(375937549): Convert length to uint32_t.
        let length = BytecodeWriter::length(src_writer) as i32;
        let mut old_pc: i32 = 0;
        let mut did_optimize = false;
        while old_pc < length {
            let replaced_len = Self::TryOptimizeSequence(p, bytecode, length, old_pc);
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
            if old_pc > (*p).next_src_pc_to_emit_ {
                BytecodeWriter::EmitRawBytecodeStream_BytecodeWriter_ptr(
                    dst_writer,
                    src_writer,
                    (*p).next_src_pc_to_emit_,
                    old_pc.wrapping_sub((*p).next_src_pc_to_emit_),
                );
            }
            Self::FixJumps(p);
        }
        did_optimize
    }
}

pub static GetStandardSequences_object: rt::Global<LeakyObject<BytecodePeepholeSequences>> = rt::Global::zeroed();

pub static GetStandardSequences_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetStandardSequences() -> *mut BytecodePeepholeSequences {
    if GetStandardSequences_object_guard.begin() {
        LeakyObject::<BytecodePeepholeSequences>::base_ctor_233_83308(GetStandardSequences_object.p());
        GetStandardSequences_object_guard.end();
    }
    LeakyObject::<BytecodePeepholeSequences>::base_get_79fc9(GetStandardSequences_object.p())
}

impl BytecodePeephole {
    /// Checks for optimization candidates at pc and emits optimized bytecode to
    /// the internal buffer. Returns the length of replaced bytecodes in bytes.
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

    /// Emits optimized bytecode to the internal buffer. start_pc points to the
    /// start of the sequence in bytecode and last_node is the last
    /// BytecodeSequenceNode of the matching sequence found.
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
        while __Cr_op_ne_T_T_02a41::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
            edge_it,
            map_i32_i32_less_i32_9142::end_const(
                BytecodeWriter::jump_edges_const((*this).src_writer_) as *const map_i32_i32_less_i32_9142
            ),
        ) && (*__map_const_iterator::<__tree_const_iterator_5da7>::__Cr_op_arrow_const_58c93(&raw const edge_it))
            .first
            < start_pc.wrapping_add(sequence_length)
        {
            let target =
                (*__map_const_iterator::<__tree_const_iterator_5da7>::__Cr_op_arrow_const_58c93(&raw const edge_it))
                    .second;
            let count_it = map_i32_i32_less_i32_9142::__Cr_find_i32_ref_8767c(
                &raw mut (*this).jump_usage_counts_.base,
                &raw const target,
            );
            let p_1 =
                &raw mut (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(&raw const count_it))
                    .second;
            *p_1 = (*p_1).wrapping_sub(1);
            __map_const_iterator::<__tree_const_iterator_5da7>::op_post_inc(&raw mut edge_it, 0);
        }
        let optimized_start_pc = Self::pc(this);
        // List of offsets in the optimized sequence that need to be patched to the
        // offset value right after the optimized sequence.
        rt::local!(after_sequence_offsets, ZoneLinkedList<u32>);
        ZoneLinkedList::<u32>::ctor(after_sequence_offsets, Self::zone(this));
        let _after_sequence_offsets = rt::guard(after_sequence_offsets);
        let bc = BytecodeSequenceNode::OptimizedBytecode(last_node);
        BytecodeWriter::EmitBytecode((*this).dst_writer_, bc);
        let mut arg_idx: usize = 0;
        while arg_idx < BytecodeSequenceNode::ArgumentSize(last_node) {
            let arg_map = BytecodeSequenceNode::ArgumentMapping(last_node, arg_idx);
            if arg_map.type_() == bytecode_argument_mapping_type::kDefault {
                if arg_map.new_operand_type() == bytecode_operand_type::kJumpTarget {
                    let target =
                        GetArgumentValue(bytecode, start_pc.wrapping_add(arg_map.base.offset()), arg_map.base.length());
                    let p_2 = map_i32_i32_less_i32_9142::__Cr_op_index_i32_ref_73ce8(
                        &raw mut (*this).jump_usage_counts_.base,
                        &raw const target,
                    );
                    *p_2 = (*p_2).wrapping_add(1);
                }
                Self::EmitArgument(this, start_pc, bytecode, arg_map);
            } else {
                list_u32_ZoneAllocator_u32::push_back_u32_ref(
                    after_sequence_offsets as *mut list_u32_ZoneAllocator_u32,
                    &mut (optimized_start_pc.wrapping_add(arg_map.new_offset()) as u32),
                );
                // Reserve space to overwrite later with the pc after this sequence.
                BytecodeWriter::Emit_T::<u32>((*this).dst_writer_, 0, arg_map.new_offset());
            }
            arg_idx += 1;
        }
        // Final alignment.
        BytecodeWriter::Finalize((*this).dst_writer_, bc);
        let mut fixup_length = (Bytecodes::Size_Bytecode(bc) as i32).wrapping_sub(sequence_length);
        // Check if there are any jumps inside the old sequence.
        // If so we have to keep the bytecodes that are jumped to around.
        let mut jump_destination_candidate =
            map_i32_i32_less_i32_9142::upper_bound(&raw mut (*this).jump_usage_counts_.base, &raw const start_pc);
        let mut jump_candidate_destination =
            (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(&raw const jump_destination_candidate))
                .first;
        let mut jump_candidate_count =
            (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(&raw const jump_destination_candidate))
                .second;
        // Jump destinations only jumped to from inside the sequence will be ignored.
        while __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
            jump_destination_candidate,
            map_i32_i32_less_i32_9142::end(&raw mut (*this).jump_usage_counts_.base),
        ) && jump_candidate_count == 0
        {
            __map_iterator::<__tree_iterator_730f>::op_inc(&raw mut jump_destination_candidate);
            jump_candidate_destination = (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                &raw const jump_destination_candidate,
            ))
            .first;
            jump_candidate_count = (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                &raw const jump_destination_candidate,
            ))
            .second;
        }
        let mut preserve_from = start_pc.wrapping_add(sequence_length);
        if __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
            jump_destination_candidate,
            map_i32_i32_less_i32_9142::end(&raw mut (*this).jump_usage_counts_.base),
        ) && jump_candidate_destination < start_pc.wrapping_add(sequence_length)
        {
            preserve_from = jump_candidate_destination;
            // Check if any jump in the sequence we are preserving has a jump
            // destination inside the optimized sequence before the current position we
            // want to preserve. If so we have to preserve all bytecodes starting at
            // this jump destination.
            // jump source
            let mut jump_iter = map_i32_i32_less_i32_9142::lower_bound_const(
                BytecodeWriter::jump_edges_const((*this).src_writer_) as *const map_i32_i32_less_i32_9142,
                &raw const preserve_from,
            );
            while __Cr_op_ne_T_T_02a41::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
                jump_iter,
                map_i32_i32_less_i32_9142::end_const(
                    BytecodeWriter::jump_edges_const((*this).src_writer_) as *const map_i32_i32_less_i32_9142
                ),
            ) && (*__map_const_iterator::<__tree_const_iterator_5da7>::__Cr_op_arrow_const_58c93(
                &raw const jump_iter,
            ))
            .first
                < start_pc.wrapping_add(sequence_length)
            {
                let jump_destination = (*__map_const_iterator::<__tree_const_iterator_5da7>::__Cr_op_arrow_const_58c93(
                    &raw const jump_iter,
                ))
                .second;
                if jump_destination > start_pc && jump_destination < preserve_from {
                    preserve_from = jump_destination;
                }
                __map_const_iterator::<__tree_const_iterator_5da7>::op_inc(&raw mut jump_iter);
            }
            // We preserve everything to the end of the sequence. This is conservative
            // since it would be enough to preserve all bytecodes up to an unconditional
            // jump.
            let preserve_length = start_pc.wrapping_add(sequence_length).wrapping_sub(preserve_from);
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
        let mut begin_1 = list_u32_ZoneAllocator_u32::begin(after_sequence_offsets as *mut list_u32_ZoneAllocator_u32);
        let end_1 = list_u32_ZoneAllocator_u32::end(after_sequence_offsets as *mut list_u32_ZoneAllocator_u32);
        while __Cr_op_ne_T_T_62e59::<u32>(begin_1, end_1) {
            let mut offset = *begin_1.op_deref();
            BytecodeWriter::OverwriteValue_u32((*this).dst_writer_, Self::pc(this) as u32, offset as i32);
            // Register the offset in jump_edges_ so that subsequent peephole passes
            // adjust it when bytecodes shift.
            map_i32_i32_less_i32_9142::emplace_u32_ref_i32(
                BytecodeWriter::jump_edges((*this).dst_writer_) as *mut map_i32_i32_less_i32_9142,
                &raw mut offset,
                &mut start_pc.wrapping_add(sequence_length),
            );
            __list_iterator::<u32>::op_inc(&raw mut begin_1);
        }
    }

    /// Adds a relative jump destination fixup at pos.
    /// Jump destination fixups are used to find offsets in the new bytecode that
    /// can be jumped to.
    pub unsafe fn AddJumpDestinationFixup(this: *mut Self, fixup: i32, pos: i32) {
        let mut previous_fixup =
            map_i32_i32_less_i32_9142::lower_bound(&raw mut (*this).jump_destination_fixups_.base, &raw const pos);
        let previous_fixup_value = (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
            __map_iterator::<__tree_iterator_730f>::__Cr_op_dec_14cbf(&raw mut previous_fixup),
        ))
        .second;
        *map_i32_i32_less_i32_9142::__Cr_op_index_i32_ref_73ce8(
            &raw mut (*this).jump_destination_fixups_.base,
            &raw const pos,
        ) = previous_fixup_value.wrapping_add(fixup);
    }

    /// Sets an absolute jump destination fixup at pos.
    pub unsafe fn SetJumpDestinationFixup(this: *mut Self, mut fixup: i32, mut pos: i32) {
        let mut previous_fixup =
            map_i32_i32_less_i32_9142::lower_bound(&raw mut (*this).jump_destination_fixups_.base, &raw const pos);
        let mut previous_fixup_value = (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
            __map_iterator::<__tree_iterator_730f>::__Cr_op_dec_14cbf(&raw mut previous_fixup),
        ))
        .second;
        map_i32_i32_less_i32_9142::__Cr_emplace_i32_ref_T_1185_fd7fd::<*mut i32, *mut i32>(
            &raw mut (*this).jump_destination_fixups_.base,
            &raw mut pos,
            &raw mut fixup,
        );
        map_i32_i32_less_i32_9142::__Cr_emplace_i32_ref_T_1185_fd7fd::<i32, *mut i32>(
            &raw mut (*this).jump_destination_fixups_.base,
            &mut pos.wrapping_add(1),
            &raw mut previous_fixup_value,
        );
    }

    /// Updates all jump targets in the new bytecode.
    pub unsafe fn FixJumps(this: *mut Self) {
        let range_1 = BytecodeWriter::jump_edges((*this).dst_writer_);
        let mut begin_1 = map_i32_i32_less_i32_9142::begin(range_1 as *mut map_i32_i32_less_i32_9142);
        let end_1 = map_i32_i32_less_i32_9142::end(range_1 as *mut map_i32_i32_less_i32_9142);
        while __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(begin_1, end_1) {
            let jump_edge = *__map_iterator::<__tree_iterator_730f>::__Cr_op_deref_const_a5d6b(&raw const begin_1);
            let jump_source = jump_edge.first;
            let jump_destination = jump_edge.second;
            let fixed_jump_destination = jump_destination.wrapping_add(
                (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(__map_iterator::<
                    __tree_iterator_730f,
                >::__Cr_op_dec_14cbf(
                    &mut map_i32_i32_less_i32_9142::upper_bound(
                        &raw mut (*this).jump_destination_fixups_.base,
                        &raw const jump_destination,
                    ),
                )))
                .second,
            );
            // TODO(pthier): This check could be better if we track the bytecodes
            // actually used and check if we jump to one of them.
            if jump_destination != fixed_jump_destination {
                BytecodeWriter::PatchJump((*this).dst_writer_, fixed_jump_destination, jump_source);
            }
            __map_iterator::<__tree_iterator_730f>::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn EmitArgument(this: *mut Self, start_pc: i32, bytecode: *const u8, arg: BytecodeArgumentMapping) {
        let type_ = arg.new_operand_type();
        match type_ {
            bytecode_operand_type::kInt16 => {
                let value =
                    GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length()) as i16;
                BytecodeWriter::EmitOperand::<i16>((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kInt32 => {
                let value = GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length());
                BytecodeWriter::EmitOperand::<i32>((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kUint32 => {
                let value =
                    GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length()) as u32;
                BytecodeWriter::EmitOperand::<u32>((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kChar => {
                let value =
                    GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length()) as u16;
                BytecodeWriter::EmitOperand::<u16>((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kJumpTarget => {
                let value =
                    GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length()) as u32;
                BytecodeWriter::EmitOperand_4_u32((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kOffset => {
                let value =
                    GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length()) as i16;
                BytecodeWriter::EmitOperand::<i16>((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kBoundsCheckOffset => {
                let value = GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length());
                BytecodeWriter::EmitOperand::<i32>((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kRegister => {
                let value =
                    GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length()) as u16;
                BytecodeWriter::EmitOperand::<u16>((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kStackCheckFlag => {
                let value = GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length())
                    as RegExpMacroAssembler_StackCheckFlag;
                BytecodeWriter::EmitOperand_8_StackCheckFlag((*this).dst_writer_, value, arg.new_offset());
            }
            bytecode_operand_type::kStandardCharacterSet => {
                let value = GetArgumentValue(bytecode, start_pc.wrapping_add(arg.base.offset()), arg.base.length())
                    as StandardCharacterSet;
                BytecodeWriter::EmitOperand::<StandardCharacterSet>((*this).dst_writer_, value, arg.new_offset());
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
    /// Performs peephole optimization on the bytecode in the given src_writer and
    /// returns the optimized bytecode.
    pub unsafe fn OptimizeBytecode(
        isolate: *mut Isolate,
        mut zone: *mut Zone,
        re_data: DirectHandle<RegExpData>,
        src_writer: *mut BytecodeWriter,
    ) -> DirectHandle<TrustedByteArray> {
        rt::local!(dst_writer, BytecodeWriter);
        BytecodeWriter::ctor(dst_writer, zone);
        let _dst_writer = rt::guard(dst_writer);
        // Preserve the original bytecode for tracing if needed.
        let mut original_bytecode = optional_ZoneVector_u8::__Cr_new_5e35f();
        let _original_bytecode = rt::guard(&raw mut original_bytecode);
        if FlagValues::trace_regexp_peephole_optimization.to_bool() {
            let src_buffer = BytecodeWriter::buffer(src_writer) as *const ZoneVector<u8>;
            let begin = ZoneVector::<u8>::begin_const(src_buffer);
            optional_ZoneVector_u8::emplace_u8_ptr_ref_c4e3(
                &raw mut original_bytecode,
                &raw const begin,
                &mut begin.offset(BytecodeWriter::length(src_writer) as isize),
                &raw mut zone,
            );
        }
        let did_optimize = BytecodePeephole::OptimizeBytecode(zone, src_writer, dst_writer);
        // The result is in dst_writer iff a peephole rule fired; otherwise the
        // unchanged input bytecode is still in src_writer.
        let result: *mut BytecodeWriter = if did_optimize { dst_writer } else { src_writer };
        let optimized_bytecode = ZoneVector::<u8>::data(BytecodeWriter::buffer(result)) as *const u8;
        let optimized_length = BytecodeWriter::length(result);
        let array = DirectHandle::<TrustedByteArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                optimized_length,
                allocation_type::kTrusted,
            ),
        );
        MemCopy(
            PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            ) as *mut rt::c_void,
            optimized_bytecode as *const rt::c_void,
            optimized_length as usize,
        );
        if did_optimize && FlagValues::trace_regexp_peephole_optimization.to_bool() {
            let mut pattern_cstring = String_::ToCString(
                RegExpData::escaped_source(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                std::ptr::null_mut::<usize>(),
            );
            let _pattern_cstring = rt::guard(&raw mut pattern_cstring);
            PrintF(c"Original Bytecode:\n".as_ptr(), rt::va!());
            RegExpBytecodeDisassemble(
                ZoneVector::<u8>::data(optional_ZoneVector_u8::__Cr_op_arrow_85e75(&raw mut original_bytecode)),
                ZoneVector::<u8>::size(optional_ZoneVector_u8::__Cr_op_arrow_85e75(&raw mut original_bytecode)) as u32,
                pattern_cstring.get(),
            );
            PrintF(c"Optimized Bytecode:\n".as_ptr(), rt::va!());
            RegExpBytecodeDisassemble(
                PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut PrimitiveArrayBase_TrustedByteArray_4388,
                ),
                optimized_length,
                pattern_cstring.get(),
            );
        }
        array
    }
}

/// Peephole optimization for regexp interpreter bytecode.
/// Pre-defined bytecode sequences occuring in the bytecode generated by the
/// BytecodeGenerator can be optimized into a single bytecode.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodePeepholeOptimization {
    pub _empty: u8,
}
