// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/experimental/experimental-interpreter.cc, src/regexp/experimental/experimental-interpreter.h

use crate::include::v8_internal::MB;
use crate::lib::__algorithm::fill::{fill_0a2b, fill_98c3, fill_bool_ptr_bool, fill_i32_ptr_i32, fill_usize_ptr_usize};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_i32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{
    Vector_Instruction, Vector_const_Instruction, Vector_const_u16, Vector_const_u8, Vector_i32, Vector_usize,
    base_Vector_LastInputIndex_04601, base_Vector_LastInputIndex_d4056,
};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::copies::base::logging::{CmpGEImpl_i32_i32, CmpLTImpl_i32_usize, CmpLTImpl_u32_u32, CmpLTImpl_u32_usize};
use crate::src::copies::lib::__algorithm::copy::{copy_i32_ptr_i32_ptr, copy_usize_ptr_usize_ptr};
use crate::src::copies::lib::__optional::optional::{
    __Cr___optional_storage_base_InterpreterThread_c42cc, __Cr___optional_storage_base_InterpreterThread_cefc9,
    __Cr_optional_InterpreterThread_2d018, __Cr_optional_InterpreterThread_81481, __Cr_optional_LookaroundInfo_8377d,
    __Cr_optional_LookaroundInfo_ac62e, __optional_storage_base_Vector_usize, __optional_storage_base_ZoneList_bool,
    optional_DisallowSandboxAccess, optional_RecyclingZoneAllocator_i32, optional_RecyclingZoneAllocator_usize,
    optional_Vector_usize, optional_ZoneList_bool, optional_ZoneVector_ZoneVector_bool,
};
use crate::src::copies::lib::stack::{stack_i32_ZoneDeque_i32, stack_usize_ZoneDeque_usize};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle_String_, DirectHandle_TrustedByteArray, HandleScope};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_TrustedByteArray_4388;
use crate::src::objects::oddball_predicates::IsExceptionHole;
use crate::src::objects::string::{String_, String__FlatContent};
use crate::src::objects::tagged::{Tagged_Object, Tagged_String_, Tagged_TrustedByteArray};
use crate::src::regexp::experimental::experimental_bytecode::Instruction;
use crate::src::regexp::regexp::{RegExp, RegExp_CallOrigin};
use crate::src::regexp::regexp_ast::{Assertion_Type, Lookaround, Lookaround_Type, assertion_type};
use crate::src::strings::char_predicates::IsRegExpWord;
use crate::src::strings::unicode::IsLineTerminator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator_i32, RecyclingZoneAllocator_usize};
use crate::src::zone::zone_containers::{ZoneStack_i32, ZoneStack_usize, ZoneVector_ZoneVector_bool, ZoneVector_bool};
use crate::src::zone::zone_list::{
    ZoneList_bool, internal_ZoneList_InterpreterThread_1c8d5, internal_ZoneList_InterpreterThread_de46f,
    internal_ZoneList_LookaroundInfo_19102, internal_ZoneList_LookaroundInfo_3d639,
};

pub const kUndefinedRegisterValue: i32 = -1;

pub const kUndefinedMatchIndexValue: i32 = -1;

pub const kUndefinedClockValue: usize = usize::MAX;

pub unsafe fn SatisfiesAssertion_u8(type_: Assertion_Type, context: Vector_const_u8, position: i32) -> bool {
    match type_ {
        assertion_type::START_OF_INPUT => return position == 0,
        assertion_type::END_OF_INPUT => return position == context.length(),
        assertion_type::END_OF_BUFFER => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        assertion_type::START_OF_LINE => {
            if position == 0 {
                return true;
            }
            return IsLineTerminator(*context.op_index(position.wrapping_sub(1) as usize) as u32);
        }
        assertion_type::END_OF_LINE => {
            if position == context.length() {
                return true;
            }
            return IsLineTerminator(*context.op_index(position as usize) as u32);
        }
        assertion_type::BOUNDARY => {
            if context.length() == 0 {
                return false;
            } else if position == 0 {
                return IsRegExpWord(*context.op_index(position as usize) as u32);
            } else if position == context.length() {
                return IsRegExpWord(*context.op_index(position.wrapping_sub(1) as usize) as u32);
            } else {
                return IsRegExpWord(*context.op_index(position.wrapping_sub(1) as usize) as u32)
                    != IsRegExpWord(*context.op_index(position as usize) as u32);
            }
        }
        assertion_type::NON_BOUNDARY => return !SatisfiesAssertion_u8(assertion_type::BOUNDARY, context, position),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn SatisfiesAssertion_u16(type_: Assertion_Type, context: Vector_const_u16, position: i32) -> bool {
    match type_ {
        assertion_type::START_OF_INPUT => return position == 0,
        assertion_type::END_OF_INPUT => return position == context.length(),
        assertion_type::END_OF_BUFFER => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        assertion_type::START_OF_LINE => {
            if position == 0 {
                return true;
            }
            return IsLineTerminator(*context.op_index(position.wrapping_sub(1) as usize) as u32);
        }
        assertion_type::END_OF_LINE => {
            if position == context.length() {
                return true;
            }
            return IsLineTerminator(*context.op_index(position as usize) as u32);
        }
        assertion_type::BOUNDARY => {
            if context.length() == 0 {
                return false;
            } else if position == 0 {
                return IsRegExpWord(*context.op_index(position as usize) as u32);
            } else if position == context.length() {
                return IsRegExpWord(*context.op_index(position.wrapping_sub(1) as usize) as u32);
            } else {
                return IsRegExpWord(*context.op_index(position.wrapping_sub(1) as usize) as u32)
                    != IsRegExpWord(*context.op_index(position as usize) as u32);
            }
        }
        assertion_type::NON_BOUNDARY => return !SatisfiesAssertion_u16(assertion_type::BOUNDARY, context, position),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn ToInstructionVector(
    raw_bytes: Tagged_TrustedByteArray,
    no_gc: DisallowGarbageCollection,
) -> Vector_Instruction {
    let inst_begin = PrimitiveArrayBase_TrustedByteArray_4388::begin(
        raw_bytes.op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
    ) as *mut Instruction;
    let raw_bytes_len = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
        &raw const (*raw_bytes.op_arrow()).base.base,
    ));
    let inst_num = (raw_bytes_len as usize / size_of::<Instruction>()) as u32;
    Vector_Instruction::new(inst_begin, inst_num as usize)
}

pub unsafe fn ToCharacterVector_u8(str_: Tagged_String_, no_gc: *const DisallowGarbageCollection) -> Vector_const_u8 {
    let mut content = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut content, str_.op_arrow(), no_gc);
    String__FlatContent::ToOneByteVector(&raw const content)
}

pub unsafe fn ToCharacterVector_u16(str_: Tagged_String_, no_gc: *const DisallowGarbageCollection) -> Vector_const_u16 {
    let mut content = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut content, str_.op_arrow(), no_gc);
    String__FlatContent::ToUC16Vector(&raw const content)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterGroups {
    pub pc_: i32,
    // The last clock encountered (either from a quantifier or a capture group).
    // Any groups whose clock is less then max_clock_ needs to be discarded.
    pub max_clock_: usize,
    // Stores pc_ and max_clock_ when the interpreter enters a node.
    pub pc_stack_: ZoneStack_i32,
    pub max_clock_stack_: ZoneStack_usize,
    pub bytecode_: Vector_const_Instruction,
}

impl rt::Destroy for FilterGroups {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilterGroups) { FilterGroups::dtor(this) }
}

