// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-code-gen-state-inl.h, src/maglev/maglev-code-gen-state.h

use std::ptr;
use crate::lib::memory::allocator;
use crate::lib::unordered_set::UnorderedSetEqualToHeapObject;
use crate::lib::utility::exchange_move;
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
use crate::src::handles::handles::Handle_2;
use crate::src::maglev::maglev_assembler::MaglevAssembler;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::ToRegisterT;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_ir::{EagerDeoptInfo, Input, LazyDeoptInfo, NodeBase};
use crate::src::maglev::maglev_regalloc_node_info::ValueLocation;
use crate::src::objects::heap_object::HeapObject;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::utils::utils::is_int32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCodeInfo {
    pub vptr: Ptr<rt::Table>,
    pub deferred_code_label: Label,
}

impl DeferredCodeInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(DEFERRED_CODE_INFO_VTABLE)), deferred_code_label: Label::new() }
    }

    #[inline(always)]
    pub unsafe fn generate(&self, masm: Ptr<MaglevAssembler>) {
        ((*self.p().cast::<Ptr<DeferredCodeInfoVtable>>()).generate)(self.p().raw(), masm.raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCodeInfoVtable {
    pub generate: unsafe fn(*mut DeferredCodeInfo, *mut MaglevAssembler),
}

pub static DEFERRED_CODE_INFO_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeferredCodeInfoVtable { generate: |p0, p1| rt::pure_virtual() },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCodeGenState {
    pub compilation_info: Ptr<MaglevCompilationInfo>,
    pub safepoint_table_builder: Ptr<MaglevSafepointTableBuilder>,
    pub source_position_table_builder: Ptr<SourcePositionTableBuilder>,
    pub maglev_variables: vector<MaglevVariableInfo, allocator<MaglevVariableInfo>>,
    pub deferred_code: vector<Ptr<DeferredCodeInfo>, allocator<Ptr<DeferredCodeInfo>>>,
    pub eager_deopts: vector<Ptr<EagerDeoptInfo>, allocator<Ptr<EagerDeoptInfo>>>,
    pub lazy_deopts: vector<Ptr<LazyDeoptInfo>, allocator<Ptr<LazyDeoptInfo>>>,
    pub handlers: vector<Ptr<NodeBase>, allocator<Ptr<NodeBase>>>,
    pub retained_objects: UnorderedSetEqualToHeapObject,
    pub untagged_slots: i32,
    pub tagged_slots: i32,
    pub max_deopted_stack_size: u32,
    pub max_call_stack_args: u32,
    /// Entry point label for recursive calls.
    pub entry_label: Label,
    pub osr_entry: Label,
    /// Cached jump targets skipping empty blocks.
    pub real_jump_target: vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>,
}

impl MaglevCodeGenState {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.real_jump_target.destroy();
        self.retained_objects.destroy();
        self.handlers.destroy();
        self.lazy_deopts.destroy();
        self.eager_deopts.destroy();
        self.deferred_code.destroy();
        self.maglev_variables.destroy();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        compilation_info: Ptr<MaglevCompilationInfo>,
        safepoint_table_builder: Ptr<MaglevSafepointTableBuilder>,
        source_position_table_builder: Ptr<SourcePositionTableBuilder>,
        max_block_id: u32,
    ) {
        self.m().compilation_info = compilation_info;
        self.m().safepoint_table_builder = safepoint_table_builder;
        self.m().source_position_table_builder = source_position_table_builder;
        self.m().maglev_variables = vector::<MaglevVariableInfo, allocator<MaglevVariableInfo>>::new();
        self.m().deferred_code = vector::<Ptr<DeferredCodeInfo>, allocator<Ptr<DeferredCodeInfo>>>::new();
        self.m().eager_deopts = vector::<Ptr<EagerDeoptInfo>, allocator<Ptr<EagerDeoptInfo>>>::new();
        self.m().lazy_deopts = vector::<Ptr<LazyDeoptInfo>, allocator<Ptr<LazyDeoptInfo>>>::new();
        self.m().handlers = vector::<Ptr<NodeBase>, allocator<Ptr<NodeBase>>>::new();
        self.m().retained_objects = UnorderedSetEqualToHeapObject::new();
        self.m().untagged_slots = 0;
        self.m().tagged_slots = 0;
        self.m().max_deopted_stack_size = MAX_UINT32;
        self.m().max_call_stack_args = MAX_UINT32;
        self.m().entry_label = Label::new();
        self.m().osr_entry = Label::new();
        self.m().real_jump_target =
            vector::<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>::with_n(max_block_id as usize);
    }

    #[inline]
    pub unsafe fn set_tagged_slots(&self, slots: i32) { self.m().tagged_slots = slots; }

    #[inline]
    pub unsafe fn set_untagged_slots(&self, slots: i32) { self.m().untagged_slots = slots; }

    #[inline]
    pub unsafe fn push_deferred_code(&self, deferred_code: Ptr<DeferredCodeInfo>) {
        self.deferred_code.push_back_copy(deferred_code);
    }

    #[inline]
    pub unsafe fn deferred_code(&self) -> Ptr<vector<Ptr<DeferredCodeInfo>, allocator<Ptr<DeferredCodeInfo>>>> {
        self.deferred_code.p()
    }

    #[inline]
    pub unsafe fn take_deferred_code(&self, ret: Ptr<vector<Ptr<DeferredCodeInfo>, allocator<Ptr<DeferredCodeInfo>>>>) {
        exchange_move(
            ret,
            self.deferred_code.p(),
            Ptr::to(&mut rt::scoped(vector::<Ptr<DeferredCodeInfo>, allocator<Ptr<DeferredCodeInfo>>>::new()).0),
        );
    }

    #[inline]
    pub unsafe fn push_eager_deopt(&self, info: Ptr<EagerDeoptInfo>) { self.eager_deopts.push_back_copy(info); }

    #[inline]
    pub unsafe fn push_lazy_deopt(&self, info: Ptr<LazyDeoptInfo>) { self.lazy_deopts.push_back_copy(info); }

    #[inline]
    pub unsafe fn eager_deopts(&self) -> Ptr<vector<Ptr<EagerDeoptInfo>, allocator<Ptr<EagerDeoptInfo>>>> {
        self.eager_deopts.p()
    }

    #[inline]
    pub unsafe fn lazy_deopts(&self) -> Ptr<vector<Ptr<LazyDeoptInfo>, allocator<Ptr<LazyDeoptInfo>>>> {
        self.lazy_deopts.p()
    }

    #[inline]
    pub unsafe fn push_handler_info(&self, node: Ptr<NodeBase>) { self.handlers.push_back_copy(node); }

    #[inline]
    pub unsafe fn handlers(&self) -> Ptr<vector<Ptr<NodeBase>, allocator<Ptr<NodeBase>>>> { self.handlers.p() }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.compilation_info.broker() }

    #[inline]
    pub unsafe fn graph_labeller(&self) -> Ptr<MaglevGraphLabeller> { self.compilation_info.graph_labeller() }

    #[inline]
    pub unsafe fn stack_slots(&self) -> i32 { self.untagged_slots.wrapping_add(self.tagged_slots) }

    #[inline]
    pub unsafe fn tagged_slots(&self) -> i32 { self.tagged_slots }

    #[inline]
    pub unsafe fn parameter_count(&self) -> u16 { self.compilation_info.toplevel_compilation_unit().parameter_count() }

    #[inline]
    pub unsafe fn compilation_info(&self) -> Ptr<MaglevCompilationInfo> { self.compilation_info }

    #[inline]
    pub unsafe fn safepoint_table_builder(&self) -> Ptr<MaglevSafepointTableBuilder> { self.safepoint_table_builder }

    #[inline]
    pub unsafe fn source_position_table_builder(&self) -> Ptr<SourcePositionTableBuilder> {
        self.source_position_table_builder
    }

    #[inline]
    pub unsafe fn entry_label(&self) -> Ptr<Label> { self.entry_label.p() }

    #[inline]
    pub unsafe fn set_max_deopted_stack_size(&self, max_deopted_stack_size: u32) {
        self.m().max_deopted_stack_size = max_deopted_stack_size;
    }

    #[inline]
    pub unsafe fn set_max_call_stack_args_(&self, max_call_stack_args: u32) {
        self.m().max_call_stack_args = max_call_stack_args;
    }

    #[inline]
    pub unsafe fn stack_check_offset(&self) -> u32 {
        let parameter_slots = self.compilation_info.toplevel_compilation_unit().parameter_count() as i32;
        let stack_slots = self.tagged_slots.wrapping_add(self.untagged_slots) as u32;
        rt::dcheck!(is_int32(stack_slots as isize));
        let optimized_frame_height = (parameter_slots * SYSTEM_POINTER_SIZE + StandardFrameConstants::FIXED_FRAME_SIZE)
            .wrapping_add((stack_slots as i32).wrapping_mul(SYSTEM_POINTER_SIZE));
        rt::dcheck!(is_int32(self.max_deopted_stack_size as isize));
        let signed_max_unoptimized_frame_height = self.max_deopted_stack_size as i32;
        // The offset is either the delta between the optimized frames and the
        // interpreted frame, or the maximal number of bytes pushed to the stack
        // while preparing for function calls, whichever is bigger.
        let frame_height_delta = signed_max_unoptimized_frame_height.wrapping_sub(optimized_frame_height).max(0) as u32;
        let max_pushed_argument_bytes = self.max_call_stack_args.wrapping_mul(SYSTEM_POINTER_SIZE as u32);
        frame_height_delta.max(max_pushed_argument_bytes)
    }

    #[inline]
    pub unsafe fn osr_entry(&self) -> Ptr<Label> { self.osr_entry.p() }

    #[inline]
    pub unsafe fn retain(&self, heap_object: Handle_2<HeapObject>) {
        self.retained_objects.insert_copy(heap_object.p());
    }

    #[inline]
    pub unsafe fn retained_objects(&self) -> Ptr<UnorderedSetEqualToHeapObject> { self.retained_objects.p() }
}

