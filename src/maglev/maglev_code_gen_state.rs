// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-code-gen-state-inl.h, src/maglev/maglev-code-gen-state.h

use crate::lib::__utility::exchange::__Cr_exchange_T_T_42_dec93;
use crate::lib::__vector::vector::{
    __Cr_vector_BasicBlock_ptr_65289, vector_DeferredCodeInfo_ptr, vector_EagerDeoptInfo_ptr, vector_LazyDeoptInfo_ptr,
    vector_MaglevVariableInfo, vector_NodeBase_ptr,
};
use crate::lib::unordered_set::unordered_set_Handle_HeapObject_hash_equal_to;
use crate::src::codegen::label::Label;
use crate::src::codegen::maglev_safepoint_table::MaglevSafepointTableBuilder;
use crate::src::codegen::source_position_table::SourcePositionTableBuilder;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{kMaxUInt32, kSystemPointerSize};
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

impl MaglevCodeGenState {
    #[inline]
    pub unsafe fn RealJumpTarget(this: *mut Self, block: *mut BasicBlock) -> *mut BasicBlock {
        if (*__Cr_vector_BasicBlock_ptr_65289::op_index(
            &raw mut (*this).real_jump_target_,
            BasicBlock::id(block) as usize,
        ))
        .is_null()
        {
            *__Cr_vector_BasicBlock_ptr_65289::op_index(
                &raw mut (*this).real_jump_target_,
                BasicBlock::id(block) as usize,
            ) = BasicBlock::ComputeRealJumpTarget(block);
        }
        *__Cr_vector_BasicBlock_ptr_65289::op_index(&raw mut (*this).real_jump_target_, BasicBlock::id(block) as usize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCodeInfo_vtable {
    pub Generate: unsafe fn(*mut DeferredCodeInfo, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCodeInfo {
    pub vptr: *const rt::Table,
    pub deferred_code_label: Label,
}

pub static DeferredCodeInfo_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfo_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfo_vtable { Generate: |p0, p1| rt::pure_virtual() },
},));

impl DeferredCodeInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const DeferredCodeInfo_VTABLE.0.0.slots as *const rt::Table,
            deferred_code_label: Label::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCodeGenState {
    pub compilation_info_: *mut MaglevCompilationInfo,
    pub safepoint_table_builder_: *mut MaglevSafepointTableBuilder,
    pub source_position_table_builder_: *mut SourcePositionTableBuilder,
    pub maglev_variables_: vector_MaglevVariableInfo,
    pub deferred_code_: vector_DeferredCodeInfo_ptr,
    pub eager_deopts_: vector_EagerDeoptInfo_ptr,
    pub lazy_deopts_: vector_LazyDeoptInfo_ptr,
    pub handlers_: vector_NodeBase_ptr,
    pub retained_objects_: unordered_set_Handle_HeapObject_hash_equal_to,
    pub untagged_slots_: i32,
    pub tagged_slots_: i32,
    pub max_deopted_stack_size_: u32,
    pub max_call_stack_args_: u32,
    /// Entry point label for recursive calls.
    pub entry_label_: Label,
    pub osr_entry_: Label,
    /// Cached jump targets skipping empty blocks.
    pub real_jump_target_: __Cr_vector_BasicBlock_ptr_65289,
}

impl MaglevCodeGenState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_BasicBlock_ptr_65289::__Cr_dtor_6810b(&raw mut (*this).real_jump_target_);
        unordered_set_Handle_HeapObject_hash_equal_to::__Cr_dtor_eee2f(&raw mut (*this).retained_objects_);
        vector_NodeBase_ptr::__Cr_dtor_6810b(&raw mut (*this).handlers_);
        vector_LazyDeoptInfo_ptr::__Cr_dtor_6810b(&raw mut (*this).lazy_deopts_);
        vector_EagerDeoptInfo_ptr::__Cr_dtor_6810b(&raw mut (*this).eager_deopts_);
        vector_DeferredCodeInfo_ptr::__Cr_dtor_6810b(&raw mut (*this).deferred_code_);
        vector_MaglevVariableInfo::__Cr_dtor_6810b(&raw mut (*this).maglev_variables_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        compilation_info: *mut MaglevCompilationInfo,
        safepoint_table_builder: *mut MaglevSafepointTableBuilder,
        source_position_table_builder: *mut SourcePositionTableBuilder,
        max_block_id: u32,
    ) {
        (*this).compilation_info_ = compilation_info;
        (*this).safepoint_table_builder_ = safepoint_table_builder;
        (*this).source_position_table_builder_ = source_position_table_builder;
        (*this).maglev_variables_ = vector_MaglevVariableInfo::new();
        (*this).deferred_code_ = vector_DeferredCodeInfo_ptr::new();
        (*this).eager_deopts_ = vector_EagerDeoptInfo_ptr::new();
        (*this).lazy_deopts_ = vector_LazyDeoptInfo_ptr::new();
        (*this).handlers_ = vector_NodeBase_ptr::new();
        (*this).retained_objects_ = unordered_set_Handle_HeapObject_hash_equal_to::new();
        (*this).untagged_slots_ = 0;
        (*this).tagged_slots_ = 0;
        (*this).max_deopted_stack_size_ = kMaxUInt32;
        (*this).max_call_stack_args_ = kMaxUInt32;
        (*this).entry_label_ = Label::new();
        (*this).osr_entry_ = Label::new();
        __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_usize_62ffd(
            &raw mut (*this).real_jump_target_,
            max_block_id as usize,
        );
    }

    #[inline]
    pub unsafe fn set_tagged_slots(this: *mut Self, slots: i32) { (*this).tagged_slots_ = slots; }

    #[inline]
    pub unsafe fn set_untagged_slots(this: *mut Self, slots: i32) { (*this).untagged_slots_ = slots; }

    #[inline]
    pub unsafe fn PushDeferredCode(this: *mut Self, deferred_code: *mut DeferredCodeInfo) {
        vector_DeferredCodeInfo_ptr::__Cr_push_back_T_7444b(&raw mut (*this).deferred_code_, deferred_code);
    }

    #[inline]
    pub unsafe fn deferred_code(this: *const Self) -> *const vector_DeferredCodeInfo_ptr {
        &raw const (*this).deferred_code_
    }

    #[inline]
    pub unsafe fn TakeDeferredCode(ret: *mut vector_DeferredCodeInfo_ptr, this: *mut Self) {
        __Cr_exchange_T_T_42_dec93::<*mut DeferredCodeInfo>(
            ret,
            &raw mut (*this).deferred_code_,
            &mut rt::scoped(vector_DeferredCodeInfo_ptr::new()).0,
        );
    }

    #[inline]
    pub unsafe fn PushEagerDeopt(this: *mut Self, info: *mut EagerDeoptInfo) {
        vector_EagerDeoptInfo_ptr::__Cr_push_back_T_7444b(&raw mut (*this).eager_deopts_, info);
    }

    #[inline]
    pub unsafe fn PushLazyDeopt(this: *mut Self, info: *mut LazyDeoptInfo) {
        vector_LazyDeoptInfo_ptr::__Cr_push_back_T_7444b(&raw mut (*this).lazy_deopts_, info);
    }

    #[inline]
    pub unsafe fn eager_deopts(this: *const Self) -> *const vector_EagerDeoptInfo_ptr {
        &raw const (*this).eager_deopts_
    }

    #[inline]
    pub unsafe fn lazy_deopts(this: *const Self) -> *const vector_LazyDeoptInfo_ptr { &raw const (*this).lazy_deopts_ }

    #[inline]
    pub unsafe fn PushHandlerInfo(this: *mut Self, node: *mut NodeBase) {
        vector_NodeBase_ptr::__Cr_push_back_T_7444b(&raw mut (*this).handlers_, node);
    }

    #[inline]
    pub unsafe fn handlers(this: *const Self) -> *const vector_NodeBase_ptr { &raw const (*this).handlers_ }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker {
        MaglevCompilationInfo::broker((*this).compilation_info_)
    }

    #[inline]
    pub unsafe fn graph_labeller(this: *const Self) -> *mut MaglevGraphLabeller {
        MaglevCompilationInfo::graph_labeller((*this).compilation_info_)
    }

    #[inline]
    pub unsafe fn stack_slots(this: *const Self) -> i32 { (*this).untagged_slots_.wrapping_add((*this).tagged_slots_) }

    #[inline]
    pub unsafe fn tagged_slots(this: *const Self) -> i32 { (*this).tagged_slots_ }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> u16 {
        MaglevCompilationUnit::parameter_count(MaglevCompilationInfo::toplevel_compilation_unit(
            (*this).compilation_info_,
        ))
    }

    #[inline]
    pub unsafe fn compilation_info(this: *const Self) -> *mut MaglevCompilationInfo { (*this).compilation_info_ }

    #[inline]
    pub unsafe fn safepoint_table_builder(this: *const Self) -> *mut MaglevSafepointTableBuilder {
        (*this).safepoint_table_builder_
    }

    #[inline]
    pub unsafe fn source_position_table_builder(this: *const Self) -> *mut SourcePositionTableBuilder {
        (*this).source_position_table_builder_
    }

    #[inline]
    pub unsafe fn entry_label(this: *mut Self) -> *mut Label { &raw mut (*this).entry_label_ }

    #[inline]
    pub unsafe fn set_max_deopted_stack_size(this: *mut Self, max_deopted_stack_size: u32) {
        (*this).max_deopted_stack_size_ = max_deopted_stack_size;
    }

    #[inline]
    pub unsafe fn set_max_call_stack_args_(this: *mut Self, max_call_stack_args: u32) {
        (*this).max_call_stack_args_ = max_call_stack_args;
    }

    #[inline]
    pub unsafe fn stack_check_offset(this: *mut Self) -> u32 {
        let parameter_slots = MaglevCompilationUnit::parameter_count(MaglevCompilationInfo::toplevel_compilation_unit(
            (*this).compilation_info_,
        )) as i32;
        let stack_slots = (*this).tagged_slots_.wrapping_add((*this).untagged_slots_) as u32;
        let optimized_frame_height = parameter_slots
            .wrapping_mul(kSystemPointerSize)
            .wrapping_add(StandardFrameConstants::kFixedFrameSize)
            .wrapping_add((stack_slots as i32).wrapping_mul(kSystemPointerSize));
        let signed_max_unoptimized_frame_height = (*this).max_deopted_stack_size_ as i32;
        // The offset is either the delta between the optimized frames and the
        // interpreted frame, or the maximal number of bytes pushed to the stack
        // while preparing for function calls, whichever is bigger.
        let frame_height_delta = signed_max_unoptimized_frame_height.wrapping_sub(optimized_frame_height).max(0) as u32;
        let max_pushed_argument_bytes = (*this).max_call_stack_args_.wrapping_mul(kSystemPointerSize as u32);
        frame_height_delta.max(max_pushed_argument_bytes)
    }

    #[inline]
    pub unsafe fn osr_entry(this: *mut Self) -> *mut Label { &raw mut (*this).osr_entry_ }

    #[inline]
    pub unsafe fn Retain(this: *mut Self, heap_object: Handle<HeapObject>) {
        unordered_set_Handle_HeapObject_hash_equal_to::insert_Handle_HeapObject_ref(
            &raw mut (*this).retained_objects_,
            &raw const heap_object,
        );
    }

    #[inline]
    pub unsafe fn retained_objects(this: *const Self) -> *const unordered_set_Handle_HeapObject_hash_equal_to {
        &raw const (*this).retained_objects_
    }
}

#[inline]
pub unsafe fn ToRegister_InstructionOperand_ref(operand: *const InstructionOperand) -> Register {
    AllocatedOperand::cast_InstructionOperand_ref(operand).base.GetRegister()
}

#[inline]
pub unsafe fn ToDoubleRegister_InstructionOperand_ref(operand: *const InstructionOperand) -> XMMRegister {
    AllocatedOperand::cast_InstructionOperand_ref(operand).base.GetDoubleRegister()
}

#[inline]
pub unsafe fn ToRegisterT_Register(operand: *const InstructionOperand) -> Register {
    ToRegister_InstructionOperand_ref(operand)
}

#[inline]
pub unsafe fn ToRegisterT_XMMRegister(operand: *const InstructionOperand) -> XMMRegister {
    ToDoubleRegister_InstructionOperand_ref(operand)
}

#[inline]
pub unsafe fn ToRegister_ValueLocation_ref(location: *const ValueLocation) -> Register {
    ToRegister_InstructionOperand_ref(ValueLocation::operand_const(location))
}

#[inline]
pub unsafe fn ToRegister(input: Input) -> Register { ToRegister_InstructionOperand_ref(input.operand()) }

#[inline]
pub unsafe fn ToDoubleRegister_ValueLocation_ref(location: *const ValueLocation) -> XMMRegister {
    ToDoubleRegister_InstructionOperand_ref(ValueLocation::operand_const(location))
}

#[inline]
pub unsafe fn ToDoubleRegister(input: Input) -> XMMRegister { ToDoubleRegister_InstructionOperand_ref(input.operand()) }