impl FilterGroups {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneStack_usize::dtor(&raw mut (*this).max_clock_stack_);
        ZoneStack_i32::dtor(&raw mut (*this).pc_stack_);
    }

    #[inline]
    pub unsafe fn Filter(
        pc: i32,
        registers: Vector_i32,
        quantifiers_clocks: Vector_usize,
        capture_clocks: Vector_usize,
        lookaround_clocks: optional_Vector_usize,
        filtered_registers: Vector_i32,
        bytecode: Vector_const_Instruction,
        zone: *mut Zone,
    ) -> Vector_i32 {
        rt::large_temp!(t_1, Self);
        Self::ctor(t_1.p(), pc, bytecode, zone);
        Self::Run(t_1.live(), registers, quantifiers_clocks, capture_clocks, lookaround_clocks, filtered_registers)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, pc: i32, bytecode: Vector_const_Instruction, zone: *mut Zone) {
        (*this).pc_ = pc;
        (*this).max_clock_ = 0;
        (*this).pc_stack_ = ZoneStack_i32::new(zone);
        (*this).max_clock_stack_ = ZoneStack_usize::new(zone);
        (*this).bytecode_ = bytecode;
    }

    // Goes back to the parent node, restoring pc_ and max_clock_. If already at
    // the root of the tree, completes the filtering process.
    #[inline]
    pub unsafe fn Up(this: *mut Self) {
        if stack_i32_ZoneDeque_i32::size(&raw const (*this).pc_stack_.base) > 0 {
            (*this).pc_ = *stack_i32_ZoneDeque_i32::top(&raw mut (*this).pc_stack_.base);
            (*this).max_clock_ = *stack_usize_ZoneDeque_usize::top(&raw mut (*this).max_clock_stack_.base);
            stack_i32_ZoneDeque_i32::pop(&raw mut (*this).pc_stack_.base);
            stack_usize_ZoneDeque_usize::pop(&raw mut (*this).max_clock_stack_.base);
        }
    }

    // Increments pc_. When at the end of a node, goes back to the parent node.
    #[inline]
    pub unsafe fn IncrementPC(this: *mut Self) {
        if Self::IsAtNodeEnd(this) {
            Self::Up(this);
        } else {
            (*this).pc_ = (*this).pc_.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn IsAtNodeEnd(this: *mut Self) -> bool {
        (*this).pc_.wrapping_add(1) == (*this).bytecode_.length()
            || (*(*this).bytecode_.op_index((*this).pc_.wrapping_add(1) as usize)).opcode != Instruction::FILTER_CHILD
    }

    #[inline]
    pub unsafe fn Run(
        this: *mut Self,
        registers_: Vector_i32,
        quantifiers_clocks_: Vector_usize,
        capture_clocks_: Vector_usize,
        mut lookaround_clocks: optional_Vector_usize,
        filtered_registers_: Vector_i32,
    ) -> Vector_i32 {
        stack_i32_ZoneDeque_i32::__Cr_push_i32_ref_4d5bb(&raw mut (*this).pc_stack_.base, &raw const (*this).pc_);
        stack_usize_ZoneDeque_usize::push(&raw mut (*this).max_clock_stack_.base, &raw const (*this).max_clock_);
        while !stack_i32_ZoneDeque_i32::empty(&raw const (*this).pc_stack_.base) {
            let mut instr = *(*this).bytecode_.op_index((*this).pc_ as usize);
            match instr.opcode {
                Instruction::FILTER_CHILD => {
                    // We only need to come back for the next instructions if we are at
                    // the end of the node.
                    if !Self::IsAtNodeEnd(this) {
                        stack_i32_ZoneDeque_i32::__Cr_push_i32_ref_21ed5(
                            &raw mut (*this).pc_stack_.base,
                            &mut (*this).pc_.wrapping_add(1),
                        );
                        stack_usize_ZoneDeque_usize::push(
                            &raw mut (*this).max_clock_stack_.base,
                            &raw const (*this).max_clock_,
                        );
                    }
                    // Enter the child's node.
                    (*this).pc_ = *instr.payload.pc();
                }
                Instruction::FILTER_GROUP => {
                    let group_id = *instr.payload.group_id();
                    // Checks whether the captured group should be saved or discarded.
                    let register_id: i32 = 2i32.wrapping_mul(group_id);
                    if *capture_clocks_.op_index(register_id as usize) >= (*this).max_clock_
                        && *capture_clocks_.op_index(register_id as usize) != kUndefinedClockValue
                    {
                        *filtered_registers_.op_index(register_id as usize) =
                            *registers_.op_index(register_id as usize);
                        *filtered_registers_.op_index(register_id.wrapping_add(1) as usize) =
                            *registers_.op_index(register_id.wrapping_add(1) as usize);
                        Self::IncrementPC(this);
                    } else {
                        // If the node should be discarded, all its children should be too.
                        // By going back to the parent, we don't visit the children, and
                        // therefore don't copy their registers.
                        Self::Up(this);
                    }
                }
                Instruction::FILTER_QUANTIFIER => {
                    let quantifier_id = *instr.payload.quantifier_id();
                    // Checks whether the quantifier should be saved or discarded.
                    if *quantifiers_clocks_.op_index(quantifier_id as usize) >= (*this).max_clock_ {
                        (*this).max_clock_ = *quantifiers_clocks_.op_index(quantifier_id as usize);
                        Self::IncrementPC(this);
                    } else {
                        // If the node should be discarded, all its children should be too.
                        // By going back to the parent, we don't visit the children, and
                        // therefore don't copy their registers.
                        Self::Up(this);
                    }
                }
                Instruction::FILTER_LOOKAROUND => {
                    // Checks whether the lookaround should be saved or discarded.
                    if !__optional_storage_base_Vector_usize::has_value(
                        &raw const lookaround_clocks.base.base.base.base.base,
                    ) || *(*optional_Vector_usize::op_arrow(&raw mut lookaround_clocks))
                        .at(*instr.payload.lookaround_id() as usize)
                        >= (*this).max_clock_
                    {
                        // lookaround_clocks->at(instr.payload.lookaround_id);
                        Self::IncrementPC(this);
                    } else {
                        // If the node should be discarded, all its children should be
                        // too. By going back to the parent, we don't visit the
                        // children, and therefore don't copy their registers.
                        Self::Up(this);
                    }
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        filtered_registers_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NfaInterpreter_u8 {
    pub isolate_: *mut Isolate,
    pub call_origin_: RegExp_CallOrigin,
    pub no_gc_: DisallowGarbageCollection,
    pub bytecode_object_: Tagged_TrustedByteArray,
    pub bytecode_: Vector_const_Instruction,
    // Number of registers used per thread.
    pub register_count_per_match_: i32,
    // Number of quantifiers in the regexp.
    pub quantifier_count_: i32,
    pub input_object_: Tagged_String_,
    pub input_: Vector_const_u8,
    pub input_index_: i32,
    // Global clock counting the total of executed instructions.
    pub clock: usize,
    // pc_last_input_index_[k] records the values of input_index_ the last
    // time a thread t such that t.pc == k was activated for both values of
    // consumed_since_last_quantifier. Thus pc_last_input_index.size() ==
    // bytecode.size(). See also `RunActiveThread`.
    pub pc_last_input_index_: base_Vector_LastInputIndex_04601,
    // Active threads can potentially (but not necessarily) continue without
    // input.  Sorted from low to high priority.
    pub active_threads_: internal_ZoneList_InterpreterThread_1c8d5,
    // The pc of a blocked thread points to an instruction that consumes a
    // character. Sorted from high to low priority (so the opposite of
    // `active_threads_`).
    pub blocked_threads_: internal_ZoneList_InterpreterThread_1c8d5,
    // RecyclingZoneAllocator maintains a linked list through freed allocations
    // for reuse if possible.
    pub register_array_allocator_: RecyclingZoneAllocator_i32,
    pub lookaround_match_index_array_allocator_: optional_RecyclingZoneAllocator_i32,
    pub lookaround_clock_array_allocator_: optional_RecyclingZoneAllocator_usize,
    pub quantifier_array_allocator_: optional_RecyclingZoneAllocator_usize,
    pub capture_clock_array_allocator_: optional_RecyclingZoneAllocator_usize,
    pub best_match_thread_: __Cr_optional_InterpreterThread_2d018,
    // Stores the match pc, capture pc and direction of each lookaround,
    // mapped by lookaround id. Computed during the NFA instantiation (see the
    // constructor). It also serves as a priority list: the compilation ensures
    // that a lookaround's bytecode appears before the bytecode of all the
    // lookarounds it contains. Thus lookarounds must be run from the last to the
    // first (regarding their appearance order) to never execute a lookaround
    // before one of its child.
    pub lookarounds_: internal_ZoneList_LookaroundInfo_19102,
    // Truth table for the lookarounds. lookaround_table_[l][r] indicates
    // whether the lookaround of index l did complete a match on the position
    // r.
    // Only used when `only_captureless_lookbehinds_` is false.
    pub lookaround_table_: optional_ZoneVector_ZoneVector_bool,
    // Truth table for the lookbehinds. lookbehind_table_[k] indicates whether
    // the lookbehind of index k did complete a match on the current position.
    // Only used when `only_captureless_lookbehinds_` is true.
    pub lookbehind_table_: optional_ZoneList_bool,
    // This indicates whether the regexp only contains captureless lookbehinds. In
    // that case, it can benefit from a huge optimization, and is available
    // without the `--experimental_regexp_engine_capture_group_opt` flag.
    pub only_captureless_lookbehinds_: bool,
    // Whether we are traversing the input from end to start.
    pub reverse_: bool,
    // When computing the `lookaround_table_`, the id of the lookaround
    // currently being ran.
    pub current_lookaround_: i32,
    // PC of the first FILTER_* instruction. Computed during the NFA
    // instantiation (see the constructor). May be empty if their are no such
    // instructions (in the case where there are no capture groups or
    // quantifiers).
    pub filter_groups_pc_: optional_i32,
    pub memory_consumption_per_thread_: usize,
    pub zone_: *mut Zone,
}

impl rt::Destroy for NfaInterpreter_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut NfaInterpreter_u8) { NfaInterpreter_u8::dtor(this) }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_ZoneVector_ZoneVector_bool::dtor(&raw mut (*this).lookaround_table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NfaInterpreter_u16 {
    pub isolate_: *mut Isolate,
    pub call_origin_: RegExp_CallOrigin,
    pub no_gc_: DisallowGarbageCollection,
    pub bytecode_object_: Tagged_TrustedByteArray,
    pub bytecode_: Vector_const_Instruction,
    // Number of registers used per thread.
    pub register_count_per_match_: i32,
    // Number of quantifiers in the regexp.
    pub quantifier_count_: i32,
    pub input_object_: Tagged_String_,
    pub input_: Vector_const_u16,
    pub input_index_: i32,
    // Global clock counting the total of executed instructions.
    pub clock: usize,
    // pc_last_input_index_[k] records the values of input_index_ the last
    // time a thread t such that t.pc == k was activated for both values of
    // consumed_since_last_quantifier. Thus pc_last_input_index.size() ==
    // bytecode.size(). See also `RunActiveThread`.
    pub pc_last_input_index_: base_Vector_LastInputIndex_d4056,
    // Active threads can potentially (but not necessarily) continue without
    // input.  Sorted from low to high priority.
    pub active_threads_: internal_ZoneList_InterpreterThread_de46f,
    // The pc of a blocked thread points to an instruction that consumes a
    // character. Sorted from high to low priority (so the opposite of
    // `active_threads_`).
    pub blocked_threads_: internal_ZoneList_InterpreterThread_de46f,
    // RecyclingZoneAllocator maintains a linked list through freed allocations
    // for reuse if possible.
    pub register_array_allocator_: RecyclingZoneAllocator_i32,
    pub lookaround_match_index_array_allocator_: optional_RecyclingZoneAllocator_i32,
    pub lookaround_clock_array_allocator_: optional_RecyclingZoneAllocator_usize,
    pub quantifier_array_allocator_: optional_RecyclingZoneAllocator_usize,
    pub capture_clock_array_allocator_: optional_RecyclingZoneAllocator_usize,
    pub best_match_thread_: __Cr_optional_InterpreterThread_81481,
    // Stores the match pc, capture pc and direction of each lookaround,
    // mapped by lookaround id. Computed during the NFA instantiation (see the
    // constructor). It also serves as a priority list: the compilation ensures
    // that a lookaround's bytecode appears before the bytecode of all the
    // lookarounds it contains. Thus lookarounds must be run from the last to the
    // first (regarding their appearance order) to never execute a lookaround
    // before one of its child.
    pub lookarounds_: internal_ZoneList_LookaroundInfo_3d639,
    // Truth table for the lookarounds. lookaround_table_[l][r] indicates
    // whether the lookaround of index l did complete a match on the position
    // r.
    // Only used when `only_captureless_lookbehinds_` is false.
    pub lookaround_table_: optional_ZoneVector_ZoneVector_bool,
    // Truth table for the lookbehinds. lookbehind_table_[k] indicates whether
    // the lookbehind of index k did complete a match on the current position.
    // Only used when `only_captureless_lookbehinds_` is true.
    pub lookbehind_table_: optional_ZoneList_bool,
    // This indicates whether the regexp only contains captureless lookbehinds. In
    // that case, it can benefit from a huge optimization, and is available
    // without the `--experimental_regexp_engine_capture_group_opt` flag.
    pub only_captureless_lookbehinds_: bool,
    // Whether we are traversing the input from end to start.
    pub reverse_: bool,
    // When computing the `lookaround_table_`, the id of the lookaround
    // currently being ran.
    pub current_lookaround_: i32,
    // PC of the first FILTER_* instruction. Computed during the NFA
    // instantiation (see the constructor). May be empty if their are no such
    // instructions (in the case where there are no capture groups or
    // quantifiers).
    pub filter_groups_pc_: optional_i32,
    pub memory_consumption_per_thread_: usize,
    pub zone_: *mut Zone,
}

impl rt::Destroy for NfaInterpreter_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut NfaInterpreter_u16) { NfaInterpreter_u16::dtor(this) }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_ZoneVector_ZoneVector_bool::dtor(&raw mut (*this).lookaround_table_);
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        call_origin: RegExp_CallOrigin,
        bytecode: Tagged_TrustedByteArray,
        register_count_per_match: i32,
        input: Tagged_String_,
        input_index: i32,
        zone: *mut Zone,
    ) {
        (*this).isolate_ = isolate;
        (*this).call_origin_ = call_origin;
        _ = DisallowGarbageCollection::new();
        (*this).bytecode_object_ = bytecode;
        (*this).bytecode_ = ToInstructionVector(bytecode, (*this).no_gc_).to_Vector_const_Instruction_Instruction();
        (*this).register_count_per_match_ = register_count_per_match;
        (*this).quantifier_count_ = 0;
        (*this).input_object_ = input;
        (*this).input_ = ToCharacterVector_u8(input, &raw const (*this).no_gc_);
        (*this).input_index_ = input_index;
        (*this).clock = 0;
        (*this).pc_last_input_index_ = base_Vector_LastInputIndex_04601::new(
            Zone::AllocateArray_LastInputIndex_5880(
                zone,
                *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                    &raw const (*bytecode.op_arrow()).base.base,
                )) as usize,
            ),
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*bytecode.op_arrow()).base.base,
            )) as usize,
        );
        (*this).active_threads_ = internal_ZoneList_InterpreterThread_1c8d5::new(0, zone);
        (*this).blocked_threads_ = internal_ZoneList_InterpreterThread_1c8d5::new(0, zone);
        (*this).register_array_allocator_ = RecyclingZoneAllocator_i32::new(zone);
        (*this).lookaround_match_index_array_allocator_ = optional_RecyclingZoneAllocator_i32::new(nullopt);
        (*this).lookaround_clock_array_allocator_ = optional_RecyclingZoneAllocator_usize::new(nullopt);
        (*this).quantifier_array_allocator_ = optional_RecyclingZoneAllocator_usize::new(nullopt);
        (*this).capture_clock_array_allocator_ = optional_RecyclingZoneAllocator_usize::new(nullopt);
        (*this).best_match_thread_ = __Cr_optional_InterpreterThread_2d018::new(nullopt);
        (*this).lookarounds_ = internal_ZoneList_LookaroundInfo_19102::new(0, zone);
        (*this).lookaround_table_ = optional_ZoneVector_ZoneVector_bool::new(nullopt);
        (*this).lookbehind_table_ = optional_ZoneList_bool::new(nullopt);
        (*this).only_captureless_lookbehinds_ = true;
        (*this).reverse_ = false;
        (*this).current_lookaround_ = -1;
        (*this).filter_groups_pc_ = optional_i32::__Cr_new_nullopt_t_c84d6(nullopt);
        (*this).zone_ = zone;
        // Iterate over the bytecode to find the PC of the filtering
        // instructions and lookarounds, and the number of quantifiers.
        let mut lookaround = __Cr_optional_LookaroundInfo_ac62e::new();
        let mut in_lookaround: bool = false;
        let mut lookaround_index: i32 = 0;
        let mut i: i32 = 0;
        while i < (*this).bytecode_.length().wrapping_sub(1) {
            let inst: *const Instruction = (*this).bytecode_.op_index(i as usize);
            if (*inst).opcode == Instruction::START_LOOKAROUND {
                in_lookaround = true;
                // Stores the partial information for a lookaround. The rest will be
                // determined upon reaching a `WRITE_LOOKAROUND_TABLE` instruction.
                lookaround_index = (*(*inst).payload.lookaround()).index() as i32;
                __Cr_optional_LookaroundInfo_ac62e::op_assign_LookaroundInfo_0(
                    &raw mut lookaround,
                    NfaInterpreter_u8_LookaroundInfo {
                        match_pc: i,
                        capture_pc: -1,
                        type_: (*(*inst).payload.lookaround()).type_(),
                    },
                );
                if (*(*inst).payload.lookaround()).type_() as i32 == Lookaround::LOOKAHEAD as i32 {
                    (*this).only_captureless_lookbehinds_ = false;
                }
            }
            if (*inst).opcode == Instruction::SET_REGISTER_TO_CP && in_lookaround {
                (*this).only_captureless_lookbehinds_ = false;
            }
            if (*inst).opcode == Instruction::WRITE_LOOKAROUND_TABLE {
                // Fills the current lookaround data.
                (*__Cr_optional_LookaroundInfo_ac62e::op_arrow(&raw mut lookaround)).capture_pc = i.wrapping_add(1);
                // Since the lookarounds are not in order in the `lookarounds_` array,
                // we first fill it until it has the correct size.
                while internal_ZoneList_LookaroundInfo_19102::length(&raw const (*this).lookarounds_)
                    <= lookaround_index
                {
                    internal_ZoneList_LookaroundInfo_19102::Add(
                        &raw mut (*this).lookarounds_,
                        &NfaInterpreter_u8_LookaroundInfo {
                            match_pc: -1,
                            capture_pc: -1,
                            type_: Lookaround::LOOKBEHIND,
                        },
                        (*this).zone_,
                    );
                }
                internal_ZoneList_LookaroundInfo_19102::Set(
                    &raw mut (*this).lookarounds_,
                    lookaround_index,
                    *__Cr_optional_LookaroundInfo_ac62e::op_deref(&raw mut lookaround),
                );
                lookaround = __Cr_optional_LookaroundInfo_ac62e::new();
            }
            if (*inst).opcode == Instruction::END_LOOKAROUND {
                in_lookaround = false;
            }
            // The first `FILTER_*` instruction encountered is the start of the
            // `FILTER_*` section.
            if !(*this).filter_groups_pc_.base.base.base.base.base.__Cr_has_value_const_aec2f()
                && Instruction::IsFilter(*inst)
            {
                (*this).filter_groups_pc_ = optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(i);
            }
            if (*inst).opcode == Instruction::SET_QUANTIFIER_TO_CLOCK {
                (*this).quantifier_count_ =
                    (*this).quantifier_count_.max((*(*inst).payload.quantifier_id()).wrapping_add(1));
            }
            i = i.wrapping_add(1);
        }
        // Iniitializes the lookaround truth table and required allocators.
        if (*this).only_captureless_lookbehinds_ {
            optional_ZoneList_bool::emplace_i32_Zone_ptr_ref_0(
                &raw mut (*this).lookbehind_table_,
                &mut internal_ZoneList_LookaroundInfo_19102::length(&raw const (*this).lookarounds_),
                &raw mut (*this).zone_,
            );
            ZoneList_bool::AddBlock(
                optional_ZoneList_bool::op_arrow(&raw mut (*this).lookbehind_table_),
                false,
                internal_ZoneList_LookaroundInfo_19102::length(&raw const (*this).lookarounds_),
                (*this).zone_,
            );
        } else {
            optional_RecyclingZoneAllocator_usize::emplace_Zone_ptr_ref_0(
                &raw mut (*this).lookaround_clock_array_allocator_,
                &raw mut (*this).zone_,
            );
            optional_RecyclingZoneAllocator_i32::emplace_Zone_ptr_ref_0(
                &raw mut (*this).lookaround_match_index_array_allocator_,
                &raw mut (*this).zone_,
            );
            optional_ZoneVector_ZoneVector_bool::emplace_Zone_ptr_ref_0(
                &raw mut (*this).lookaround_table_,
                &raw mut (*this).zone_,
            );
            let mut i: i32 =
                internal_ZoneList_LookaroundInfo_19102::length(&raw const (*this).lookarounds_).wrapping_sub(1);
            while i >= 0 {
                ZoneVector_ZoneVector_bool::emplace_back_i32_Zone_ptr_ref(
                    optional_ZoneVector_ZoneVector_bool::op_arrow(&raw mut (*this).lookaround_table_),
                    &mut (*this).input_.length().wrapping_add(1),
                    &raw mut (*this).zone_,
                );
                i = i.wrapping_sub(1);
            }
        }
        // Precomputes the memory consumption of a single thread, to be used by
        // `CheckMemoryConsumption()`.
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            optional_RecyclingZoneAllocator_usize::emplace_Zone_ptr_ref_0(
                &raw mut (*this).quantifier_array_allocator_,
                &raw mut (*this).zone_,
            );
            optional_RecyclingZoneAllocator_usize::emplace_Zone_ptr_ref_0(
                &raw mut (*this).capture_clock_array_allocator_,
                &raw mut (*this).zone_,
            );
            (*this).memory_consumption_per_thread_ = ((*this).register_count_per_match_ as usize)
                .wrapping_mul(size_of::<i32>())
                .wrapping_add(((*this).quantifier_count_ as usize).wrapping_mul(size_of::<usize>()))
                .wrapping_add(((*this).register_count_per_match_ as usize).wrapping_mul(size_of::<usize>()))
                .wrapping_add(
                    (internal_ZoneList_LookaroundInfo_19102::length(&raw const (*this).lookarounds_) as usize)
                        .wrapping_mul(size_of::<usize>()),
                )
                .wrapping_add(
                    (internal_ZoneList_LookaroundInfo_19102::length(&raw const (*this).lookarounds_) as usize)
                        .wrapping_mul(size_of::<i32>()),
                )
                .wrapping_add(size_of::<NfaInterpreter_u8_InterpreterThread>());
        }
        fill_98c3(
            (*this).pc_last_input_index_.begin(),
            (*this).pc_last_input_index_.end(),
            &NfaInterpreter_u8_LastInputIndex::new(),
        );
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        call_origin: RegExp_CallOrigin,
        bytecode: Tagged_TrustedByteArray,
        register_count_per_match: i32,
        input: Tagged_String_,
        input_index: i32,
        zone: *mut Zone,
    ) {
        (*this).isolate_ = isolate;
        (*this).call_origin_ = call_origin;
        _ = DisallowGarbageCollection::new();
        (*this).bytecode_object_ = bytecode;
        (*this).bytecode_ = ToInstructionVector(bytecode, (*this).no_gc_).to_Vector_const_Instruction_Instruction();
        (*this).register_count_per_match_ = register_count_per_match;
        (*this).quantifier_count_ = 0;
        (*this).input_object_ = input;
        (*this).input_ = ToCharacterVector_u16(input, &raw const (*this).no_gc_);
        (*this).input_index_ = input_index;
        (*this).clock = 0;
        (*this).pc_last_input_index_ = base_Vector_LastInputIndex_d4056::new(
            Zone::AllocateArray_LastInputIndex_9f0b(
                zone,
                *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                    &raw const (*bytecode.op_arrow()).base.base,
                )) as usize,
            ),
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*bytecode.op_arrow()).base.base,
            )) as usize,
        );
        (*this).active_threads_ = internal_ZoneList_InterpreterThread_de46f::new(0, zone);
        (*this).blocked_threads_ = internal_ZoneList_InterpreterThread_de46f::new(0, zone);
        (*this).register_array_allocator_ = RecyclingZoneAllocator_i32::new(zone);
        (*this).lookaround_match_index_array_allocator_ = optional_RecyclingZoneAllocator_i32::new(nullopt);
        (*this).lookaround_clock_array_allocator_ = optional_RecyclingZoneAllocator_usize::new(nullopt);
        (*this).quantifier_array_allocator_ = optional_RecyclingZoneAllocator_usize::new(nullopt);
        (*this).capture_clock_array_allocator_ = optional_RecyclingZoneAllocator_usize::new(nullopt);
        (*this).best_match_thread_ = __Cr_optional_InterpreterThread_81481::new(nullopt);
        (*this).lookarounds_ = internal_ZoneList_LookaroundInfo_3d639::new(0, zone);
        (*this).lookaround_table_ = optional_ZoneVector_ZoneVector_bool::new(nullopt);
        (*this).lookbehind_table_ = optional_ZoneList_bool::new(nullopt);
        (*this).only_captureless_lookbehinds_ = true;
        (*this).reverse_ = false;
        (*this).current_lookaround_ = -1;
        (*this).filter_groups_pc_ = optional_i32::__Cr_new_nullopt_t_c84d6(nullopt);
        (*this).zone_ = zone;
        // Iterate over the bytecode to find the PC of the filtering
        // instructions and lookarounds, and the number of quantifiers.
        let mut lookaround = __Cr_optional_LookaroundInfo_8377d::new();
        let mut in_lookaround: bool = false;
        let mut lookaround_index: i32 = 0;
        let mut i: i32 = 0;
        while i < (*this).bytecode_.length().wrapping_sub(1) {
            let inst: *const Instruction = (*this).bytecode_.op_index(i as usize);
            if (*inst).opcode == Instruction::START_LOOKAROUND {
                in_lookaround = true;
                // Stores the partial information for a lookaround. The rest will be
                // determined upon reaching a `WRITE_LOOKAROUND_TABLE` instruction.
                lookaround_index = (*(*inst).payload.lookaround()).index() as i32;
                __Cr_optional_LookaroundInfo_8377d::op_assign_LookaroundInfo_0(
                    &raw mut lookaround,
                    NfaInterpreter_u16_LookaroundInfo {
                        match_pc: i,
                        capture_pc: -1,
                        type_: (*(*inst).payload.lookaround()).type_(),
                    },
                );
                if (*(*inst).payload.lookaround()).type_() as i32 == Lookaround::LOOKAHEAD as i32 {
                    (*this).only_captureless_lookbehinds_ = false;
                }
            }
            if (*inst).opcode == Instruction::SET_REGISTER_TO_CP && in_lookaround {
                (*this).only_captureless_lookbehinds_ = false;
            }
            if (*inst).opcode == Instruction::WRITE_LOOKAROUND_TABLE {
                // Fills the current lookaround data.
                (*__Cr_optional_LookaroundInfo_8377d::op_arrow(&raw mut lookaround)).capture_pc = i.wrapping_add(1);
                // Since the lookarounds are not in order in the `lookarounds_` array,
                // we first fill it until it has the correct size.
                while internal_ZoneList_LookaroundInfo_3d639::length(&raw const (*this).lookarounds_)
                    <= lookaround_index
                {
                    internal_ZoneList_LookaroundInfo_3d639::Add(
                        &raw mut (*this).lookarounds_,
                        &NfaInterpreter_u16_LookaroundInfo {
                            match_pc: -1,
                            capture_pc: -1,
                            type_: Lookaround::LOOKBEHIND,
                        },
                        (*this).zone_,
                    );
                }
                internal_ZoneList_LookaroundInfo_3d639::Set(
                    &raw mut (*this).lookarounds_,
                    lookaround_index,
                    *__Cr_optional_LookaroundInfo_8377d::op_deref(&raw mut lookaround),
                );
                lookaround = __Cr_optional_LookaroundInfo_8377d::new();
            }
            if (*inst).opcode == Instruction::END_LOOKAROUND {
                in_lookaround = false;
            }
            // The first `FILTER_*` instruction encountered is the start of the
            // `FILTER_*` section.
            if !(*this).filter_groups_pc_.base.base.base.base.base.__Cr_has_value_const_aec2f()
                && Instruction::IsFilter(*inst)
            {
                (*this).filter_groups_pc_ = optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(i);
            }
            if (*inst).opcode == Instruction::SET_QUANTIFIER_TO_CLOCK {
                (*this).quantifier_count_ =
                    (*this).quantifier_count_.max((*(*inst).payload.quantifier_id()).wrapping_add(1));
            }
            i = i.wrapping_add(1);
        }
        // Iniitializes the lookaround truth table and required allocators.
        if (*this).only_captureless_lookbehinds_ {
            optional_ZoneList_bool::emplace_i32_Zone_ptr_ref_0(
                &raw mut (*this).lookbehind_table_,
                &mut internal_ZoneList_LookaroundInfo_3d639::length(&raw const (*this).lookarounds_),
                &raw mut (*this).zone_,
            );
            ZoneList_bool::AddBlock(
                optional_ZoneList_bool::op_arrow(&raw mut (*this).lookbehind_table_),
                false,
                internal_ZoneList_LookaroundInfo_3d639::length(&raw const (*this).lookarounds_),
                (*this).zone_,
            );
        } else {
            optional_RecyclingZoneAllocator_usize::emplace_Zone_ptr_ref_0(
                &raw mut (*this).lookaround_clock_array_allocator_,
                &raw mut (*this).zone_,
            );
            optional_RecyclingZoneAllocator_i32::emplace_Zone_ptr_ref_0(
                &raw mut (*this).lookaround_match_index_array_allocator_,
                &raw mut (*this).zone_,
            );
            optional_ZoneVector_ZoneVector_bool::emplace_Zone_ptr_ref_0(
                &raw mut (*this).lookaround_table_,
                &raw mut (*this).zone_,
            );
            let mut i: i32 =
                internal_ZoneList_LookaroundInfo_3d639::length(&raw const (*this).lookarounds_).wrapping_sub(1);
            while i >= 0 {
                ZoneVector_ZoneVector_bool::emplace_back_i32_Zone_ptr_ref(
                    optional_ZoneVector_ZoneVector_bool::op_arrow(&raw mut (*this).lookaround_table_),
                    &mut (*this).input_.length().wrapping_add(1),
                    &raw mut (*this).zone_,
                );
                i = i.wrapping_sub(1);
            }
        }
        // Precomputes the memory consumption of a single thread, to be used by
        // `CheckMemoryConsumption()`.
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            optional_RecyclingZoneAllocator_usize::emplace_Zone_ptr_ref_0(
                &raw mut (*this).quantifier_array_allocator_,
                &raw mut (*this).zone_,
            );
            optional_RecyclingZoneAllocator_usize::emplace_Zone_ptr_ref_0(
                &raw mut (*this).capture_clock_array_allocator_,
                &raw mut (*this).zone_,
            );
            (*this).memory_consumption_per_thread_ = ((*this).register_count_per_match_ as usize)
                .wrapping_mul(size_of::<i32>())
                .wrapping_add(((*this).quantifier_count_ as usize).wrapping_mul(size_of::<usize>()))
                .wrapping_add(((*this).register_count_per_match_ as usize).wrapping_mul(size_of::<usize>()))
                .wrapping_add(
                    (internal_ZoneList_LookaroundInfo_3d639::length(&raw const (*this).lookarounds_) as usize)
                        .wrapping_mul(size_of::<usize>()),
                )
                .wrapping_add(
                    (internal_ZoneList_LookaroundInfo_3d639::length(&raw const (*this).lookarounds_) as usize)
                        .wrapping_mul(size_of::<i32>()),
                )
                .wrapping_add(size_of::<NfaInterpreter_u16_InterpreterThread>());
        }
        fill_0a2b(
            (*this).pc_last_input_index_.begin(),
            (*this).pc_last_input_index_.end(),
            &NfaInterpreter_u16_LastInputIndex::new(),
        );
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn FindMatches(this: *mut Self, mut output_registers: *mut i32, output_register_count: i32) -> i32 {
        let max_match_num: i32 = rt::div(output_register_count, (*this).register_count_per_match_);
        if !(*this).only_captureless_lookbehinds_ {
            let mut err_code = Self::FillLookaroundTable(this);
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
        }
        let mut match_num: i32 = 0;
        while match_num != max_match_num {
            let mut err_code = Self::FindNextMatch(this);
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
            if !Self::FoundMatch(this) {
                break;
            }
            let mut registers = Vector_i32::new();
            err_code = Self::GetFilteredRegisters(
                this,
                *__Cr_optional_InterpreterThread_2d018::op_deref(&raw mut (*this).best_match_thread_),
                &raw mut registers,
            );
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
            output_registers = copy_i32_ptr_i32_ptr(registers.begin(), registers.end(), output_registers);
            match_num = match_num.wrapping_add(1);
            let match_begin = *registers.op_index(0);
            let match_end = *registers.op_index(1);
            let match_length: i32 = match_end.wrapping_sub(match_begin);
            if match_length != 0 {
                Self::SetInputIndex(this, match_end);
            } else if match_end == (*this).input_.length() {
                // Zero-length match, input exhausted.
                Self::SetInputIndex(this, match_end);
                break;
            } else {
                // Zero-length match, more input.  We don't want to report more matches
                // here endlessly, so we advance by 1.
                Self::SetInputIndex(this, match_end.wrapping_add(1));
                // TODO(mbid,v8:10765): If we're in unicode mode, we have to advance to
                // the next codepoint, not to the next code unit. See also
                // `Utils::AdvanceStringIndex`.
            }
        }
        match_num
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn FindMatches(this: *mut Self, mut output_registers: *mut i32, output_register_count: i32) -> i32 {
        let max_match_num: i32 = rt::div(output_register_count, (*this).register_count_per_match_);
        if !(*this).only_captureless_lookbehinds_ {
            let mut err_code = Self::FillLookaroundTable(this);
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
        }
        let mut match_num: i32 = 0;
        while match_num != max_match_num {
            let mut err_code = Self::FindNextMatch(this);
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
            if !Self::FoundMatch(this) {
                break;
            }
            let mut registers = Vector_i32::new();
            err_code = Self::GetFilteredRegisters(
                this,
                *__Cr_optional_InterpreterThread_81481::op_deref(&raw mut (*this).best_match_thread_),
                &raw mut registers,
            );
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
            output_registers = copy_i32_ptr_i32_ptr(registers.begin(), registers.end(), output_registers);
            match_num = match_num.wrapping_add(1);
            let match_begin = *registers.op_index(0);
            let match_end = *registers.op_index(1);
            let match_length: i32 = match_end.wrapping_sub(match_begin);
            if match_length != 0 {
                Self::SetInputIndex(this, match_end);
            } else if match_end == (*this).input_.length() {
                // Zero-length match, input exhausted.
                Self::SetInputIndex(this, match_end);
                break;
            } else {
                // Zero-length match, more input.  We don't want to report more matches
                // here endlessly, so we advance by 1.
                Self::SetInputIndex(this, match_end.wrapping_add(1));
                // TODO(mbid,v8:10765): If we're in unicode mode, we have to advance to
                // the next codepoint, not to the next code unit. See also
                // `Utils::AdvanceStringIndex`.
            }
        }
        match_num
    }
}