#[inline]
pub unsafe fn to_register(operand: Ptr<InstructionOperand>) -> Register {
    AllocatedOperand::cast_instruction_operand(operand).get_register()
}

#[inline]
pub unsafe fn to_double_register(operand: Ptr<InstructionOperand>) -> XMMRegister {
    AllocatedOperand::cast_instruction_operand(operand).get_double_register()
}

#[inline]
pub unsafe fn to_register_t_register(operand: Ptr<InstructionOperand>) -> Register { to_register(operand) }

#[inline]
pub unsafe fn to_register_t_xmm_register(operand: Ptr<InstructionOperand>) -> XMMRegister {
    to_double_register(operand)
}

rt::forward!(Ptr<InstructionOperand> as ToRegisterT<Register>: to_register_t(operand: Self) -> Register = to_register_t_register);
rt::forward!(Ptr<InstructionOperand> as ToRegisterT<XMMRegister>: to_register_t(operand: Self) -> XMMRegister = to_register_t_xmm_register);

#[inline]
pub unsafe fn to_register_value_location(location: Ptr<ValueLocation>) -> Register { to_register(location.operand()) }

#[inline]
pub unsafe fn to_register_input(input: Input) -> Register { to_register(input.operand()) }

#[inline]
pub unsafe fn to_double_register_value_location(location: Ptr<ValueLocation>) -> XMMRegister {
    to_double_register(location.operand())
}

#[inline]
pub unsafe fn to_double_register_input(input: Input) -> XMMRegister { to_double_register(input.operand()) }

impl MaglevCodeGenState {
    #[inline]
    pub unsafe fn real_jump_target(&self, block: Ptr<BasicBlock>) -> Ptr<BasicBlock> {
        if (*self.real_jump_target.index_mut(block.id() as usize)).is_null() {
            *self.real_jump_target.index_mut(block.id() as usize).m() = block.compute_real_jump_target();
        }
        *self.real_jump_target.index_mut(block.id() as usize)
    }
}
