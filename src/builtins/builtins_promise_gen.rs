// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-promise-gen.cc, src/builtins/builtins-promise-gen.h

use crate::builtin_definitions::builtin;
use crate::include::v8_promise::Promise;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::lib::utility::pair;
use crate::src::base::flags::Flags;
use crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_1600_VALUE;
use crate::src::codegen::code_stub_assembler::{AllocationFlag, CodeStubAssembler};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{IntPtrT, MachineRepresentationOf, MachineTypeOf, RawPtrT, TNode};
use crate::src::common::globals::{EMBEDDER_DATA_SLOT_SIZE, GotoHint, TAGGED_SIZE};
use crate::src::compiler::code_assembler::{CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState};
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::execution::microtask_queue::{CAPACITY_OFFSET, RING_BUFFER_OFFSET, SIZE_OFFSET, START_OFFSET};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::microtask::Microtask;
use crate::src::objects::objects::Object;
use crate::src::objects::promise::{ObjectTraitsPromiseReactionJobTask, PromiseReactionJobTask};
use crate::src::objects::smi::Smi;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(PromiseBuiltinsAssembler, base: CodeStubAssembler);

impl PromiseBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for PromiseBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PromiseBuiltinsAssembler) { PromiseBuiltinsAssembler::destroy(&*this) }
}