// The state of a "thread" executing experimental regexp bytecode.  (Not to
// be confused with an OS thread.)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NfaInterpreter_u8_InterpreterThread {
    // This thread's program counter, i.e. the index within `bytecode_` of the
    // next instruction to be executed.
    pub pc: i32,
    // Pointer to the array of registers, which is always size
    // `register_count_per_match_`.  Should be deallocated with
    // `register_array_allocator_`.
    pub register_array_begin: *mut i32,
    // Pointer to an array containing the input index when the thread did match
    // a lookaround. Should be deallocated with
    // `lookaround_match_index_array_allocator_`.
    pub lookaround_match_index_array_begin: *mut i32,
    // Pointer to an array containing the clock when the
    // register/quantifier/lookaround was last saved.  Should be deallocated
    // with, respectively, `quantifier_array_allocator_`,
    // `capture_clock_array_allocator_` and `lookaround_clock_array_allocator_`.
    pub quantifier_clock_array_begin: *mut usize,
    pub captures_clock_array_begin: *mut usize,
    pub lookaround_clock_array_begin: *mut usize,
    // Describe whether the thread consumed a character since it last entered a
    // quantifier. Since quantifier iterations that match the empty string are
    // not allowed, we need to distinguish threads that are allowed to exit a
    // quantifier iteration from those that are not.
    pub consumed_since_last_quantifier: NfaInterpreter_u8_InterpreterThread_ConsumedCharacter,
}

impl NfaInterpreter_u8_InterpreterThread {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).pc = (*p1).pc;
        (*this).register_array_begin = (*p1).register_array_begin;
        (*this).lookaround_match_index_array_begin = (*p1).lookaround_match_index_array_begin;
        (*this).quantifier_clock_array_begin = (*p1).quantifier_clock_array_begin;
        (*this).captures_clock_array_begin = (*p1).captures_clock_array_begin;
        (*this).lookaround_clock_array_begin = (*p1).lookaround_clock_array_begin;
        (*this).consumed_since_last_quantifier = (*p1).consumed_since_last_quantifier;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NfaInterpreter_u16_InterpreterThread {
    // This thread's program counter, i.e. the index within `bytecode_` of the
    // next instruction to be executed.
    pub pc: i32,
    // Pointer to the array of registers, which is always size
    // `register_count_per_match_`.  Should be deallocated with
    // `register_array_allocator_`.
    pub register_array_begin: *mut i32,
    // Pointer to an array containing the input index when the thread did match
    // a lookaround. Should be deallocated with
    // `lookaround_match_index_array_allocator_`.
    pub lookaround_match_index_array_begin: *mut i32,
    // Pointer to an array containing the clock when the
    // register/quantifier/lookaround was last saved.  Should be deallocated
    // with, respectively, `quantifier_array_allocator_`,
    // `capture_clock_array_allocator_` and `lookaround_clock_array_allocator_`.
    pub quantifier_clock_array_begin: *mut usize,
    pub captures_clock_array_begin: *mut usize,
    pub lookaround_clock_array_begin: *mut usize,
    // Describe whether the thread consumed a character since it last entered a
    // quantifier. Since quantifier iterations that match the empty string are
    // not allowed, we need to distinguish threads that are allowed to exit a
    // quantifier iteration from those that are not.
    pub consumed_since_last_quantifier: NfaInterpreter_u16_InterpreterThread_ConsumedCharacter,
}

impl NfaInterpreter_u16_InterpreterThread {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).pc = (*p1).pc;
        (*this).register_array_begin = (*p1).register_array_begin;
        (*this).lookaround_match_index_array_begin = (*p1).lookaround_match_index_array_begin;
        (*this).quantifier_clock_array_begin = (*p1).quantifier_clock_array_begin;
        (*this).captures_clock_array_begin = (*p1).captures_clock_array_begin;
        (*this).lookaround_clock_array_begin = (*p1).lookaround_clock_array_begin;
        (*this).consumed_since_last_quantifier = (*p1).consumed_since_last_quantifier;
        this
    }
}

pub type NfaInterpreter_u8_InterpreterThread_ConsumedCharacter = i32;
pub mod nfa_interpreter_u8_interpreter_thread_consumed_character {
    pub const DidConsume: i32 = 0;
    pub const DidNotConsume: i32 = 1;
}

pub type NfaInterpreter_u16_InterpreterThread_ConsumedCharacter = i32;
pub mod nfa_interpreter_u16_interpreter_thread_consumed_character {
    pub const DidConsume: i32 = 0;
    pub const DidNotConsume: i32 = 1;
}

impl NfaInterpreter_u8_InterpreterThread {
    #[inline]
    pub unsafe fn new(
        pc: i32,
        register_array_begin: *mut i32,
        lookaround_match_index_array_begin: *mut i32,
        quantifier_clock_array_begin: *mut usize,
        capture_clock_array_begin: *mut usize,
        lookaround_clock_array_begin: *mut usize,
        consumed_since_last_quantifier: NfaInterpreter_u8_InterpreterThread_ConsumedCharacter,
    ) -> Self {
        Self {
            pc,
            register_array_begin,
            lookaround_match_index_array_begin,
            quantifier_clock_array_begin,
            captures_clock_array_begin: capture_clock_array_begin,
            lookaround_clock_array_begin,
            consumed_since_last_quantifier,
        }
    }
}

