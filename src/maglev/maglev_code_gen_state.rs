// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-code-gen-state-inl.h, src/maglev/maglev-code-gen-state.h

use crate::lib::unordered_set::UnorderedSetEqualToHeapObject;
use crate::lib::utility::exchange_vector_move;
use crate::lib::vector::{
    VectorBasicBlockPtrAllocator_2, VectorDeferredCodeInfo, VectorEagerDeoptInfo, VectorLazyDeoptInfo,
    VectorMaglevVariableInfo, VectorNodeBase_2,
};
use crate::src::codegen::label::Label;
use crate::src::codegen::maglev_safepoint_table::MaglevSafepointTableBuilder;
use crate::src::codegen::source_position_table::SourcePositionTableBuilder;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{MAX_UINT32, SYSTEM_POINTER_SIZE};
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::handles::handles::Handle;
use crate::src::maglev::maglev_assembler::MaglevAssembler;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_ir::{EagerDeoptInfo, Input, LazyDeoptInfo, NodeBase};
use crate::src::maglev::maglev_regalloc_node_info::ValueLocation;
use crate::src::objects::heap_object::HeapObject;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCodeInfo {
    pub vptr: *const rt::Table,
    pub deferred_code_label: Label,
}

impl DeferredCodeInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const DEFERRED_CODE_INFO_VTABLE.0.0.slots as *const rt::Table,
            deferred_code_label: Label::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCodeInfoVtable {
    pub generate: unsafe fn(*mut DeferredCodeInfo, *mut MaglevAssembler),
}

pub static DEFERRED_CODE_INFO_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoVtable { generate: |p0, p1| rt::pure_virtual() },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCodeGenState {
    pub compilation_info: *mut MaglevCompilationInfo,
    pub safepoint_table_builder: *mut MaglevSafepointTableBuilder,
    pub source_position_table_builder: *mut SourcePositionTableBuilder,
    pub maglev_variables: VectorMaglevVariableInfo,
    pub deferred_code: VectorDeferredCodeInfo,
    pub eager_deopts: VectorEagerDeoptInfo,
    pub lazy_deopts: VectorLazyDeoptInfo,
    pub handlers: VectorNodeBase_2,
    pub retained_objects: UnorderedSetEqualToHeapObject,
    pub untagged_slots: i32,
    pub tagged_slots: i32,
    pub max_deopted_stack_size: u32,
    pub max_call_stack_args: u32,
    /// Entry point label for recursive calls.
    pub entry_label: Label,
    pub osr_entry: Label,
    /// Cached jump targets skipping empty blocks.
    pub real_jump_target: VectorBasicBlockPtrAllocator_2,
}