impl PromiseBuiltinsAssembler {
    pub unsafe fn zero_out_embedder_offsets(&self, promise: TNode<JSPromise>) {
        let mut offset = size_of::<JSPromise>() as i32;
        while offset < size_of::<JSPromise>() as i32 + Promise::EMBEDDER_FIELD_COUNT * EMBEDDER_DATA_SLOT_SIZE {
            self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                TNode::from_t_node_js_promise(promise),
                offset,
                self.smi_constant_smi(Smi::zero()),
            );
            offset += TAGGED_SIZE;
        }
    }

    pub unsafe fn allocate_js_promise(&self, context: TNode<Context>) -> TNode<HeapObject> {
        self.allocate_i32(
            (size_of::<JSPromise>() as i32).wrapping_add(Promise::EMBEDDER_FIELD_COUNT * EMBEDDER_DATA_SLOT_SIZE),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        )
    }

    /// Does the same as the builtin enqueue_microtask. Only calls it if the queue
    /// of {native_context} isn't the cached one or is full.
    pub unsafe fn enqueue_microtask_inline(&self, native_context: TNode<NativeContext>, microtask: TNode<Microtask>) {
        rt::object!(
            call_builtin =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let cached_context =
            self.load_full_tagged(self.isolate_field(IsolateFieldId::CurrentMicrotaskNativeContext).to_node_ptr());
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(cached_context),
                TNode::from_t_node_native_context(native_context),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1600_VALUE.p() }),
            )),
            call_builtin,
            GotoHint::None,
        );
        let microtask_queue = self.load::<RawPtrT, MachineTypeOf<RawPtrT>>(
            self.isolate_field(IsolateFieldId::CurrentMicrotaskQueue).to_node_ptr(),
        );
        let size = self.load_with_offset::<IntPtrT, MachineTypeOf<IntPtrT>>(
            microtask_queue.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(*SIZE_OFFSET.p() as isize)),
        );
        let capacity = self.load_with_offset::<IntPtrT, MachineTypeOf<IntPtrT>>(
            microtask_queue.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(*CAPACITY_OFFSET.p() as isize)),
        );
        self.goto_if(
            TNode::from_t_node(
                self.int_ptr_equal(TNode::from_t_node_int_ptr_t(size), TNode::from_t_node_int_ptr_t(capacity)),
            ),
            call_builtin,
            GotoHint::None,
        );
        let start = self.load_with_offset::<IntPtrT, MachineTypeOf<IntPtrT>>(
            microtask_queue.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(*START_OFFSET.p() as isize)),
        );
        let ring_buffer = self.load_with_offset::<RawPtrT, MachineTypeOf<RawPtrT>>(
            microtask_queue.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(*RING_BUFFER_OFFSET.p() as isize)),
        );
        // The capacity is a power of 2.
        let index = self.word_and(self.int_ptr_add(start, size), self.int_ptr_sub(capacity, self.int_ptr_constant(1)));
        self.store_no_write_barrier_with_value(
            MachineType::PointerRepresentation(),
            ring_buffer.to_node_ptr(),
            self.times_system_pointer_size(index).to_node_ptr(),
            self.bitcast_tagged_to_word(TNode::from_t_node_microtask(microtask)).to_node_ptr(),
        );
        self.store_no_write_barrier_with_value(
            MachineType::PointerRepresentation(),
            microtask_queue.to_node_ptr(),
            self.int_ptr_constant(*SIZE_OFFSET.p() as isize).to_node_ptr(),
            self.int_ptr_add(size, self.int_ptr_constant(1)).to_node_ptr(),
        );
        self.goto(done);
        self.bind(call_builtin);
        self.call_builtin_with_arg::<Object, Microtask>(
            builtin::EnqueueMicrotask,
            TNode::from_t_node_native_context(native_context),
            microtask,
        );
        self.goto(done);
        self.bind(done);
    }

    pub unsafe fn store_object_fields(
        &self,
        object: TNode<HeapObject>,
        fields: initializer_list<pair<i32, TNode<Object>>>,
    ) {
        rt::object!(
            if_needs_write_barriers =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.try_skip_write_barrier(TNode::from_t_node_heap_object(object), if_needs_write_barriers);
        for at_1 in rt::each(fields.begin(), fields.end()) {
            let parts = at_1;
            let offset = parts.first.p();
            let value = parts.second.p();
            self.unsafe_store_object_field_no_write_barrier(object, *offset, *value);
        }
        self.goto(done);
        self.bind(if_needs_write_barriers);
        for at_2 in rt::each(fields.begin(), fields.end()) {
            let parts = at_2;
            let offset = parts.first.p();
            let value = parts.second.p();
            self.store_object_field_object(object, *offset, *value);
        }
        self.goto(done);
        self.bind(done);
    }

    /// Stores the fields of an object that turns into a PromiseReactionJobTask.
    /// Checks only once whether the object needs write barriers.
    pub unsafe fn store_reaction_job_task_fields(
        &self,
        task: TNode<PromiseReactionJobTask>,
        argument: TNode<Object>,
        context: TNode<NativeContext>,
    ) {
        self.store_object_fields(
            TNode::<HeapObject>::from_t_node_promise_reaction_job_task(task),
            initializer_list::of(&[
                pair::with_u1(ObjectTraitsPromiseReactionJobTask::ARGUMENT_OFFSET, argument),
                pair::<i32, TNode<Object>>::with_u1_ref::<_, NativeContext>(
                    ObjectTraitsPromiseReactionJobTask::CONTEXT_OFFSET,
                    context,
                ),
            ]),
        );
    }

    pub unsafe fn store_reaction_job_task_fields_with_handler(
        &self,
        task: TNode<PromiseReactionJobTask>,
        argument: TNode<Object>,
        context: TNode<NativeContext>,
        handler: TNode<Object>,
        promise_or_capability: TNode<Object>,
    ) {
        self.store_object_fields(
            TNode::<HeapObject>::from_t_node_promise_reaction_job_task(task),
            initializer_list::of(&[
                pair::with_u1(ObjectTraitsPromiseReactionJobTask::ARGUMENT_OFFSET, argument),
                pair::<i32, TNode<Object>>::with_u1_ref::<_, NativeContext>(
                    ObjectTraitsPromiseReactionJobTask::CONTEXT_OFFSET,
                    context,
                ),
                pair::with_u1(ObjectTraitsPromiseReactionJobTask::HANDLER_OFFSET, handler),
                pair::with_u1(ObjectTraitsPromiseReactionJobTask::PROMISE_OR_CAPABILITY_OFFSET, promise_or_capability),
            ]),
        );
    }
}