impl NfaInterpreter_u16_InterpreterThread {
    #[inline]
    pub unsafe fn new(
        pc: i32,
        register_array_begin: *mut i32,
        lookaround_match_index_array_begin: *mut i32,
        quantifier_clock_array_begin: *mut usize,
        capture_clock_array_begin: *mut usize,
        lookaround_clock_array_begin: *mut usize,
        consumed_since_last_quantifier: NfaInterpreter_u16_InterpreterThread_ConsumedCharacter,
    ) -> Self {
        Self {
            pc,
            register_array_begin,
            lookaround_match_index_array_begin,
            quantifier_clock_array_begin,
            captures_clock_array_begin: capture_clock_array_begin,
            lookaround_clock_array_begin,
            consumed_since_last_quantifier,
        }
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn FillLookaroundTable(this: *mut Self) -> i32 {
        if internal_ZoneList_LookaroundInfo_19102::is_empty(&raw const (*this).lookarounds_) {
            return RegExp::kInternalRegExpSuccess;
        }
        fill_98c3(
            (*this).pc_last_input_index_.begin(),
            (*this).pc_last_input_index_.end(),
            &NfaInterpreter_u8_LastInputIndex::new(),
        );
        let old_input_index = (*this).input_index_;
        let mut i: i32 =
            internal_ZoneList_LookaroundInfo_19102::length(&raw const (*this).lookarounds_).wrapping_sub(1);
        while i >= 0 {
            // Clean up left-over data from last iteration.
            for t in rt::values(
                internal_ZoneList_InterpreterThread_1c8d5::begin(&raw mut (*this).blocked_threads_),
                internal_ZoneList_InterpreterThread_1c8d5::end(&raw mut (*this).blocked_threads_),
            ) {
                Self::DestroyThread(this, t);
            }
            internal_ZoneList_InterpreterThread_1c8d5::Rewind(&raw mut (*this).blocked_threads_, 0);
            for t in rt::values(
                internal_ZoneList_InterpreterThread_1c8d5::begin(&raw mut (*this).active_threads_),
                internal_ZoneList_InterpreterThread_1c8d5::end(&raw mut (*this).active_threads_),
            ) {
                Self::DestroyThread(this, t);
            }
            internal_ZoneList_InterpreterThread_1c8d5::Rewind(&raw mut (*this).active_threads_, 0);
            (*this).current_lookaround_ = i;
            (*this).reverse_ = (*internal_ZoneList_LookaroundInfo_19102::at(&raw const (*this).lookarounds_, i)).type_
                as i32
                == Lookaround::LOOKAHEAD as i32;
            (*this).input_index_ = if (*this).reverse_ { (*this).input_.length() } else { 0 };
            internal_ZoneList_InterpreterThread_1c8d5::Add(
                &raw mut (*this).active_threads_,
                &Self::NewEmptyThread(
                    this,
                    (*internal_ZoneList_LookaroundInfo_19102::at(&raw const (*this).lookarounds_, i)).match_pc,
                ),
                (*this).zone_,
            );
            let err_code = Self::RunActiveThreadsToEnd(this);
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
            i = i.wrapping_sub(1);
        }
        (*this).reverse_ = false;
        (*this).current_lookaround_ = -1;
        (*this).input_index_ = old_input_index;
        RegExp::kInternalRegExpSuccess
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn FillLookaroundTable(this: *mut Self) -> i32 {
        if internal_ZoneList_LookaroundInfo_3d639::is_empty(&raw const (*this).lookarounds_) {
            return RegExp::kInternalRegExpSuccess;
        }
        fill_0a2b(
            (*this).pc_last_input_index_.begin(),
            (*this).pc_last_input_index_.end(),
            &NfaInterpreter_u16_LastInputIndex::new(),
        );
        let old_input_index = (*this).input_index_;
        let mut i: i32 =
            internal_ZoneList_LookaroundInfo_3d639::length(&raw const (*this).lookarounds_).wrapping_sub(1);
        while i >= 0 {
            // Clean up left-over data from last iteration.
            for t in rt::values(
                internal_ZoneList_InterpreterThread_de46f::begin(&raw mut (*this).blocked_threads_),
                internal_ZoneList_InterpreterThread_de46f::end(&raw mut (*this).blocked_threads_),
            ) {
                Self::DestroyThread(this, t);
            }
            internal_ZoneList_InterpreterThread_de46f::Rewind(&raw mut (*this).blocked_threads_, 0);
            for t in rt::values(
                internal_ZoneList_InterpreterThread_de46f::begin(&raw mut (*this).active_threads_),
                internal_ZoneList_InterpreterThread_de46f::end(&raw mut (*this).active_threads_),
            ) {
                Self::DestroyThread(this, t);
            }
            internal_ZoneList_InterpreterThread_de46f::Rewind(&raw mut (*this).active_threads_, 0);
            (*this).current_lookaround_ = i;
            (*this).reverse_ = (*internal_ZoneList_LookaroundInfo_3d639::at(&raw const (*this).lookarounds_, i)).type_
                as i32
                == Lookaround::LOOKAHEAD as i32;
            (*this).input_index_ = if (*this).reverse_ { (*this).input_.length() } else { 0 };
            internal_ZoneList_InterpreterThread_de46f::Add(
                &raw mut (*this).active_threads_,
                &Self::NewEmptyThread(
                    this,
                    (*internal_ZoneList_LookaroundInfo_3d639::at(&raw const (*this).lookarounds_, i)).match_pc,
                ),
                (*this).zone_,
            );
            let err_code = Self::RunActiveThreadsToEnd(this);
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
            i = i.wrapping_sub(1);
        }
        (*this).reverse_ = false;
        (*this).current_lookaround_ = -1;
        (*this).input_index_ = old_input_index;
        RegExp::kInternalRegExpSuccess
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn FillLookaroundCaptures(
        this: *mut Self,
        main_thread: *mut NfaInterpreter_u8_InterpreterThread,
    ) -> i32 {
        if internal_ZoneList_LookaroundInfo_19102::is_empty(&raw const (*this).lookarounds_) {
            return RegExp::kInternalRegExpSuccess;
        }
        // We need to capture the lookarounds from parents to childrens, since we
        // need the index on which the lookaround was matched, and those indexes are
        // computed when the parent expression is captured.
        let mut i: i32 = 0;
        while i < internal_ZoneList_LookaroundInfo_19102::length(&raw const (*this).lookarounds_) {
            'next: {
                if *Self::GetLookaroundMatchIndexArray(this, *main_thread).op_index(i as usize)
                    == kUndefinedMatchIndexValue
                {
                    break 'next;
                }
                let lookaround: *mut NfaInterpreter_u8_LookaroundInfo =
                    internal_ZoneList_LookaroundInfo_19102::op_index(&raw const (*this).lookarounds_, i);
                fill_98c3(
                    (*this).pc_last_input_index_.begin(),
                    (*this).pc_last_input_index_.end(),
                    &NfaInterpreter_u8_LastInputIndex::new(),
                );
                // Clean up left-over data from last iteration.
                for t in rt::values(
                    internal_ZoneList_InterpreterThread_1c8d5::begin(&raw mut (*this).blocked_threads_),
                    internal_ZoneList_InterpreterThread_1c8d5::end(&raw mut (*this).blocked_threads_),
                ) {
                    Self::DestroyThread(this, t);
                }
                internal_ZoneList_InterpreterThread_1c8d5::Rewind(&raw mut (*this).blocked_threads_, 0);
                for t in rt::values(
                    internal_ZoneList_InterpreterThread_1c8d5::begin(&raw mut (*this).active_threads_),
                    internal_ZoneList_InterpreterThread_1c8d5::end(&raw mut (*this).active_threads_),
                ) {
                    Self::DestroyThread(this, t);
                }
                internal_ZoneList_InterpreterThread_1c8d5::Rewind(&raw mut (*this).active_threads_, 0);
                __Cr_optional_InterpreterThread_2d018::op_assign(&raw mut (*this).best_match_thread_, nullopt);
                (*this).reverse_ = (*lookaround).type_ as i32 == Lookaround::LOOKBEHIND as i32;
                (*this).input_index_ = *Self::GetLookaroundMatchIndexArray(this, *main_thread).op_index(i as usize);
                // We reuse the same thread as initial thread, to avoid having to merge
                // the new `best_match_thread_` with the previous results.
                (*main_thread).pc = (*lookaround).capture_pc;
                (*main_thread).consumed_since_last_quantifier =
                    nfa_interpreter_u8_interpreter_thread_consumed_character::DidConsume;
                internal_ZoneList_InterpreterThread_1c8d5::Add(
                    &raw mut (*this).active_threads_,
                    main_thread,
                    (*this).zone_,
                );
                let err_code = Self::RunActiveThreadsToEnd(this);
                if err_code != RegExp::kInternalRegExpSuccess {
                    return err_code;
                }
                NfaInterpreter_u8_InterpreterThread::op_assign(
                    main_thread,
                    __Cr_optional_InterpreterThread_2d018::op_deref(&raw mut (*this).best_match_thread_),
                );
            }
            i = i.wrapping_add(1);
        }
        RegExp::kInternalRegExpSuccess
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn FillLookaroundCaptures(
        this: *mut Self,
        main_thread: *mut NfaInterpreter_u16_InterpreterThread,
    ) -> i32 {
        if internal_ZoneList_LookaroundInfo_3d639::is_empty(&raw const (*this).lookarounds_) {
            return RegExp::kInternalRegExpSuccess;
        }
        // We need to capture the lookarounds from parents to childrens, since we
        // need the index on which the lookaround was matched, and those indexes are
        // computed when the parent expression is captured.
        let mut i: i32 = 0;
        while i < internal_ZoneList_LookaroundInfo_3d639::length(&raw const (*this).lookarounds_) {
            'next: {
                if *Self::GetLookaroundMatchIndexArray(this, *main_thread).op_index(i as usize)
                    == kUndefinedMatchIndexValue
                {
                    break 'next;
                }
                let lookaround: *mut NfaInterpreter_u16_LookaroundInfo =
                    internal_ZoneList_LookaroundInfo_3d639::op_index(&raw const (*this).lookarounds_, i);
                fill_0a2b(
                    (*this).pc_last_input_index_.begin(),
                    (*this).pc_last_input_index_.end(),
                    &NfaInterpreter_u16_LastInputIndex::new(),
                );
                // Clean up left-over data from last iteration.
                for t in rt::values(
                    internal_ZoneList_InterpreterThread_de46f::begin(&raw mut (*this).blocked_threads_),
                    internal_ZoneList_InterpreterThread_de46f::end(&raw mut (*this).blocked_threads_),
                ) {
                    Self::DestroyThread(this, t);
                }
                internal_ZoneList_InterpreterThread_de46f::Rewind(&raw mut (*this).blocked_threads_, 0);
                for t in rt::values(
                    internal_ZoneList_InterpreterThread_de46f::begin(&raw mut (*this).active_threads_),
                    internal_ZoneList_InterpreterThread_de46f::end(&raw mut (*this).active_threads_),
                ) {
                    Self::DestroyThread(this, t);
                }
                internal_ZoneList_InterpreterThread_de46f::Rewind(&raw mut (*this).active_threads_, 0);
                __Cr_optional_InterpreterThread_81481::op_assign(&raw mut (*this).best_match_thread_, nullopt);
                (*this).reverse_ = (*lookaround).type_ as i32 == Lookaround::LOOKBEHIND as i32;
                (*this).input_index_ = *Self::GetLookaroundMatchIndexArray(this, *main_thread).op_index(i as usize);
                // We reuse the same thread as initial thread, to avoid having to merge
                // the new `best_match_thread_` with the previous results.
                (*main_thread).pc = (*lookaround).capture_pc;
                (*main_thread).consumed_since_last_quantifier =
                    nfa_interpreter_u16_interpreter_thread_consumed_character::DidConsume;
                internal_ZoneList_InterpreterThread_de46f::Add(
                    &raw mut (*this).active_threads_,
                    main_thread,
                    (*this).zone_,
                );
                let err_code = Self::RunActiveThreadsToEnd(this);
                if err_code != RegExp::kInternalRegExpSuccess {
                    return err_code;
                }
                NfaInterpreter_u16_InterpreterThread::op_assign(
                    main_thread,
                    __Cr_optional_InterpreterThread_81481::op_deref(&raw mut (*this).best_match_thread_),
                );
            }
            i = i.wrapping_add(1);
        }
        RegExp::kInternalRegExpSuccess
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn RunActiveThreadsToEnd(this: *mut Self) -> i32 {
        // Run the initial thread, potentially forking new threads, until every
        // thread is blocked without further input.
        let error_code = Self::RunActiveThreads(this);
        if error_code != RegExp::kInternalRegExpSuccess {
            return error_code;
        }
        // We stop if one of the following conditions hold:
        // - We have exhausted the entire input.
        // - We have found a match at some point, and there are no remaining
        //   threads with higher priority than the thread that produced the match.
        //   Threads with low priority have been aborted earlier, and the remaining
        //   threads are blocked here, so the latter simply means that
        //   `blocked_threads_` is empty.
        while if (*this).reverse_ {
            0 < (*this).input_index_ && (*this).input_index_ <= (*this).input_.length()
        } else {
            0 <= (*this).input_index_ && (*this).input_index_ < (*this).input_.length()
        } && !(Self::FoundMatch(this)
            && internal_ZoneList_InterpreterThread_1c8d5::is_empty(&raw const (*this).blocked_threads_))
        {
            if __optional_storage_base_ZoneList_bool::has_value(
                &raw const (*this).lookbehind_table_.base.base.base.base.base,
            ) {
                fill_bool_ptr_bool(
                    ZoneList_bool::begin(optional_ZoneList_bool::op_arrow(&raw mut (*this).lookbehind_table_)),
                    ZoneList_bool::end(optional_ZoneList_bool::op_arrow(&raw mut (*this).lookbehind_table_)),
                    &false,
                );
            }
            if (*this).reverse_ {
                (*this).input_index_ = (*this).input_index_.wrapping_sub(1);
            }
            let input_char = *(*this).input_.op_index((*this).input_index_ as usize) as u16;
            if !(*this).reverse_ {
                (*this).input_index_ = (*this).input_index_.wrapping_add(1);
            }
            if (*this).input_index_ % NfaInterpreter_u8_RunActiveThreadsToEnd_kTicksBetweenInterruptHandling == 0 {
                let err_code = Self::HandleInterrupts(this);
                if err_code != RegExp::kInternalRegExpSuccess {
                    return err_code;
                }
            }
            // We unblock all blocked_threads_ by feeding them the input char.
            Self::FlushBlockedThreads(this, input_char);
            // Run all threads until they block or accept.
            let error_code = Self::RunActiveThreads(this);
            if error_code != RegExp::kInternalRegExpSuccess {
                return error_code;
            }
        }
        RegExp::kInternalRegExpSuccess
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn RunActiveThreadsToEnd(this: *mut Self) -> i32 {
        // Run the initial thread, potentially forking new threads, until every
        // thread is blocked without further input.
        let error_code = Self::RunActiveThreads(this);
        if error_code != RegExp::kInternalRegExpSuccess {
            return error_code;
        }
        // We stop if one of the following conditions hold:
        // - We have exhausted the entire input.
        // - We have found a match at some point, and there are no remaining
        //   threads with higher priority than the thread that produced the match.
        //   Threads with low priority have been aborted earlier, and the remaining
        //   threads are blocked here, so the latter simply means that
        //   `blocked_threads_` is empty.
        while if (*this).reverse_ {
            0 < (*this).input_index_ && (*this).input_index_ <= (*this).input_.length()
        } else {
            0 <= (*this).input_index_ && (*this).input_index_ < (*this).input_.length()
        } && !(Self::FoundMatch(this)
            && internal_ZoneList_InterpreterThread_de46f::is_empty(&raw const (*this).blocked_threads_))
        {
            if __optional_storage_base_ZoneList_bool::has_value(
                &raw const (*this).lookbehind_table_.base.base.base.base.base,
            ) {
                fill_bool_ptr_bool(
                    ZoneList_bool::begin(optional_ZoneList_bool::op_arrow(&raw mut (*this).lookbehind_table_)),
                    ZoneList_bool::end(optional_ZoneList_bool::op_arrow(&raw mut (*this).lookbehind_table_)),
                    &false,
                );
            }
            if (*this).reverse_ {
                (*this).input_index_ = (*this).input_index_.wrapping_sub(1);
            }
            let input_char = *(*this).input_.op_index((*this).input_index_ as usize);
            if !(*this).reverse_ {
                (*this).input_index_ = (*this).input_index_.wrapping_add(1);
            }
            if (*this).input_index_ % NfaInterpreter_u16_RunActiveThreadsToEnd_kTicksBetweenInterruptHandling == 0 {
                let err_code = Self::HandleInterrupts(this);
                if err_code != RegExp::kInternalRegExpSuccess {
                    return err_code;
                }
            }
            // We unblock all blocked_threads_ by feeding them the input char.
            Self::FlushBlockedThreads(this, input_char);
            // Run all threads until they block or accept.
            let error_code = Self::RunActiveThreads(this);
            if error_code != RegExp::kInternalRegExpSuccess {
                return error_code;
            }
        }
        RegExp::kInternalRegExpSuccess
    }
}

pub const NfaInterpreter_u16_RunActiveThreadsToEnd_kTicksBetweenInterruptHandling: i32 = 64;

pub const NfaInterpreter_u8_RunActiveThreadsToEnd_kTicksBetweenInterruptHandling: i32 = 64;

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn HandleInterrupts(this: *mut Self) -> i32 {
        let mut check = StackLimitCheck::new((*this).isolate_);
        if (*this).call_origin_ == RegExp::kFromJs {
            // Direct calls from JavaScript can be interrupted in two ways:
            // 1. A real stack overflow, in which case we let the caller throw the
            //    exception.
            // 2. The stack guard was used to interrupt execution for another purpose,
            //    forcing the call through the runtime system.
            if StackLimitCheck::JsHasOverflowed(&raw const check, 0) {
                return RegExp::kInternalRegExpException;
            } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
                return RegExp::kInternalRegExpRetry;
            }
        } else {
            let _handles = rt::scoped(HandleScope::new((*this).isolate_));
            let bytecode_handle =
                DirectHandle_TrustedByteArray::new_Tagged_TrustedByteArray((*this).bytecode_object_, (*this).isolate_);
            let input_handle =
                DirectHandle_String_::new_Tagged_String__Isolate_ptr((*this).input_object_, (*this).isolate_);
            if StackLimitCheck::JsHasOverflowed(&raw const check, 0) {
                // We abort the interpreter now anyway, so gc can't invalidate any
                // pointers.
                Isolate::StackOverflow((*this).isolate_);
                return RegExp::kInternalRegExpException;
            } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
                // TODO(mbid): Is this really equivalent to whether the string is
                // one-byte or two-byte? A comment at the declaration of
                // IsOneByteRepresentationUnderneath says that this might fail for
                // external strings.
                let was_one_byte = String_::IsOneByteRepresentationUnderneath((*this).input_object_);
                let mut result = Tagged_Object::new();
                result = StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kAnyEffect,
                );
                if IsExceptionHole(result) {
                    return RegExp::kInternalRegExpException;
                }
                // If we changed between a LATIN1 and a UC16 string, we need to restart
                // regexp matching with the appropriate template instantiation of
                // RawMatch.
                if String_::IsOneByteRepresentationUnderneath(input_handle.op_deref()) != was_one_byte {
                    return RegExp::kInternalRegExpRetry;
                }
                // Update objects and pointers in case they have changed during gc.
                (*this).bytecode_object_ = bytecode_handle.op_deref();
                (*this).bytecode_ = ToInstructionVector((*this).bytecode_object_, (*this).no_gc_)
                    .to_Vector_const_Instruction_Instruction();
                (*this).input_object_ = input_handle.op_deref();
                (*this).input_ = ToCharacterVector_u8((*this).input_object_, &raw const (*this).no_gc_);
            }
        }
        RegExp::kInternalRegExpSuccess
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn HandleInterrupts(this: *mut Self) -> i32 {
        let mut check = StackLimitCheck::new((*this).isolate_);
        if (*this).call_origin_ == RegExp::kFromJs {
            // Direct calls from JavaScript can be interrupted in two ways:
            // 1. A real stack overflow, in which case we let the caller throw the
            //    exception.
            // 2. The stack guard was used to interrupt execution for another purpose,
            //    forcing the call through the runtime system.
            if StackLimitCheck::JsHasOverflowed(&raw const check, 0) {
                return RegExp::kInternalRegExpException;
            } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
                return RegExp::kInternalRegExpRetry;
            }
        } else {
            let _handles = rt::scoped(HandleScope::new((*this).isolate_));
            let bytecode_handle =
                DirectHandle_TrustedByteArray::new_Tagged_TrustedByteArray((*this).bytecode_object_, (*this).isolate_);
            let input_handle =
                DirectHandle_String_::new_Tagged_String__Isolate_ptr((*this).input_object_, (*this).isolate_);
            if StackLimitCheck::JsHasOverflowed(&raw const check, 0) {
                // We abort the interpreter now anyway, so gc can't invalidate any
                // pointers.
                Isolate::StackOverflow((*this).isolate_);
                return RegExp::kInternalRegExpException;
            } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
                // TODO(mbid): Is this really equivalent to whether the string is
                // one-byte or two-byte? A comment at the declaration of
                // IsOneByteRepresentationUnderneath says that this might fail for
                // external strings.
                let was_one_byte = String_::IsOneByteRepresentationUnderneath((*this).input_object_);
                let mut result = Tagged_Object::new();
                result = StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kAnyEffect,
                );
                if IsExceptionHole(result) {
                    return RegExp::kInternalRegExpException;
                }
                // If we changed between a LATIN1 and a UC16 string, we need to restart
                // regexp matching with the appropriate template instantiation of
                // RawMatch.
                if String_::IsOneByteRepresentationUnderneath(input_handle.op_deref()) != was_one_byte {
                    return RegExp::kInternalRegExpRetry;
                }
                // Update objects and pointers in case they have changed during gc.
                (*this).bytecode_object_ = bytecode_handle.op_deref();
                (*this).bytecode_ = ToInstructionVector((*this).bytecode_object_, (*this).no_gc_)
                    .to_Vector_const_Instruction_Instruction();
                (*this).input_object_ = input_handle.op_deref();
                (*this).input_ = ToCharacterVector_u16((*this).input_object_, &raw const (*this).no_gc_);
            }
        }
        RegExp::kInternalRegExpSuccess
    }
}