impl MaglevCodeGenState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorBasicBlockPtrAllocator_2::destroy(&raw mut (*this).real_jump_target);
        UnorderedSetEqualToHeapObject::destroy(&raw mut (*this).retained_objects);
        VectorNodeBase_2::destroy(&raw mut (*this).handlers);
        VectorLazyDeoptInfo::destroy(&raw mut (*this).lazy_deopts);
        VectorEagerDeoptInfo::destroy(&raw mut (*this).eager_deopts);
        VectorDeferredCodeInfo::destroy(&raw mut (*this).deferred_code);
        VectorMaglevVariableInfo::destroy(&raw mut (*this).maglev_variables);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        compilation_info: *mut MaglevCompilationInfo,
        safepoint_table_builder: *mut MaglevSafepointTableBuilder,
        source_position_table_builder: *mut SourcePositionTableBuilder,
        max_block_id: u32,
    ) {
        (*this).compilation_info = compilation_info;
        (*this).safepoint_table_builder = safepoint_table_builder;
        (*this).source_position_table_builder = source_position_table_builder;
        (*this).maglev_variables = VectorMaglevVariableInfo::new();
        (*this).deferred_code = VectorDeferredCodeInfo::new();
        (*this).eager_deopts = VectorEagerDeoptInfo::new();
        (*this).lazy_deopts = VectorLazyDeoptInfo::new();
        (*this).handlers = VectorNodeBase_2::new();
        (*this).retained_objects = UnorderedSetEqualToHeapObject::new();
        (*this).untagged_slots = 0;
        (*this).tagged_slots = 0;
        (*this).max_deopted_stack_size = MAX_UINT32;
        (*this).max_call_stack_args = MAX_UINT32;
        (*this).entry_label = Label::new();
        (*this).osr_entry = Label::new();
        VectorBasicBlockPtrAllocator_2::construct(&raw mut (*this).real_jump_target, max_block_id as usize);
    }

    #[inline]
    pub unsafe fn set_tagged_slots(this: *mut Self, slots: i32) { (*this).tagged_slots = slots; }

    #[inline]
    pub unsafe fn set_untagged_slots(this: *mut Self, slots: i32) { (*this).untagged_slots = slots; }

    #[inline]
    pub unsafe fn push_deferred_code(this: *mut Self, deferred_code: *mut DeferredCodeInfo) {
        VectorDeferredCodeInfo::push_back(&raw mut (*this).deferred_code, deferred_code);
    }

    #[inline]
    pub unsafe fn deferred_code(this: *const Self) -> *const VectorDeferredCodeInfo { &raw const (*this).deferred_code }

    #[inline]
    pub unsafe fn take_deferred_code(ret: *mut VectorDeferredCodeInfo, this: *mut Self) {
        exchange_vector_move::<*mut DeferredCodeInfo>(
            ret,
            &raw mut (*this).deferred_code,
            &mut rt::scoped(VectorDeferredCodeInfo::new()).0,
        );
    }

    #[inline]
    pub unsafe fn push_eager_deopt(this: *mut Self, info: *mut EagerDeoptInfo) {
        VectorEagerDeoptInfo::push_back(&raw mut (*this).eager_deopts, info);
    }

    #[inline]
    pub unsafe fn push_lazy_deopt(this: *mut Self, info: *mut LazyDeoptInfo) {
        VectorLazyDeoptInfo::push_back(&raw mut (*this).lazy_deopts, info);
    }

    #[inline]
    pub unsafe fn eager_deopts(this: *const Self) -> *const VectorEagerDeoptInfo { &raw const (*this).eager_deopts }

    #[inline]
    pub unsafe fn lazy_deopts(this: *const Self) -> *const VectorLazyDeoptInfo { &raw const (*this).lazy_deopts }

    #[inline]
    pub unsafe fn push_handler_info(this: *mut Self, node: *mut NodeBase) {
        VectorNodeBase_2::push_back(&raw mut (*this).handlers, node);
    }

    #[inline]
    pub unsafe fn handlers(this: *const Self) -> *const VectorNodeBase_2 { &raw const (*this).handlers }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker {
        MaglevCompilationInfo::broker((*this).compilation_info)
    }

    #[inline]
    pub unsafe fn graph_labeller(this: *const Self) -> *mut MaglevGraphLabeller {
        MaglevCompilationInfo::graph_labeller((*this).compilation_info)
    }

    #[inline]
    pub unsafe fn stack_slots(this: *const Self) -> i32 { (*this).untagged_slots.wrapping_add((*this).tagged_slots) }

    #[inline]
    pub unsafe fn tagged_slots(this: *const Self) -> i32 { (*this).tagged_slots }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> u16 {
        MaglevCompilationUnit::parameter_count(MaglevCompilationInfo::toplevel_compilation_unit(
            (*this).compilation_info,
        ))
    }

    #[inline]
    pub unsafe fn compilation_info(this: *const Self) -> *mut MaglevCompilationInfo { (*this).compilation_info }

    #[inline]
    pub unsafe fn safepoint_table_builder(this: *const Self) -> *mut MaglevSafepointTableBuilder {
        (*this).safepoint_table_builder
    }

    #[inline]
    pub unsafe fn source_position_table_builder(this: *const Self) -> *mut SourcePositionTableBuilder {
        (*this).source_position_table_builder
    }

    #[inline]
    pub unsafe fn entry_label(this: *mut Self) -> *mut Label { &raw mut (*this).entry_label }

    #[inline]
    pub unsafe fn set_max_deopted_stack_size(this: *mut Self, max_deopted_stack_size: u32) {
        (*this).max_deopted_stack_size = max_deopted_stack_size;
    }

    #[inline]
    pub unsafe fn set_max_call_stack_args_(this: *mut Self, max_call_stack_args: u32) {
        (*this).max_call_stack_args = max_call_stack_args;
    }

    #[inline]
    pub unsafe fn stack_check_offset(this: *mut Self) -> u32 {
        let parameter_slots = MaglevCompilationUnit::parameter_count(MaglevCompilationInfo::toplevel_compilation_unit(
            (*this).compilation_info,
        )) as i32;
        let stack_slots = (*this).tagged_slots.wrapping_add((*this).untagged_slots) as u32;
        let optimized_frame_height = (parameter_slots * SYSTEM_POINTER_SIZE + StandardFrameConstants::FIXED_FRAME_SIZE)
            .wrapping_add((stack_slots as i32).wrapping_mul(SYSTEM_POINTER_SIZE));
        let signed_max_unoptimized_frame_height = (*this).max_deopted_stack_size as i32;
        // The offset is either the delta between the optimized frames and the
        // interpreted frame, or the maximal number of bytes pushed to the stack
        // while preparing for function calls, whichever is bigger.
        let frame_height_delta = signed_max_unoptimized_frame_height.wrapping_sub(optimized_frame_height).max(0) as u32;
        let max_pushed_argument_bytes = (*this).max_call_stack_args.wrapping_mul(SYSTEM_POINTER_SIZE as u32);
        frame_height_delta.max(max_pushed_argument_bytes)
    }

    #[inline]
    pub unsafe fn osr_entry(this: *mut Self) -> *mut Label { &raw mut (*this).osr_entry }

    #[inline]
    pub unsafe fn retain(this: *mut Self, heap_object: Handle<HeapObject>) {
        UnorderedSetEqualToHeapObject::insert_x(&raw mut (*this).retained_objects, &raw const heap_object);
    }

    #[inline]
    pub unsafe fn retained_objects(this: *const Self) -> *const UnorderedSetEqualToHeapObject {
        &raw const (*this).retained_objects
    }
}

