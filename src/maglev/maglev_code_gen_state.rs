// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-code-gen-state-inl.h, src/maglev/maglev-code-gen-state.h

use crate::lib::memory::allocator;
use crate::lib::unordered_set::UnorderedSetEqualToHeapObject;
use crate::lib::utility::exchange_vector;
use crate::lib::vector::vector;
use crate::src::codegen::label::Label;
use crate::src::codegen::maglev_safepoint_table::MaglevSafepointTableBuilder;
use crate::src::codegen::source_position_table::SourcePositionTableBuilder;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{MAX_UINT32, SYSTEM_POINTER_SIZE};
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::diagnostics::gdb_jit::MaglevVariableInfo;
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::handles::handles::Handle;
use crate::src::maglev::maglev_assembler::MaglevAssembler;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::ToRegisterT;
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
        Self { vptr: rt::table!(DEFERRED_CODE_INFO_VTABLE), deferred_code_label: Label::new() }
    }

    #[inline(always)]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        ((**(this as *const *const DeferredCodeInfoVtable)).generate)(this, masm)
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
    pub maglev_variables: vector<MaglevVariableInfo, allocator<MaglevVariableInfo>>,
    pub deferred_code: vector<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>>,
    pub eager_deopts: vector<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>>,
    pub lazy_deopts: vector<*mut LazyDeoptInfo, allocator<*mut LazyDeoptInfo>>,
    pub handlers: vector<*mut NodeBase, allocator<*mut NodeBase>>,
    pub retained_objects: UnorderedSetEqualToHeapObject,
    pub untagged_slots: i32,
    pub tagged_slots: i32,
    pub max_deopted_stack_size: u32,
    pub max_call_stack_args: u32,
    /// Entry point label for recursive calls.
    pub entry_label: Label,
    pub osr_entry: Label,
    /// Cached jump targets skipping empty blocks.
    pub real_jump_target: vector<*mut BasicBlock, allocator<*mut BasicBlock>>,
}

impl MaglevCodeGenState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut BasicBlock, allocator<*mut BasicBlock>>::destroy(&raw mut (*this).real_jump_target);
        UnorderedSetEqualToHeapObject::destroy(&raw mut (*this).retained_objects);
        vector::<*mut NodeBase, allocator<*mut NodeBase>>::destroy(&raw mut (*this).handlers);
        vector::<*mut LazyDeoptInfo, allocator<*mut LazyDeoptInfo>>::destroy(&raw mut (*this).lazy_deopts);
        vector::<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>>::destroy(&raw mut (*this).eager_deopts);
        vector::<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>>::destroy(&raw mut (*this).deferred_code);
        vector::<MaglevVariableInfo, allocator<MaglevVariableInfo>>::destroy(&raw mut (*this).maglev_variables);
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
        (*this).maglev_variables = vector::<MaglevVariableInfo, allocator<MaglevVariableInfo>>::new();
        (*this).deferred_code = vector::<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>>::new();
        (*this).eager_deopts = vector::<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>>::new();
        (*this).lazy_deopts = vector::<*mut LazyDeoptInfo, allocator<*mut LazyDeoptInfo>>::new();
        (*this).handlers = vector::<*mut NodeBase, allocator<*mut NodeBase>>::new();
        (*this).retained_objects = UnorderedSetEqualToHeapObject::new();
        (*this).untagged_slots = 0;
        (*this).tagged_slots = 0;
        (*this).max_deopted_stack_size = MAX_UINT32;
        (*this).max_call_stack_args = MAX_UINT32;
        (*this).entry_label = Label::new();
        (*this).osr_entry = Label::new();
        (*this).real_jump_target = vector::<*mut BasicBlock, allocator<*mut BasicBlock>>::with_n(max_block_id as usize);
    }

    #[inline]
    pub unsafe fn set_tagged_slots(this: *mut Self, slots: i32) { (*this).tagged_slots = slots; }

    #[inline]
    pub unsafe fn set_untagged_slots(this: *mut Self, slots: i32) { (*this).untagged_slots = slots; }

    #[inline]
    pub unsafe fn push_deferred_code(this: *mut Self, deferred_code: *mut DeferredCodeInfo) {
        vector::<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>>::push_back_copy(
            &raw mut (*this).deferred_code,
            deferred_code,
        );
    }

    #[inline]
    pub unsafe fn deferred_code(
        this: *const Self,
    ) -> *const vector<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>> {
        &raw const (*this).deferred_code
    }

    #[inline]
    pub unsafe fn take_deferred_code(
        ret: *mut vector<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>>,
        this: *mut Self,
    ) {
        exchange_vector::<*mut DeferredCodeInfo>(
            ret,
            &raw mut (*this).deferred_code,
            &mut rt::scoped(vector::<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>>::new()).0,
        );
    }

    #[inline]
    pub unsafe fn push_eager_deopt(this: *mut Self, info: *mut EagerDeoptInfo) {
        vector::<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>>::push_back_copy(
            &raw mut (*this).eager_deopts,
            info,
        );
    }

    #[inline]
    pub unsafe fn push_lazy_deopt(this: *mut Self, info: *mut LazyDeoptInfo) {
        vector::<*mut LazyDeoptInfo, allocator<*mut LazyDeoptInfo>>::push_back_copy(&raw mut (*this).lazy_deopts, info);
    }

    #[inline]
    pub unsafe fn eager_deopts(
        this: *const Self,
    ) -> *const vector<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>> {
        &raw const (*this).eager_deopts
    }

    #[inline]
    pub unsafe fn lazy_deopts(this: *const Self) -> *const vector<*mut LazyDeoptInfo, allocator<*mut LazyDeoptInfo>> {
        &raw const (*this).lazy_deopts
    }

    #[inline]
    pub unsafe fn push_handler_info(this: *mut Self, node: *mut NodeBase) {
        vector::<*mut NodeBase, allocator<*mut NodeBase>>::push_back_copy(&raw mut (*this).handlers, node);
    }

    #[inline]
    pub unsafe fn handlers(this: *const Self) -> *const vector<*mut NodeBase, allocator<*mut NodeBase>> {
        &raw const (*this).handlers
    }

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
        UnorderedSetEqualToHeapObject::insert_copy(&raw mut (*this).retained_objects, &raw const heap_object);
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

#[inline]
pub unsafe fn to_register_t_register(operand: *const InstructionOperand) -> Register { to_register(operand) }

#[inline]
pub unsafe fn to_register_t_xmm_register(operand: *const InstructionOperand) -> XMMRegister {
    to_double_register(operand)
}

rt::forward!(*const InstructionOperand as ToRegisterT<Register>: to_register_t(operand: Self) -> Register = to_register_t_register);
rt::forward!(*const InstructionOperand as ToRegisterT<XMMRegister>: to_register_t(operand: Self) -> XMMRegister = to_register_t_xmm_register);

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
        if (*vector::<*mut BasicBlock, allocator<*mut BasicBlock>>::index_mut(
            &raw mut (*this).real_jump_target,
            BasicBlock::id(block) as usize,
        ))
        .is_null()
        {
            *vector::<*mut BasicBlock, allocator<*mut BasicBlock>>::index_mut(
                &raw mut (*this).real_jump_target,
                BasicBlock::id(block) as usize,
            ) = BasicBlock::compute_real_jump_target(block);
        }
        *vector::<*mut BasicBlock, allocator<*mut BasicBlock>>::index_mut(
            &raw mut (*this).real_jump_target,
            BasicBlock::id(block) as usize,
        )
    }
}