impl NfaInterpreter_u8 {
    // Change the current input index for future calls to `FindNextMatch`.
    #[inline]
    pub unsafe fn SetInputIndex(this: *mut Self, new_input_index: i32) { (*this).input_index_ = new_input_index; }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn SetInputIndex(this: *mut Self, new_input_index: i32) { (*this).input_index_ = new_input_index; }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn FindNextMatch(this: *mut Self) -> i32 {
        // TODO(mbid,v8:10765): Can we get around resetting `pc_last_input_index_`
        // here? As long as
        //
        //   pc_last_input_index_[pc] < input_index_
        //
        // for all possible program counters pc that are reachable without input
        // from pc = 0 and
        //
        //   pc_last_input_index_[k] <= input_index_
        //
        // for all k > 0 hold I think everything should be fine.  Maybe we can do
        // something about this in `SetInputIndex`.
        fill_98c3(
            (*this).pc_last_input_index_.begin(),
            (*this).pc_last_input_index_.end(),
            &NfaInterpreter_u8_LastInputIndex::new(),
        );
        // Clean up left-over data from a previous call to FindNextMatch.
        for t in rt::values(
            internal_ZoneList_InterpreterThread_1c8d5::begin(&raw mut (*this).blocked_threads_),
            internal_ZoneList_InterpreterThread_1c8d5::end(&raw mut (*this).blocked_threads_),
        ) {
            Self::DestroyThread(this, t);
        }
        internal_ZoneList_InterpreterThread_1c8d5::Rewind(&raw mut (*this).blocked_threads_, 0);
        for t in rt::values(
            internal_ZoneList_InterpreterThread_1c8d5::begin(&raw mut (*this).active_threads_),
            internal_ZoneList_InterpreterThread_1c8d5::end(&raw mut (*this).active_threads_),
        ) {
            Self::DestroyThread(this, t);
        }
        internal_ZoneList_InterpreterThread_1c8d5::Rewind(&raw mut (*this).active_threads_, 0);
        if __Cr___optional_storage_base_InterpreterThread_c42cc::has_value(
            &raw const (*this).best_match_thread_.base.base.base.base.base,
        ) {
            Self::DestroyThread(
                this,
                *__Cr_optional_InterpreterThread_2d018::op_deref(&raw mut (*this).best_match_thread_),
            );
            __Cr_optional_InterpreterThread_2d018::op_assign(&raw mut (*this).best_match_thread_, nullopt);
        }
        internal_ZoneList_InterpreterThread_1c8d5::Add(
            &raw mut (*this).active_threads_,
            &Self::NewEmptyThread(this, 0),
            (*this).zone_,
        );
        if (*this).only_captureless_lookbehinds_ {
            let mut i: i32 = 0;
            while i < internal_ZoneList_LookaroundInfo_19102::length(&raw const (*this).lookarounds_) {
                internal_ZoneList_InterpreterThread_1c8d5::Add(
                    &raw mut (*this).active_threads_,
                    &Self::NewEmptyThread(
                        this,
                        (*internal_ZoneList_LookaroundInfo_19102::at(&raw const (*this).lookarounds_, i)).match_pc,
                    ),
                    (*this).zone_,
                );
                i = i.wrapping_add(1);
            }
        }
        let err_code = Self::RunActiveThreadsToEnd(this);
        if err_code != RegExp::kInternalRegExpSuccess {
            return err_code;
        }
        RegExp::kInternalRegExpSuccess
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn FindNextMatch(this: *mut Self) -> i32 {
        // TODO(mbid,v8:10765): Can we get around resetting `pc_last_input_index_`
        // here? As long as
        //
        //   pc_last_input_index_[pc] < input_index_
        //
        // for all possible program counters pc that are reachable without input
        // from pc = 0 and
        //
        //   pc_last_input_index_[k] <= input_index_
        //
        // for all k > 0 hold I think everything should be fine.  Maybe we can do
        // something about this in `SetInputIndex`.
        fill_0a2b(
            (*this).pc_last_input_index_.begin(),
            (*this).pc_last_input_index_.end(),
            &NfaInterpreter_u16_LastInputIndex::new(),
        );
        // Clean up left-over data from a previous call to FindNextMatch.
        for t in rt::values(
            internal_ZoneList_InterpreterThread_de46f::begin(&raw mut (*this).blocked_threads_),
            internal_ZoneList_InterpreterThread_de46f::end(&raw mut (*this).blocked_threads_),
        ) {
            Self::DestroyThread(this, t);
        }
        internal_ZoneList_InterpreterThread_de46f::Rewind(&raw mut (*this).blocked_threads_, 0);
        for t in rt::values(
            internal_ZoneList_InterpreterThread_de46f::begin(&raw mut (*this).active_threads_),
            internal_ZoneList_InterpreterThread_de46f::end(&raw mut (*this).active_threads_),
        ) {
            Self::DestroyThread(this, t);
        }
        internal_ZoneList_InterpreterThread_de46f::Rewind(&raw mut (*this).active_threads_, 0);
        if __Cr___optional_storage_base_InterpreterThread_cefc9::has_value(
            &raw const (*this).best_match_thread_.base.base.base.base.base,
        ) {
            Self::DestroyThread(
                this,
                *__Cr_optional_InterpreterThread_81481::op_deref(&raw mut (*this).best_match_thread_),
            );
            __Cr_optional_InterpreterThread_81481::op_assign(&raw mut (*this).best_match_thread_, nullopt);
        }
        internal_ZoneList_InterpreterThread_de46f::Add(
            &raw mut (*this).active_threads_,
            &Self::NewEmptyThread(this, 0),
            (*this).zone_,
        );
        if (*this).only_captureless_lookbehinds_ {
            let mut i: i32 = 0;
            while i < internal_ZoneList_LookaroundInfo_3d639::length(&raw const (*this).lookarounds_) {
                internal_ZoneList_InterpreterThread_de46f::Add(
                    &raw mut (*this).active_threads_,
                    &Self::NewEmptyThread(
                        this,
                        (*internal_ZoneList_LookaroundInfo_3d639::at(&raw const (*this).lookarounds_, i)).match_pc,
                    ),
                    (*this).zone_,
                );
                i = i.wrapping_add(1);
            }
        }
        let err_code = Self::RunActiveThreadsToEnd(this);
        if err_code != RegExp::kInternalRegExpSuccess {
            return err_code;
        }
        RegExp::kInternalRegExpSuccess
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn RunActiveThread(this: *mut Self, mut t: NfaInterpreter_u8_InterpreterThread) -> i32 {
        loop {
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpGEImpl_i32_i32(t.pc, 0);
            rt::check!(_cmp, V8_Fatal, c"t.pc >= 0");
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpLTImpl_i32_usize(t.pc, (*this).bytecode_.size());
            rt::check!(_cmp, V8_Fatal, c"t.pc < bytecode_.size()");
            (*this).clock = (*this).clock.wrapping_add(1);
            if Self::IsPcProcessed(this, t.pc, t.consumed_since_last_quantifier) {
                Self::DestroyThread(this, t);
                return RegExp::kInternalRegExpSuccess;
            }
            Self::MarkPcProcessed(this, t.pc, t.consumed_since_last_quantifier);
            let mut inst = *(*this).bytecode_.op_index(t.pc as usize);
            match inst.opcode {
                Instruction::CONSUME_RANGE | Instruction::RANGE_COUNT => {
                    internal_ZoneList_InterpreterThread_1c8d5::Add(
                        &raw mut (*this).blocked_threads_,
                        &raw const t,
                        (*this).zone_,
                    );
                    return RegExp::kInternalRegExpSuccess;
                }
                Instruction::ASSERTION => {
                    if !SatisfiesAssertion_u8(*inst.payload.assertion_type(), (*this).input_, (*this).input_index_) {
                        Self::DestroyThread(this, t);
                        return RegExp::kInternalRegExpSuccess;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::FORK => {
                    let mut fork = Self::NewUninitializedThread(this, *inst.payload.pc());
                    fork.consumed_since_last_quantifier = t.consumed_since_last_quantifier;
                    let fork_registers = Self::GetRegisterArray(this, fork);
                    let t_registers = Self::GetRegisterArray(this, t);
                    copy_i32_ptr_i32_ptr(t_registers.begin(), t_registers.end(), fork_registers.begin());
                    if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
                        let fork_quantifier_clocks = Self::GetQuantifierClockArray(this, fork);
                        let t_fork_quantifier_clocks = Self::GetQuantifierClockArray(this, t);
                        copy_usize_ptr_usize_ptr(
                            t_fork_quantifier_clocks.begin(),
                            t_fork_quantifier_clocks.end(),
                            fork_quantifier_clocks.begin(),
                        );
                        let fork_capture_clocks = Self::GetCaptureClockArray(this, fork);
                        let t_fork_capture_clocks = Self::GetCaptureClockArray(this, t);
                        copy_usize_ptr_usize_ptr(
                            t_fork_capture_clocks.begin(),
                            t_fork_capture_clocks.end(),
                            fork_capture_clocks.begin(),
                        );
                        if !(*this).only_captureless_lookbehinds_ {
                            let fork_lookaround_match_index = Self::GetLookaroundMatchIndexArray(this, fork);
                            let t_fork_lookaround_match_index = Self::GetLookaroundMatchIndexArray(this, t);
                            copy_i32_ptr_i32_ptr(
                                t_fork_lookaround_match_index.begin(),
                                t_fork_lookaround_match_index.end(),
                                fork_lookaround_match_index.begin(),
                            );
                            let fork_lookaround_clocks = Self::GetLookaroundClockArray(this, fork);
                            let t_fork_lookaround_clocks = Self::GetLookaroundClockArray(this, t);
                            copy_usize_ptr_usize_ptr(
                                t_fork_lookaround_clocks.begin(),
                                t_fork_lookaround_clocks.end(),
                                fork_lookaround_clocks.begin(),
                            );
                        }
                    }
                    internal_ZoneList_InterpreterThread_1c8d5::Add(
                        &raw mut (*this).active_threads_,
                        &raw const fork,
                        (*this).zone_,
                    );
                    if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
                        let err_code = Self::CheckMemoryConsumption(this);
                        if err_code != RegExp::kInternalRegExpSuccess {
                            return err_code;
                        }
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::JMP => {
                    t.pc = *inst.payload.pc();
                }
                Instruction::ACCEPT => {
                    if __Cr___optional_storage_base_InterpreterThread_c42cc::has_value(
                        &raw const (*this).best_match_thread_.base.base.base.base.base,
                    ) {
                        Self::DestroyThread(
                            this,
                            *__Cr_optional_InterpreterThread_2d018::op_deref(&raw mut (*this).best_match_thread_),
                        );
                    }
                    __Cr_optional_InterpreterThread_2d018::op_assign_InterpreterThread_ref_0(
                        &raw mut (*this).best_match_thread_,
                        &raw mut t,
                    );
                    for s in rt::values(
                        internal_ZoneList_InterpreterThread_1c8d5::begin(&raw mut (*this).active_threads_),
                        internal_ZoneList_InterpreterThread_1c8d5::end(&raw mut (*this).active_threads_),
                    ) {
                        Self::DestroyThread(this, s);
                    }
                    internal_ZoneList_InterpreterThread_1c8d5::Rewind(&raw mut (*this).active_threads_, 0);
                    return RegExp::kInternalRegExpSuccess;
                }
                Instruction::SET_QUANTIFIER_TO_CLOCK => {
                    *Self::GetQuantifierClockArray(this, t).op_index(*inst.payload.quantifier_id() as usize) =
                        (*this).clock;
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::CLEAR_REGISTER => {
                    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                        &raw mut no_sandbox_access,
                        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                    );
                    let _cmp = CmpLTImpl_u32_u32(
                        *inst.payload.register_index() as u32,
                        (*this).register_count_per_match_ as u32,
                    );
                    rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.register_index)>>(inst.payload.register_index) < static_cast<std::make_unsigned_t<decltype(register_count_per_match_)>>(register_count_per_match_)");
                    *Self::GetRegisterArray(this, t).op_index(*inst.payload.register_index() as usize) =
                        kUndefinedRegisterValue;
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::SET_REGISTER_TO_CP => {
                    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                        &raw mut no_sandbox_access,
                        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                    );
                    let _cmp = CmpLTImpl_u32_u32(
                        *inst.payload.register_index() as u32,
                        (*this).register_count_per_match_ as u32,
                    );
                    rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.register_index)>>(inst.payload.register_index) < static_cast<std::make_unsigned_t<decltype(register_count_per_match_)>>(register_count_per_match_)");
                    *Self::GetRegisterArray(this, t).op_index(*inst.payload.register_index() as usize) =
                        (*this).input_index_;
                    if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
                        *Self::GetCaptureClockArray(this, t).op_index(*inst.payload.register_index() as usize) =
                            (*this).clock;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::FILTER_QUANTIFIER
                | Instruction::FILTER_GROUP
                | Instruction::FILTER_LOOKAROUND
                | Instruction::FILTER_CHILD => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                Instruction::BEGIN_LOOP => {
                    t.consumed_since_last_quantifier =
                        nfa_interpreter_u8_interpreter_thread_consumed_character::DidNotConsume;
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::END_LOOP => {
                    // If the thread did not consume any character during a whole
                    // quantifier iteration,then it must be destroyed, since quantifier
                    // repetitions are not allowed to match the empty string.
                    if t.consumed_since_last_quantifier
                        == nfa_interpreter_u8_interpreter_thread_consumed_character::DidNotConsume
                    {
                        Self::DestroyThread(this, t);
                        return RegExp::kInternalRegExpSuccess;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::START_LOOKAROUND => {
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::END_LOOKAROUND => {
                    if __Cr___optional_storage_base_InterpreterThread_c42cc::has_value(
                        &raw const (*this).best_match_thread_.base.base.base.base.base,
                    ) {
                        Self::DestroyThread(
                            this,
                            *__Cr_optional_InterpreterThread_2d018::op_deref(&raw mut (*this).best_match_thread_),
                        );
                    }
                    __Cr_optional_InterpreterThread_2d018::op_assign_InterpreterThread_ref_0(
                        &raw mut (*this).best_match_thread_,
                        &raw mut t,
                    );
                    for s in rt::values(
                        internal_ZoneList_InterpreterThread_1c8d5::begin(&raw mut (*this).active_threads_),
                        internal_ZoneList_InterpreterThread_1c8d5::end(&raw mut (*this).active_threads_),
                    ) {
                        Self::DestroyThread(this, s);
                    }
                    internal_ZoneList_InterpreterThread_1c8d5::Rewind(&raw mut (*this).active_threads_, 0);
                    return RegExp::kInternalRegExpSuccess;
                }
                Instruction::WRITE_LOOKAROUND_TABLE => {
                    if !(*this).only_captureless_lookbehinds_ {
                        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                            &raw mut no_sandbox_access,
                            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                        );
                        let _cmp = CmpLTImpl_u32_usize(
                            (*this).current_lookaround_ as u32,
                            ZoneVector_ZoneVector_bool::size(optional_ZoneVector_ZoneVector_bool::op_arrow(
                                &raw mut (*this).lookaround_table_,
                            )),
                        );
                        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(current_lookaround_)>>(current_lookaround_) < static_cast<std::make_unsigned_t<decltype(lookaround_table_->size())>>(lookaround_table_->size())");
                        *ZoneVector_bool::op_index(
                            ZoneVector_ZoneVector_bool::op_index(
                                optional_ZoneVector_ZoneVector_bool::op_deref(&raw mut (*this).lookaround_table_),
                                (*this).current_lookaround_ as usize,
                            ),
                            (*this).input_index_ as usize,
                        ) = true;
                    } else {
                        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                            &raw mut no_sandbox_access,
                            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                        );
                        let _cmp = CmpLTImpl_u32_u32(
                            *inst.payload.lookaround_id() as u32,
                            ZoneList_bool::length(optional_ZoneList_bool::op_arrow(&raw mut (*this).lookbehind_table_))
                                as u32,
                        );
                        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.lookaround_id)>>(inst.payload.lookaround_id) < static_cast<std::make_unsigned_t<decltype(lookbehind_table_->length())>>(lookbehind_table_->length())");
                        ZoneList_bool::Set(
                            optional_ZoneList_bool::op_arrow(&raw mut (*this).lookbehind_table_),
                            *inst.payload.lookaround_id(),
                            true,
                        );
                    }
                    Self::DestroyThread(this, t);
                    return RegExp::kInternalRegExpSuccess;
                }
                Instruction::READ_LOOKAROUND_TABLE => {
                    if !(*this).only_captureless_lookbehinds_ {
                        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                            &raw mut no_sandbox_access,
                            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                        );
                        let _cmp = CmpLTImpl_u32_usize(
                            (*inst.payload.lookaround()).index(),
                            ZoneVector_ZoneVector_bool::size(optional_ZoneVector_ZoneVector_bool::op_arrow(
                                &raw mut (*this).lookaround_table_,
                            )),
                        );
                        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.lookaround.index())>>(inst.payload.lookaround.index()) < static_cast<std::make_unsigned_t<decltype(lookaround_table_->size())>>(lookaround_table_->size())");
                        if *ZoneVector_bool::op_index(
                            ZoneVector_ZoneVector_bool::op_index(
                                optional_ZoneVector_ZoneVector_bool::op_deref(&raw mut (*this).lookaround_table_),
                                (*inst.payload.lookaround()).index() as usize,
                            ),
                            (*this).input_index_ as usize,
                        ) != (*inst.payload.lookaround()).is_positive()
                        {
                            Self::DestroyThread(this, t);
                            return RegExp::kInternalRegExpSuccess;
                        }
                        // Store the match informations for positive lookarounds.
                        if (*inst.payload.lookaround()).is_positive() && !(*this).only_captureless_lookbehinds_ {
                            *Self::GetLookaroundClockArray(this, t)
                                .op_index((*inst.payload.lookaround()).index() as usize) = (*this).clock;
                            *Self::GetLookaroundMatchIndexArray(this, t)
                                .op_index((*inst.payload.lookaround()).index() as usize) = (*this).input_index_;
                        }
                        t.pc = t.pc.wrapping_add(1);
                    } else {
                        let lookbehind_index = (*inst.payload.lookaround()).index() as i32;
                        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                            &raw mut no_sandbox_access,
                            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                        );
                        let _cmp = CmpLTImpl_u32_u32(
                            lookbehind_index as u32,
                            ZoneList_bool::length(optional_ZoneList_bool::op_arrow(&raw mut (*this).lookbehind_table_))
                                as u32,
                        );
                        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(lookbehind_index)>>(lookbehind_index) < static_cast<std::make_unsigned_t<decltype(lookbehind_table_->length())>>(lookbehind_table_->length())");
                        if *ZoneList_bool::at(
                            optional_ZoneList_bool::op_arrow(&raw mut (*this).lookbehind_table_),
                            lookbehind_index,
                        ) != (*inst.payload.lookaround()).is_positive()
                        {
                            Self::DestroyThread(this, t);
                            return RegExp::kInternalRegExpSuccess;
                        }
                        t.pc = t.pc.wrapping_add(1);
                    }
                }
                _ => {}
            }
        }
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn RunActiveThread(this: *mut Self, mut t: NfaInterpreter_u16_InterpreterThread) -> i32 {
        loop {
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpGEImpl_i32_i32(t.pc, 0);
            rt::check!(_cmp, V8_Fatal, c"t.pc >= 0");
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpLTImpl_i32_usize(t.pc, (*this).bytecode_.size());
            rt::check!(_cmp, V8_Fatal, c"t.pc < bytecode_.size()");
            (*this).clock = (*this).clock.wrapping_add(1);
            if Self::IsPcProcessed(this, t.pc, t.consumed_since_last_quantifier) {
                Self::DestroyThread(this, t);
                return RegExp::kInternalRegExpSuccess;
            }
            Self::MarkPcProcessed(this, t.pc, t.consumed_since_last_quantifier);
            let mut inst = *(*this).bytecode_.op_index(t.pc as usize);
            match inst.opcode {
                Instruction::CONSUME_RANGE | Instruction::RANGE_COUNT => {
                    internal_ZoneList_InterpreterThread_de46f::Add(
                        &raw mut (*this).blocked_threads_,
                        &raw const t,
                        (*this).zone_,
                    );
                    return RegExp::kInternalRegExpSuccess;
                }
                Instruction::ASSERTION => {
                    if !SatisfiesAssertion_u16(*inst.payload.assertion_type(), (*this).input_, (*this).input_index_) {
                        Self::DestroyThread(this, t);
                        return RegExp::kInternalRegExpSuccess;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::FORK => {
                    let mut fork = Self::NewUninitializedThread(this, *inst.payload.pc());
                    fork.consumed_since_last_quantifier = t.consumed_since_last_quantifier;
                    let fork_registers = Self::GetRegisterArray(this, fork);
                    let t_registers = Self::GetRegisterArray(this, t);
                    copy_i32_ptr_i32_ptr(t_registers.begin(), t_registers.end(), fork_registers.begin());
                    if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
                        let fork_quantifier_clocks = Self::GetQuantifierClockArray(this, fork);
                        let t_fork_quantifier_clocks = Self::GetQuantifierClockArray(this, t);
                        copy_usize_ptr_usize_ptr(
                            t_fork_quantifier_clocks.begin(),
                            t_fork_quantifier_clocks.end(),
                            fork_quantifier_clocks.begin(),
                        );
                        let fork_capture_clocks = Self::GetCaptureClockArray(this, fork);
                        let t_fork_capture_clocks = Self::GetCaptureClockArray(this, t);
                        copy_usize_ptr_usize_ptr(
                            t_fork_capture_clocks.begin(),
                            t_fork_capture_clocks.end(),
                            fork_capture_clocks.begin(),
                        );
                        if !(*this).only_captureless_lookbehinds_ {
                            let fork_lookaround_match_index = Self::GetLookaroundMatchIndexArray(this, fork);
                            let t_fork_lookaround_match_index = Self::GetLookaroundMatchIndexArray(this, t);
                            copy_i32_ptr_i32_ptr(
                                t_fork_lookaround_match_index.begin(),
                                t_fork_lookaround_match_index.end(),
                                fork_lookaround_match_index.begin(),
                            );
                            let fork_lookaround_clocks = Self::GetLookaroundClockArray(this, fork);
                            let t_fork_lookaround_clocks = Self::GetLookaroundClockArray(this, t);
                            copy_usize_ptr_usize_ptr(
                                t_fork_lookaround_clocks.begin(),
                                t_fork_lookaround_clocks.end(),
                                fork_lookaround_clocks.begin(),
                            );
                        }
                    }
                    internal_ZoneList_InterpreterThread_de46f::Add(
                        &raw mut (*this).active_threads_,
                        &raw const fork,
                        (*this).zone_,
                    );
                    if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
                        let err_code = Self::CheckMemoryConsumption(this);
                        if err_code != RegExp::kInternalRegExpSuccess {
                            return err_code;
                        }
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::JMP => {
                    t.pc = *inst.payload.pc();
                }
                Instruction::ACCEPT => {
                    if __Cr___optional_storage_base_InterpreterThread_cefc9::has_value(
                        &raw const (*this).best_match_thread_.base.base.base.base.base,
                    ) {
                        Self::DestroyThread(
                            this,
                            *__Cr_optional_InterpreterThread_81481::op_deref(&raw mut (*this).best_match_thread_),
                        );
                    }
                    __Cr_optional_InterpreterThread_81481::op_assign_InterpreterThread_ref_0(
                        &raw mut (*this).best_match_thread_,
                        &raw mut t,
                    );
                    for s in rt::values(
                        internal_ZoneList_InterpreterThread_de46f::begin(&raw mut (*this).active_threads_),
                        internal_ZoneList_InterpreterThread_de46f::end(&raw mut (*this).active_threads_),
                    ) {
                        Self::DestroyThread(this, s);
                    }
                    internal_ZoneList_InterpreterThread_de46f::Rewind(&raw mut (*this).active_threads_, 0);
                    return RegExp::kInternalRegExpSuccess;
                }
                Instruction::SET_QUANTIFIER_TO_CLOCK => {
                    *Self::GetQuantifierClockArray(this, t).op_index(*inst.payload.quantifier_id() as usize) =
                        (*this).clock;
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::CLEAR_REGISTER => {
                    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                        &raw mut no_sandbox_access,
                        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                    );
                    let _cmp = CmpLTImpl_u32_u32(
                        *inst.payload.register_index() as u32,
                        (*this).register_count_per_match_ as u32,
                    );
                    rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.register_index)>>(inst.payload.register_index) < static_cast<std::make_unsigned_t<decltype(register_count_per_match_)>>(register_count_per_match_)");
                    *Self::GetRegisterArray(this, t).op_index(*inst.payload.register_index() as usize) =
                        kUndefinedRegisterValue;
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::SET_REGISTER_TO_CP => {
                    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                        &raw mut no_sandbox_access,
                        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                    );
                    let _cmp = CmpLTImpl_u32_u32(
                        *inst.payload.register_index() as u32,
                        (*this).register_count_per_match_ as u32,
                    );
                    rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.register_index)>>(inst.payload.register_index) < static_cast<std::make_unsigned_t<decltype(register_count_per_match_)>>(register_count_per_match_)");
                    *Self::GetRegisterArray(this, t).op_index(*inst.payload.register_index() as usize) =
                        (*this).input_index_;
                    if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
                        *Self::GetCaptureClockArray(this, t).op_index(*inst.payload.register_index() as usize) =
                            (*this).clock;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::FILTER_QUANTIFIER
                | Instruction::FILTER_GROUP
                | Instruction::FILTER_LOOKAROUND
                | Instruction::FILTER_CHILD => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                Instruction::BEGIN_LOOP => {
                    t.consumed_since_last_quantifier =
                        nfa_interpreter_u16_interpreter_thread_consumed_character::DidNotConsume;
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::END_LOOP => {
                    // If the thread did not consume any character during a whole
                    // quantifier iteration,then it must be destroyed, since quantifier
                    // repetitions are not allowed to match the empty string.
                    if t.consumed_since_last_quantifier
                        == nfa_interpreter_u16_interpreter_thread_consumed_character::DidNotConsume
                    {
                        Self::DestroyThread(this, t);
                        return RegExp::kInternalRegExpSuccess;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::START_LOOKAROUND => {
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::END_LOOKAROUND => {
                    if __Cr___optional_storage_base_InterpreterThread_cefc9::has_value(
                        &raw const (*this).best_match_thread_.base.base.base.base.base,
                    ) {
                        Self::DestroyThread(
                            this,
                            *__Cr_optional_InterpreterThread_81481::op_deref(&raw mut (*this).best_match_thread_),
                        );
                    }
                    __Cr_optional_InterpreterThread_81481::op_assign_InterpreterThread_ref_0(
                        &raw mut (*this).best_match_thread_,
                        &raw mut t,
                    );
                    for s in rt::values(
                        internal_ZoneList_InterpreterThread_de46f::begin(&raw mut (*this).active_threads_),
                        internal_ZoneList_InterpreterThread_de46f::end(&raw mut (*this).active_threads_),
                    ) {
                        Self::DestroyThread(this, s);
                    }
                    internal_ZoneList_InterpreterThread_de46f::Rewind(&raw mut (*this).active_threads_, 0);
                    return RegExp::kInternalRegExpSuccess;
                }
                Instruction::WRITE_LOOKAROUND_TABLE => {
                    if !(*this).only_captureless_lookbehinds_ {
                        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                            &raw mut no_sandbox_access,
                            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                        );
                        let _cmp = CmpLTImpl_u32_usize(
                            (*this).current_lookaround_ as u32,
                            ZoneVector_ZoneVector_bool::size(optional_ZoneVector_ZoneVector_bool::op_arrow(
                                &raw mut (*this).lookaround_table_,
                            )),
                        );
                        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(current_lookaround_)>>(current_lookaround_) < static_cast<std::make_unsigned_t<decltype(lookaround_table_->size())>>(lookaround_table_->size())");
                        *ZoneVector_bool::op_index(
                            ZoneVector_ZoneVector_bool::op_index(
                                optional_ZoneVector_ZoneVector_bool::op_deref(&raw mut (*this).lookaround_table_),
                                (*this).current_lookaround_ as usize,
                            ),
                            (*this).input_index_ as usize,
                        ) = true;
                    } else {
                        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                            &raw mut no_sandbox_access,
                            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                        );
                        let _cmp = CmpLTImpl_u32_u32(
                            *inst.payload.lookaround_id() as u32,
                            ZoneList_bool::length(optional_ZoneList_bool::op_arrow(&raw mut (*this).lookbehind_table_))
                                as u32,
                        );
                        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.lookaround_id)>>(inst.payload.lookaround_id) < static_cast<std::make_unsigned_t<decltype(lookbehind_table_->length())>>(lookbehind_table_->length())");
                        ZoneList_bool::Set(
                            optional_ZoneList_bool::op_arrow(&raw mut (*this).lookbehind_table_),
                            *inst.payload.lookaround_id(),
                            true,
                        );
                    }
                    Self::DestroyThread(this, t);
                    return RegExp::kInternalRegExpSuccess;
                }
                Instruction::READ_LOOKAROUND_TABLE => {
                    if !(*this).only_captureless_lookbehinds_ {
                        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                            &raw mut no_sandbox_access,
                            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                        );
                        let _cmp = CmpLTImpl_u32_usize(
                            (*inst.payload.lookaround()).index(),
                            ZoneVector_ZoneVector_bool::size(optional_ZoneVector_ZoneVector_bool::op_arrow(
                                &raw mut (*this).lookaround_table_,
                            )),
                        );
                        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.lookaround.index())>>(inst.payload.lookaround.index()) < static_cast<std::make_unsigned_t<decltype(lookaround_table_->size())>>(lookaround_table_->size())");
                        if *ZoneVector_bool::op_index(
                            ZoneVector_ZoneVector_bool::op_index(
                                optional_ZoneVector_ZoneVector_bool::op_deref(&raw mut (*this).lookaround_table_),
                                (*inst.payload.lookaround()).index() as usize,
                            ),
                            (*this).input_index_ as usize,
                        ) != (*inst.payload.lookaround()).is_positive()
                        {
                            Self::DestroyThread(this, t);
                            return RegExp::kInternalRegExpSuccess;
                        }
                        // Store the match informations for positive lookarounds.
                        if (*inst.payload.lookaround()).is_positive() && !(*this).only_captureless_lookbehinds_ {
                            *Self::GetLookaroundClockArray(this, t)
                                .op_index((*inst.payload.lookaround()).index() as usize) = (*this).clock;
                            *Self::GetLookaroundMatchIndexArray(this, t)
                                .op_index((*inst.payload.lookaround()).index() as usize) = (*this).input_index_;
                        }
                        t.pc = t.pc.wrapping_add(1);
                    } else {
                        let lookbehind_index = (*inst.payload.lookaround()).index() as i32;
                        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                            &raw mut no_sandbox_access,
                            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                        );
                        let _cmp = CmpLTImpl_u32_u32(
                            lookbehind_index as u32,
                            ZoneList_bool::length(optional_ZoneList_bool::op_arrow(&raw mut (*this).lookbehind_table_))
                                as u32,
                        );
                        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(lookbehind_index)>>(lookbehind_index) < static_cast<std::make_unsigned_t<decltype(lookbehind_table_->length())>>(lookbehind_table_->length())");
                        if *ZoneList_bool::at(
                            optional_ZoneList_bool::op_arrow(&raw mut (*this).lookbehind_table_),
                            lookbehind_index,
                        ) != (*inst.payload.lookaround()).is_positive()
                        {
                            Self::DestroyThread(this, t);
                            return RegExp::kInternalRegExpSuccess;
                        }
                        t.pc = t.pc.wrapping_add(1);
                    }
                }
                _ => {}
            }
        }
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn RunActiveThreads(this: *mut Self) -> i32 {
        while !internal_ZoneList_InterpreterThread_1c8d5::is_empty(&raw const (*this).active_threads_) {
            let err_code = Self::RunActiveThread(
                this,
                internal_ZoneList_InterpreterThread_1c8d5::RemoveLast(&raw mut (*this).active_threads_),
            );
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
        }
        RegExp::kInternalRegExpSuccess
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn RunActiveThreads(this: *mut Self) -> i32 {
        while !internal_ZoneList_InterpreterThread_de46f::is_empty(&raw const (*this).active_threads_) {
            let err_code = Self::RunActiveThread(
                this,
                internal_ZoneList_InterpreterThread_de46f::RemoveLast(&raw mut (*this).active_threads_),
            );
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
        }
        RegExp::kInternalRegExpSuccess
    }
}

impl NfaInterpreter_u8 {
    // Unblock all blocked_threads_ by feeding them an `input_char`.  Should only
    // be called with `input_index_` pointing to the character *after*
    // `input_char` so that `pc_last_input_index_` is updated correctly.
    #[inline]
    pub unsafe fn FlushBlockedThreads(this: *mut Self, input_char: u16) {
        // The threads in blocked_threads_ are sorted from high to low priority,
        // but active_threads_ needs to be sorted from low to high priority, so we
        // need to activate blocked threads in reverse order.
        let mut i: i32 =
            internal_ZoneList_InterpreterThread_1c8d5::length(&raw const (*this).blocked_threads_).wrapping_sub(1);
        while i >= 0 {
            let mut t = *internal_ZoneList_InterpreterThread_1c8d5::op_index(&raw const (*this).blocked_threads_, i);
            // Number of ranges to check.
            let mut ranges: i32 = 1;
            // Consume success.
            let mut has_matched: bool = false;
            if (*(*this).bytecode_.op_index(t.pc as usize)).opcode == Instruction::RANGE_COUNT {
                ranges = (*(*this).bytecode_.op_index(t.pc as usize)).payload.num_ranges;
                t.pc = t.pc.wrapping_add(1);
            }
            // pc of the instruction after all ranges.
            let next_pc: i32 = t.pc.wrapping_add(ranges);
            // Checking all ranges.
            for pc in t.pc..next_pc {
                let mut inst = *(*this).bytecode_.op_index(pc as usize);
                let range = *inst.payload.consume_range();
                if input_char >= range.min && input_char <= range.max {
                    // The current char matches the current range.
                    t.pc = next_pc;
                    t.consumed_since_last_quantifier =
                        nfa_interpreter_u8_interpreter_thread_consumed_character::DidConsume;
                    has_matched = true;
                    break;
                }
            }
            if has_matched {
                internal_ZoneList_InterpreterThread_1c8d5::Add(
                    &raw mut (*this).active_threads_,
                    &raw const t,
                    (*this).zone_,
                );
            } else {
                Self::DestroyThread(this, t);
            }
            i = i.wrapping_sub(1);
        }
        internal_ZoneList_InterpreterThread_1c8d5::Rewind(&raw mut (*this).blocked_threads_, 0);
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn FlushBlockedThreads(this: *mut Self, input_char: u16) {
        // The threads in blocked_threads_ are sorted from high to low priority,
        // but active_threads_ needs to be sorted from low to high priority, so we
        // need to activate blocked threads in reverse order.
        let mut i: i32 =
            internal_ZoneList_InterpreterThread_de46f::length(&raw const (*this).blocked_threads_).wrapping_sub(1);
        while i >= 0 {
            let mut t = *internal_ZoneList_InterpreterThread_de46f::op_index(&raw const (*this).blocked_threads_, i);
            // Number of ranges to check.
            let mut ranges: i32 = 1;
            // Consume success.
            let mut has_matched: bool = false;
            if (*(*this).bytecode_.op_index(t.pc as usize)).opcode == Instruction::RANGE_COUNT {
                ranges = (*(*this).bytecode_.op_index(t.pc as usize)).payload.num_ranges;
                t.pc = t.pc.wrapping_add(1);
            }
            // pc of the instruction after all ranges.
            let next_pc: i32 = t.pc.wrapping_add(ranges);
            // Checking all ranges.
            for pc in t.pc..next_pc {
                let mut inst = *(*this).bytecode_.op_index(pc as usize);
                let range = *inst.payload.consume_range();
                if input_char >= range.min && input_char <= range.max {
                    // The current char matches the current range.
                    t.pc = next_pc;
                    t.consumed_since_last_quantifier =
                        nfa_interpreter_u16_interpreter_thread_consumed_character::DidConsume;
                    has_matched = true;
                    break;
                }
            }
            if has_matched {
                internal_ZoneList_InterpreterThread_de46f::Add(
                    &raw mut (*this).active_threads_,
                    &raw const t,
                    (*this).zone_,
                );
            } else {
                Self::DestroyThread(this, t);
            }
            i = i.wrapping_sub(1);
        }
        internal_ZoneList_InterpreterThread_de46f::Rewind(&raw mut (*this).blocked_threads_, 0);
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn FoundMatch(this: *const Self) -> bool {
        __Cr___optional_storage_base_InterpreterThread_c42cc::has_value(
            &raw const (*this).best_match_thread_.base.base.base.base.base,
        )
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn FoundMatch(this: *const Self) -> bool {
        __Cr___optional_storage_base_InterpreterThread_cefc9::has_value(
            &raw const (*this).best_match_thread_.base.base.base.base.base,
        )
    }
}

impl NfaInterpreter_u8 {
    // Checks that the approximative memory usage does not go past a fixed
    // threshold. Returns the appropriate error code.
    #[inline]
    pub unsafe fn CheckMemoryConsumption(this: *mut Self) -> i32 {
        // Computes an approximation of the total current memory usage of the
        // interpreter. It is based only on the threads' consumption, since the rest
        // is negligible in comparison.
        let approx: usize = (internal_ZoneList_InterpreterThread_1c8d5::length(&raw const (*this).blocked_threads_)
            .wrapping_add(internal_ZoneList_InterpreterThread_1c8d5::length(&raw const (*this).active_threads_))
            as usize)
            .wrapping_mul((*this).memory_consumption_per_thread_);
        let enough_memory: bool = approx
            < (*v8_flags.p())
                .experimental_regexp_engine_capture_group_opt_max_memory_usage
                .to_usize()
                .wrapping_mul(MB as usize);
        if enough_memory {
            return RegExp::kInternalRegExpSuccess;
        }
        // For Call From JS the exception is thrown in the Builtin
        // (RegExpExecInternal)
        if (*this).call_origin_ == RegExp::kFromRuntime {
            // Allow allocation for exception.
            Isolate::StackOverflow((*this).isolate_);
        }
        RegExp::kInternalRegExpException
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn CheckMemoryConsumption(this: *mut Self) -> i32 {
        // Computes an approximation of the total current memory usage of the
        // interpreter. It is based only on the threads' consumption, since the rest
        // is negligible in comparison.
        let approx: usize = (internal_ZoneList_InterpreterThread_de46f::length(&raw const (*this).blocked_threads_)
            .wrapping_add(internal_ZoneList_InterpreterThread_de46f::length(&raw const (*this).active_threads_))
            as usize)
            .wrapping_mul((*this).memory_consumption_per_thread_);
        let enough_memory: bool = approx
            < (*v8_flags.p())
                .experimental_regexp_engine_capture_group_opt_max_memory_usage
                .to_usize()
                .wrapping_mul(MB as usize);
        if enough_memory {
            return RegExp::kInternalRegExpSuccess;
        }
        // For Call From JS the exception is thrown in the Builtin
        // (RegExpExecInternal)
        if (*this).call_origin_ == RegExp::kFromRuntime {
            // Allow allocation for exception.
            Isolate::StackOverflow((*this).isolate_);
        }
        RegExp::kInternalRegExpException
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn GetRegisterArray(this: *mut Self, t: NfaInterpreter_u8_InterpreterThread) -> Vector_i32 {
        Vector_i32::new_i32_ptr(t.register_array_begin, (*this).register_count_per_match_ as usize)
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn GetRegisterArray(this: *mut Self, t: NfaInterpreter_u16_InterpreterThread) -> Vector_i32 {
        Vector_i32::new_i32_ptr(t.register_array_begin, (*this).register_count_per_match_ as usize)
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn GetLookaroundMatchIndexArray(this: *mut Self, t: NfaInterpreter_u8_InterpreterThread) -> Vector_i32 {
        Vector_i32::new_i32_ptr(
            t.lookaround_match_index_array_begin,
            ZoneVector_ZoneVector_bool::size(optional_ZoneVector_ZoneVector_bool::op_arrow(
                &raw mut (*this).lookaround_table_,
            )),
        )
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn GetLookaroundMatchIndexArray(this: *mut Self, t: NfaInterpreter_u16_InterpreterThread) -> Vector_i32 {
        Vector_i32::new_i32_ptr(
            t.lookaround_match_index_array_begin,
            ZoneVector_ZoneVector_bool::size(optional_ZoneVector_ZoneVector_bool::op_arrow(
                &raw mut (*this).lookaround_table_,
            )),
        )
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn GetQuantifierClockArray(this: *mut Self, t: NfaInterpreter_u8_InterpreterThread) -> Vector_usize {
        Vector_usize::new(t.quantifier_clock_array_begin, (*this).quantifier_count_ as usize)
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn GetQuantifierClockArray(this: *mut Self, t: NfaInterpreter_u16_InterpreterThread) -> Vector_usize {
        Vector_usize::new(t.quantifier_clock_array_begin, (*this).quantifier_count_ as usize)
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn GetCaptureClockArray(this: *mut Self, t: NfaInterpreter_u8_InterpreterThread) -> Vector_usize {
        Vector_usize::new(t.captures_clock_array_begin, (*this).register_count_per_match_ as usize)
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn GetCaptureClockArray(this: *mut Self, t: NfaInterpreter_u16_InterpreterThread) -> Vector_usize {
        Vector_usize::new(t.captures_clock_array_begin, (*this).register_count_per_match_ as usize)
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn GetLookaroundClockArray(this: *mut Self, t: NfaInterpreter_u8_InterpreterThread) -> Vector_usize {
        Vector_usize::new(
            t.lookaround_clock_array_begin,
            ZoneVector_ZoneVector_bool::size(optional_ZoneVector_ZoneVector_bool::op_arrow(
                &raw mut (*this).lookaround_table_,
            )),
        )
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn GetLookaroundClockArray(this: *mut Self, t: NfaInterpreter_u16_InterpreterThread) -> Vector_usize {
        Vector_usize::new(
            t.lookaround_clock_array_begin,
            ZoneVector_ZoneVector_bool::size(optional_ZoneVector_ZoneVector_bool::op_arrow(
                &raw mut (*this).lookaround_table_,
            )),
        )
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn NewRegisterArrayUninitialized(this: *mut Self) -> *mut i32 {
        RecyclingZoneAllocator_i32::allocate(
            &raw mut (*this).register_array_allocator_,
            (*this).register_count_per_match_ as usize,
        )
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn NewRegisterArrayUninitialized(this: *mut Self) -> *mut i32 {
        RecyclingZoneAllocator_i32::allocate(
            &raw mut (*this).register_array_allocator_,
            (*this).register_count_per_match_ as usize,
        )
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn NewRegisterArray(this: *mut Self, fill_value: i32) -> *mut i32 {
        let array_begin = Self::NewRegisterArrayUninitialized(this);
        let array_end: *mut i32 = array_begin.offset((*this).register_count_per_match_ as isize);
        fill_i32_ptr_i32(array_begin, array_end, &raw const fill_value);
        array_begin
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn NewRegisterArray(this: *mut Self, fill_value: i32) -> *mut i32 {
        let array_begin = Self::NewRegisterArrayUninitialized(this);
        let array_end: *mut i32 = array_begin.offset((*this).register_count_per_match_ as isize);
        fill_i32_ptr_i32(array_begin, array_end, &raw const fill_value);
        array_begin
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn FreeRegisterArray(this: *mut Self, register_array_begin: *mut i32) {
        RecyclingZoneAllocator_i32::deallocate(
            &raw mut (*this).register_array_allocator_,
            register_array_begin,
            (*this).register_count_per_match_ as usize,
        );
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn FreeRegisterArray(this: *mut Self, register_array_begin: *mut i32) {
        RecyclingZoneAllocator_i32::deallocate(
            &raw mut (*this).register_array_allocator_,
            register_array_begin,
            (*this).register_count_per_match_ as usize,
        );
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn NewLookaroundMatchIndexArrayUninitialized(this: *mut Self) -> *mut i32 {
        RecyclingZoneAllocator_i32::allocate(
            optional_RecyclingZoneAllocator_i32::op_arrow(&raw mut (*this).lookaround_match_index_array_allocator_),
            ZoneVector_ZoneVector_bool::size(optional_ZoneVector_ZoneVector_bool::op_arrow(
                &raw mut (*this).lookaround_table_,
            )),
        )
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn NewLookaroundMatchIndexArrayUninitialized(this: *mut Self) -> *mut i32 {
        RecyclingZoneAllocator_i32::allocate(
            optional_RecyclingZoneAllocator_i32::op_arrow(&raw mut (*this).lookaround_match_index_array_allocator_),
            ZoneVector_ZoneVector_bool::size(optional_ZoneVector_ZoneVector_bool::op_arrow(
                &raw mut (*this).lookaround_table_,
            )),
        )
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn NewLookaroundMatchIndexArray(this: *mut Self, fill_value: i32) -> *mut i32 {
        let array_begin = Self::NewLookaroundMatchIndexArrayUninitialized(this);
        let array_end: *mut i32 = array_begin.add(ZoneVector_ZoneVector_bool::size(
            optional_ZoneVector_ZoneVector_bool::op_arrow(&raw mut (*this).lookaround_table_),
        ));
        fill_i32_ptr_i32(array_begin, array_end, &raw const fill_value);
        array_begin
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn NewLookaroundMatchIndexArray(this: *mut Self, fill_value: i32) -> *mut i32 {
        let array_begin = Self::NewLookaroundMatchIndexArrayUninitialized(this);
        let array_end: *mut i32 = array_begin.add(ZoneVector_ZoneVector_bool::size(
            optional_ZoneVector_ZoneVector_bool::op_arrow(&raw mut (*this).lookaround_table_),
        ));
        fill_i32_ptr_i32(array_begin, array_end, &raw const fill_value);
        array_begin
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn FreeLookaroundMatchIndexArray(this: *mut Self, lookaround_match_index_array_begin: *mut i32) {
        RecyclingZoneAllocator_i32::deallocate(
            optional_RecyclingZoneAllocator_i32::op_arrow(&raw mut (*this).lookaround_match_index_array_allocator_),
            lookaround_match_index_array_begin,
            ZoneVector_ZoneVector_bool::size(optional_ZoneVector_ZoneVector_bool::op_arrow(
                &raw mut (*this).lookaround_table_,
            )),
        );
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn FreeLookaroundMatchIndexArray(this: *mut Self, lookaround_match_index_array_begin: *mut i32) {
        RecyclingZoneAllocator_i32::deallocate(
            optional_RecyclingZoneAllocator_i32::op_arrow(&raw mut (*this).lookaround_match_index_array_allocator_),
            lookaround_match_index_array_begin,
            ZoneVector_ZoneVector_bool::size(optional_ZoneVector_ZoneVector_bool::op_arrow(
                &raw mut (*this).lookaround_table_,
            )),
        );
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn NewQuantifierClockArrayUninitialized(this: *mut Self) -> *mut usize {
        RecyclingZoneAllocator_usize::allocate(
            optional_RecyclingZoneAllocator_usize::op_arrow(&raw mut (*this).quantifier_array_allocator_),
            (*this).quantifier_count_ as usize,
        )
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn NewQuantifierClockArrayUninitialized(this: *mut Self) -> *mut usize {
        RecyclingZoneAllocator_usize::allocate(
            optional_RecyclingZoneAllocator_usize::op_arrow(&raw mut (*this).quantifier_array_allocator_),
            (*this).quantifier_count_ as usize,
        )
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn NewQuantifierClockArray(this: *mut Self, fill_value: usize) -> *mut usize {
        let array_begin = Self::NewQuantifierClockArrayUninitialized(this);
        let array_end: *mut usize = array_begin.offset((*this).quantifier_count_ as isize);
        fill_usize_ptr_usize(array_begin, array_end, &raw const fill_value);
        array_begin
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn NewQuantifierClockArray(this: *mut Self, fill_value: usize) -> *mut usize {
        let array_begin = Self::NewQuantifierClockArrayUninitialized(this);
        let array_end: *mut usize = array_begin.offset((*this).quantifier_count_ as isize);
        fill_usize_ptr_usize(array_begin, array_end, &raw const fill_value);
        array_begin
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn FreeQuantifierClockArray(this: *mut Self, quantifier_clock_array_begin: *mut usize) {
        RecyclingZoneAllocator_usize::deallocate(
            optional_RecyclingZoneAllocator_usize::op_arrow(&raw mut (*this).quantifier_array_allocator_),
            quantifier_clock_array_begin,
            (*this).quantifier_count_ as usize,
        );
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn FreeQuantifierClockArray(this: *mut Self, quantifier_clock_array_begin: *mut usize) {
        RecyclingZoneAllocator_usize::deallocate(
            optional_RecyclingZoneAllocator_usize::op_arrow(&raw mut (*this).quantifier_array_allocator_),
            quantifier_clock_array_begin,
            (*this).quantifier_count_ as usize,
        );
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn NewCaptureClockArrayUninitialized(this: *mut Self) -> *mut usize {
        RecyclingZoneAllocator_usize::allocate(
            optional_RecyclingZoneAllocator_usize::op_arrow(&raw mut (*this).capture_clock_array_allocator_),
            (*this).register_count_per_match_ as usize,
        )
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn NewCaptureClockArrayUninitialized(this: *mut Self) -> *mut usize {
        RecyclingZoneAllocator_usize::allocate(
            optional_RecyclingZoneAllocator_usize::op_arrow(&raw mut (*this).capture_clock_array_allocator_),
            (*this).register_count_per_match_ as usize,
        )
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn NewCaptureClockArray(this: *mut Self, fill_value: usize) -> *mut usize {
        let array_begin = Self::NewCaptureClockArrayUninitialized(this);
        let array_end: *mut usize = array_begin.offset((*this).register_count_per_match_ as isize);
        fill_usize_ptr_usize(array_begin, array_end, &raw const fill_value);
        array_begin
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn NewCaptureClockArray(this: *mut Self, fill_value: usize) -> *mut usize {
        let array_begin = Self::NewCaptureClockArrayUninitialized(this);
        let array_end: *mut usize = array_begin.offset((*this).register_count_per_match_ as isize);
        fill_usize_ptr_usize(array_begin, array_end, &raw const fill_value);
        array_begin
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn FreeCaptureClockArray(this: *mut Self, capture_clock_array_begin: *mut usize) {
        RecyclingZoneAllocator_usize::deallocate(
            optional_RecyclingZoneAllocator_usize::op_arrow(&raw mut (*this).capture_clock_array_allocator_),
            capture_clock_array_begin,
            (*this).register_count_per_match_ as usize,
        );
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn FreeCaptureClockArray(this: *mut Self, capture_clock_array_begin: *mut usize) {
        RecyclingZoneAllocator_usize::deallocate(
            optional_RecyclingZoneAllocator_usize::op_arrow(&raw mut (*this).capture_clock_array_allocator_),
            capture_clock_array_begin,
            (*this).register_count_per_match_ as usize,
        );
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn NewLookaroundClockArrayUninitialized(this: *mut Self) -> *mut usize {
        RecyclingZoneAllocator_usize::allocate(
            optional_RecyclingZoneAllocator_usize::op_arrow(&raw mut (*this).lookaround_clock_array_allocator_),
            ZoneVector_ZoneVector_bool::size(optional_ZoneVector_ZoneVector_bool::op_arrow(
                &raw mut (*this).lookaround_table_,
            )),
        )
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn NewLookaroundClockArrayUninitialized(this: *mut Self) -> *mut usize {
        RecyclingZoneAllocator_usize::allocate(
            optional_RecyclingZoneAllocator_usize::op_arrow(&raw mut (*this).lookaround_clock_array_allocator_),
            ZoneVector_ZoneVector_bool::size(optional_ZoneVector_ZoneVector_bool::op_arrow(
                &raw mut (*this).lookaround_table_,
            )),
        )
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn NewLookaroundClockArray(this: *mut Self, fill_value: usize) -> *mut usize {
        let array_begin = Self::NewLookaroundClockArrayUninitialized(this);
        let array_end: *mut usize = array_begin.add(ZoneVector_ZoneVector_bool::size(
            optional_ZoneVector_ZoneVector_bool::op_arrow(&raw mut (*this).lookaround_table_),
        ));
        fill_usize_ptr_usize(array_begin, array_end, &raw const fill_value);
        array_begin
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn NewLookaroundClockArray(this: *mut Self, fill_value: usize) -> *mut usize {
        let array_begin = Self::NewLookaroundClockArrayUninitialized(this);
        let array_end: *mut usize = array_begin.add(ZoneVector_ZoneVector_bool::size(
            optional_ZoneVector_ZoneVector_bool::op_arrow(&raw mut (*this).lookaround_table_),
        ));
        fill_usize_ptr_usize(array_begin, array_end, &raw const fill_value);
        array_begin
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn FreeLookaroundClockArray(this: *mut Self, lookaround_clock_array_begin: *mut usize) {
        RecyclingZoneAllocator_usize::deallocate(
            optional_RecyclingZoneAllocator_usize::op_arrow(&raw mut (*this).lookaround_clock_array_allocator_),
            lookaround_clock_array_begin,
            ZoneVector_ZoneVector_bool::size(optional_ZoneVector_ZoneVector_bool::op_arrow(
                &raw mut (*this).lookaround_table_,
            )),
        );
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn FreeLookaroundClockArray(this: *mut Self, lookaround_clock_array_begin: *mut usize) {
        RecyclingZoneAllocator_usize::deallocate(
            optional_RecyclingZoneAllocator_usize::op_arrow(&raw mut (*this).lookaround_clock_array_allocator_),
            lookaround_clock_array_begin,
            ZoneVector_ZoneVector_bool::size(optional_ZoneVector_ZoneVector_bool::op_arrow(
                &raw mut (*this).lookaround_table_,
            )),
        );
    }
}

impl NfaInterpreter_u8 {
    // Creates an `InterpreterThread` at the given pc and allocates its arrays.
    // The register array is initialized to `kUndefinedRegisterValue`. The clocks'
    // arrays are set to `nullptr` if irrelevant, or initialized to 0.
    #[inline]
    pub unsafe fn NewEmptyThread(this: *mut Self, pc: i32) -> NfaInterpreter_u8_InterpreterThread {
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            NfaInterpreter_u8_InterpreterThread::new(
                pc,
                Self::NewRegisterArray(this, kUndefinedRegisterValue),
                if (*this).only_captureless_lookbehinds_ {
                    std::ptr::null_mut::<i32>()
                } else {
                    Self::NewLookaroundMatchIndexArray(this, kUndefinedMatchIndexValue)
                },
                Self::NewQuantifierClockArray(this, 0),
                Self::NewCaptureClockArray(this, 0),
                if (*this).only_captureless_lookbehinds_ {
                    std::ptr::null_mut::<usize>()
                } else {
                    Self::NewLookaroundClockArray(this, 0)
                },
                nfa_interpreter_u8_interpreter_thread_consumed_character::DidConsume,
            )
        } else {
            NfaInterpreter_u8_InterpreterThread::new(
                pc,
                Self::NewRegisterArray(this, kUndefinedRegisterValue),
                std::ptr::null_mut::<i32>(),
                std::ptr::null_mut::<usize>(),
                std::ptr::null_mut::<usize>(),
                std::ptr::null_mut::<usize>(),
                nfa_interpreter_u8_interpreter_thread_consumed_character::DidConsume,
            )
        }
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn NewEmptyThread(this: *mut Self, pc: i32) -> NfaInterpreter_u16_InterpreterThread {
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            NfaInterpreter_u16_InterpreterThread::new(
                pc,
                Self::NewRegisterArray(this, kUndefinedRegisterValue),
                if (*this).only_captureless_lookbehinds_ {
                    std::ptr::null_mut::<i32>()
                } else {
                    Self::NewLookaroundMatchIndexArray(this, kUndefinedMatchIndexValue)
                },
                Self::NewQuantifierClockArray(this, 0),
                Self::NewCaptureClockArray(this, 0),
                if (*this).only_captureless_lookbehinds_ {
                    std::ptr::null_mut::<usize>()
                } else {
                    Self::NewLookaroundClockArray(this, 0)
                },
                nfa_interpreter_u16_interpreter_thread_consumed_character::DidConsume,
            )
        } else {
            NfaInterpreter_u16_InterpreterThread::new(
                pc,
                Self::NewRegisterArray(this, kUndefinedRegisterValue),
                std::ptr::null_mut::<i32>(),
                std::ptr::null_mut::<usize>(),
                std::ptr::null_mut::<usize>(),
                std::ptr::null_mut::<usize>(),
                nfa_interpreter_u16_interpreter_thread_consumed_character::DidConsume,
            )
        }
    }
}

impl NfaInterpreter_u8 {
    // Creates an `InterpreterThread` at the given pc and allocates its arrays.
    // The clocks' arrays are set to `nullptr` if irrelevant. All arrays are left
    // uninitialized.
    #[inline]
    pub unsafe fn NewUninitializedThread(this: *mut Self, pc: i32) -> NfaInterpreter_u8_InterpreterThread {
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            NfaInterpreter_u8_InterpreterThread::new(
                pc,
                Self::NewRegisterArrayUninitialized(this),
                if (*this).only_captureless_lookbehinds_ {
                    std::ptr::null_mut::<i32>()
                } else {
                    Self::NewLookaroundMatchIndexArrayUninitialized(this)
                },
                Self::NewQuantifierClockArrayUninitialized(this),
                Self::NewCaptureClockArrayUninitialized(this),
                if (*this).only_captureless_lookbehinds_ {
                    std::ptr::null_mut::<usize>()
                } else {
                    Self::NewLookaroundClockArrayUninitialized(this)
                },
                nfa_interpreter_u8_interpreter_thread_consumed_character::DidConsume,
            )
        } else {
            NfaInterpreter_u8_InterpreterThread::new(
                pc,
                Self::NewRegisterArrayUninitialized(this),
                std::ptr::null_mut::<i32>(),
                std::ptr::null_mut::<usize>(),
                std::ptr::null_mut::<usize>(),
                std::ptr::null_mut::<usize>(),
                nfa_interpreter_u8_interpreter_thread_consumed_character::DidConsume,
            )
        }
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn NewUninitializedThread(this: *mut Self, pc: i32) -> NfaInterpreter_u16_InterpreterThread {
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            NfaInterpreter_u16_InterpreterThread::new(
                pc,
                Self::NewRegisterArrayUninitialized(this),
                if (*this).only_captureless_lookbehinds_ {
                    std::ptr::null_mut::<i32>()
                } else {
                    Self::NewLookaroundMatchIndexArrayUninitialized(this)
                },
                Self::NewQuantifierClockArrayUninitialized(this),
                Self::NewCaptureClockArrayUninitialized(this),
                if (*this).only_captureless_lookbehinds_ {
                    std::ptr::null_mut::<usize>()
                } else {
                    Self::NewLookaroundClockArrayUninitialized(this)
                },
                nfa_interpreter_u16_interpreter_thread_consumed_character::DidConsume,
            )
        } else {
            NfaInterpreter_u16_InterpreterThread::new(
                pc,
                Self::NewRegisterArrayUninitialized(this),
                std::ptr::null_mut::<i32>(),
                std::ptr::null_mut::<usize>(),
                std::ptr::null_mut::<usize>(),
                std::ptr::null_mut::<usize>(),
                nfa_interpreter_u16_interpreter_thread_consumed_character::DidConsume,
            )
        }
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn GetFilteredRegisters(
        this: *mut Self,
        mut main_thread: NfaInterpreter_u8_InterpreterThread,
        filtered_registers: *mut Vector_i32,
    ) -> i32 {
        if !(*this).only_captureless_lookbehinds_ {
            let err_code = Self::FillLookaroundCaptures(this, &raw mut main_thread);
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
        }
        let registers = Self::GetRegisterArray(this, main_thread);
        if (*this).filter_groups_pc_.base.base.base.base.base.__Cr_has_value_const_aec2f() {
            *filtered_registers = Vector_i32::new_i32_ptr(
                Self::NewRegisterArray(this, kUndefinedRegisterValue),
                (*this).register_count_per_match_ as usize,
            );
            *(*filtered_registers).op_index(0) = *registers.op_index(0);
            *(*filtered_registers).op_index(1) = *registers.op_index(1);
            *filtered_registers = FilterGroups::Filter(
                *optional_i32::__Cr_op_deref_ddeea(&raw mut (*this).filter_groups_pc_),
                Self::GetRegisterArray(this, main_thread),
                Self::GetQuantifierClockArray(this, main_thread),
                Self::GetCaptureClockArray(this, main_thread),
                if (*this).only_captureless_lookbehinds_ {
                    optional_Vector_usize::new(nullopt)
                } else {
                    optional_Vector_usize::new_Vector_usize_0(Self::GetLookaroundClockArray(this, main_thread))
                },
                *filtered_registers,
                (*this).bytecode_,
                (*this).zone_,
            );
        } else {
            *filtered_registers = registers;
        }
        RegExp::kInternalRegExpSuccess
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn GetFilteredRegisters(
        this: *mut Self,
        mut main_thread: NfaInterpreter_u16_InterpreterThread,
        filtered_registers: *mut Vector_i32,
    ) -> i32 {
        if !(*this).only_captureless_lookbehinds_ {
            let err_code = Self::FillLookaroundCaptures(this, &raw mut main_thread);
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
        }
        let registers = Self::GetRegisterArray(this, main_thread);
        if (*this).filter_groups_pc_.base.base.base.base.base.__Cr_has_value_const_aec2f() {
            *filtered_registers = Vector_i32::new_i32_ptr(
                Self::NewRegisterArray(this, kUndefinedRegisterValue),
                (*this).register_count_per_match_ as usize,
            );
            *(*filtered_registers).op_index(0) = *registers.op_index(0);
            *(*filtered_registers).op_index(1) = *registers.op_index(1);
            *filtered_registers = FilterGroups::Filter(
                *optional_i32::__Cr_op_deref_ddeea(&raw mut (*this).filter_groups_pc_),
                Self::GetRegisterArray(this, main_thread),
                Self::GetQuantifierClockArray(this, main_thread),
                Self::GetCaptureClockArray(this, main_thread),
                if (*this).only_captureless_lookbehinds_ {
                    optional_Vector_usize::new(nullopt)
                } else {
                    optional_Vector_usize::new_Vector_usize_0(Self::GetLookaroundClockArray(this, main_thread))
                },
                *filtered_registers,
                (*this).bytecode_,
                (*this).zone_,
            );
        } else {
            *filtered_registers = registers;
        }
        RegExp::kInternalRegExpSuccess
    }
}

impl NfaInterpreter_u8 {
    #[inline]
    pub unsafe fn DestroyThread(this: *mut Self, t: NfaInterpreter_u8_InterpreterThread) {
        Self::FreeRegisterArray(this, t.register_array_begin);
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            Self::FreeQuantifierClockArray(this, t.quantifier_clock_array_begin);
            Self::FreeCaptureClockArray(this, t.captures_clock_array_begin);
            if !(*this).only_captureless_lookbehinds_ {
                Self::FreeLookaroundClockArray(this, t.lookaround_clock_array_begin);
                Self::FreeLookaroundMatchIndexArray(this, t.lookaround_match_index_array_begin);
            }
        }
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn DestroyThread(this: *mut Self, t: NfaInterpreter_u16_InterpreterThread) {
        Self::FreeRegisterArray(this, t.register_array_begin);
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            Self::FreeQuantifierClockArray(this, t.quantifier_clock_array_begin);
            Self::FreeCaptureClockArray(this, t.captures_clock_array_begin);
            if !(*this).only_captureless_lookbehinds_ {
                Self::FreeLookaroundClockArray(this, t.lookaround_clock_array_begin);
                Self::FreeLookaroundMatchIndexArray(this, t.lookaround_match_index_array_begin);
            }
        }
    }
}

impl NfaInterpreter_u8 {
    // It is redundant to have two threads t, t0 execute at the same PC and
    // consumed_since_last_quantifier values, because one of t, t0 matches iff the
    // other does.  We can thus discard the one with lower priority.  We check
    // whether a thread executed at some PC value by recording for every possible
    // value of PC what the value of input_index_ was the last time a thread
    // executed at PC. If a thread tries to continue execution at a PC value that
    // we have seen before at the current input index, we abort it. (We execute
    // threads with higher priority first, so the second thread is guaranteed to
    // have lower priority.)
    //
    // Check whether we've seen an active thread with a given pc and
    // consumed_since_last_quantifier value since the last increment of
    // `input_index_`.
    #[inline]
    pub unsafe fn IsPcProcessed(
        this: *mut Self,
        pc: i32,
        consumed_since_last_quantifier: NfaInterpreter_u8_InterpreterThread_ConsumedCharacter,
    ) -> bool {
        match consumed_since_last_quantifier {
            nfa_interpreter_u8_interpreter_thread_consumed_character::DidConsume => {
                return (*(*this).pc_last_input_index_.op_index(pc as usize)).having_consumed_character
                    == (*this).input_index_;
            }
            nfa_interpreter_u8_interpreter_thread_consumed_character::DidNotConsume => {
                return (*(*this).pc_last_input_index_.op_index(pc as usize)).not_having_consumed_character
                    == (*this).input_index_;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn IsPcProcessed(
        this: *mut Self,
        pc: i32,
        consumed_since_last_quantifier: NfaInterpreter_u16_InterpreterThread_ConsumedCharacter,
    ) -> bool {
        match consumed_since_last_quantifier {
            nfa_interpreter_u16_interpreter_thread_consumed_character::DidConsume => {
                return (*(*this).pc_last_input_index_.op_index(pc as usize)).having_consumed_character
                    == (*this).input_index_;
            }
            nfa_interpreter_u16_interpreter_thread_consumed_character::DidNotConsume => {
                return (*(*this).pc_last_input_index_.op_index(pc as usize)).not_having_consumed_character
                    == (*this).input_index_;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl NfaInterpreter_u8 {
    // Mark a pc as having been processed since the last increment of
    // `input_index_`.
    #[inline]
    pub unsafe fn MarkPcProcessed(
        this: *mut Self,
        pc: i32,
        consumed_since_last_quantifier: NfaInterpreter_u8_InterpreterThread_ConsumedCharacter,
    ) {
        match consumed_since_last_quantifier {
            nfa_interpreter_u8_interpreter_thread_consumed_character::DidConsume => {
                (*(*this).pc_last_input_index_.op_index(pc as usize)).having_consumed_character = (*this).input_index_;
            }
            nfa_interpreter_u8_interpreter_thread_consumed_character::DidNotConsume => {
                (*(*this).pc_last_input_index_.op_index(pc as usize)).not_having_consumed_character =
                    (*this).input_index_;
            }
            _ => {}
        }
    }
}

impl NfaInterpreter_u16 {
    #[inline]
    pub unsafe fn MarkPcProcessed(
        this: *mut Self,
        pc: i32,
        consumed_since_last_quantifier: NfaInterpreter_u16_InterpreterThread_ConsumedCharacter,
    ) {
        match consumed_since_last_quantifier {
            nfa_interpreter_u16_interpreter_thread_consumed_character::DidConsume => {
                (*(*this).pc_last_input_index_.op_index(pc as usize)).having_consumed_character = (*this).input_index_;
            }
            nfa_interpreter_u16_interpreter_thread_consumed_character::DidNotConsume => {
                (*(*this).pc_last_input_index_.op_index(pc as usize)).not_having_consumed_character =
                    (*this).input_index_;
            }
            _ => {}
        }
    }
}

// Stores the last input index at which a thread was activated for a given pc.
// Two values are stored, depending on the value
// consumed_since_last_quantifier of the thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NfaInterpreter_u8_LastInputIndex {
    pub having_consumed_character: i32,
    pub not_having_consumed_character: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NfaInterpreter_u16_LastInputIndex {
    pub having_consumed_character: i32,
    pub not_having_consumed_character: i32,
}

impl NfaInterpreter_u8_LastInputIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self::new_i32(-1, -1) }
}

impl NfaInterpreter_u16_LastInputIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self::new_i32(-1, -1) }
}

impl NfaInterpreter_u8_LastInputIndex {
    #[inline]
    pub unsafe fn new_i32(having_consumed_character: i32, not_having_consumed_character: i32) -> Self {
        Self { having_consumed_character, not_having_consumed_character }
    }
}

impl NfaInterpreter_u16_LastInputIndex {
    #[inline]
    pub unsafe fn new_i32(having_consumed_character: i32, not_having_consumed_character: i32) -> Self {
        Self { having_consumed_character, not_having_consumed_character }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NfaInterpreter_u8_LookaroundInfo {
    pub match_pc: i32,
    pub capture_pc: i32,
    pub type_: Lookaround_Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NfaInterpreter_u16_LookaroundInfo {
    pub match_pc: i32,
    pub capture_pc: i32,
    pub type_: Lookaround_Type,
}

impl ExperimentalRegExpInterpreter {
    pub unsafe fn FindMatches(
        isolate: *mut Isolate,
        call_origin: RegExp_CallOrigin,
        bytecode: Tagged_TrustedByteArray,
        register_count_per_match: i32,
        input: Tagged_String_,
        start_index: i32,
        output_registers: *mut i32,
        output_register_count: i32,
        zone: *mut Zone,
    ) -> i32 {
        let no_gc = DisallowGarbageCollection::new();
        if {
            let mut t_1 = rt::room!(String__FlatContent);
            String_::GetFlatContent(&raw mut t_1, input.op_arrow(), &raw const no_gc);
            String__FlatContent::IsOneByte(&raw mut t_1)
        } {
            rt::large!(interpreter, NfaInterpreter_u8);
            NfaInterpreter_u8::ctor(
                interpreter,
                isolate,
                call_origin,
                bytecode,
                register_count_per_match,
                input,
                start_index,
                zone,
            );
            let _interpreter = rt::guard(interpreter);
            NfaInterpreter_u8::FindMatches(interpreter, output_registers, output_register_count)
        } else {
            rt::large!(interpreter, NfaInterpreter_u16);
            NfaInterpreter_u16::ctor(
                interpreter,
                isolate,
                call_origin,
                bytecode,
                register_count_per_match,
                input,
                start_index,
                zone,
            );
            let _interpreter_2 = rt::guard(interpreter);
            NfaInterpreter_u16::FindMatches(interpreter, output_registers, output_register_count)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalRegExpInterpreter {
    pub _empty: u8,
}