#[inline]
pub unsafe fn to_register(operand: *const InstructionOperand) -> Register {
    AllocatedOperand::cast_instruction_operand(operand).base.get_register()
}

#[inline]
pub unsafe fn to_double_register(operand: *const InstructionOperand) -> XMMRegister {
    AllocatedOperand::cast_instruction_operand(operand).base.get_double_register()
}

pub trait ToRegisterT<RegisterT>: Sized {
    unsafe fn to_register_t(operand: *const InstructionOperand) -> RegisterT;
}

#[inline]
pub unsafe fn to_register_t_register(operand: *const InstructionOperand) -> Register { to_register(operand) }

#[inline]
pub unsafe fn to_register_t_xmm_register(operand: *const InstructionOperand) -> XMMRegister {
    to_double_register(operand)
}

impl ToRegisterT<Register> for *const InstructionOperand {
    #[inline(always)]
    unsafe fn to_register_t(operand: Self) -> Register { to_register_t_register(operand) }
}

impl ToRegisterT<XMMRegister> for *const InstructionOperand {
    #[inline(always)]
    unsafe fn to_register_t(operand: Self) -> XMMRegister { to_register_t_xmm_register(operand) }
}

#[inline]
pub unsafe fn to_register_value_location(location: *const ValueLocation) -> Register {
    to_register(ValueLocation::operand(location))
}

#[inline]
pub unsafe fn to_register_input(input: Input) -> Register { to_register(input.operand()) }

#[inline]
pub unsafe fn to_double_register_value_location(location: *const ValueLocation) -> XMMRegister {
    to_double_register(ValueLocation::operand(location))
}

#[inline]
pub unsafe fn to_double_register_input(input: Input) -> XMMRegister { to_double_register(input.operand()) }

impl MaglevCodeGenState {
    #[inline]
    pub unsafe fn real_jump_target(this: *mut Self, block: *mut BasicBlock) -> *mut BasicBlock {
        if (*VectorBasicBlockPtrAllocator_2::index(&raw mut (*this).real_jump_target, BasicBlock::id(block) as usize))
            .is_null()
        {
            *VectorBasicBlockPtrAllocator_2::index(&raw mut (*this).real_jump_target, BasicBlock::id(block) as usize) =
                BasicBlock::compute_real_jump_target(block);
        }
        *VectorBasicBlockPtrAllocator_2::index(&raw mut (*this).real_jump_target, BasicBlock::id(block) as usize)
    }
}
