// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-inl.h, src/heap/factory.cc, src/heap/factory.h
// What libv8.so has in another form than src/heap/factory.rs, or alone.

use super::*;
use crate::include::v8_primitive::{
    ExternalOneByteStringResourceVtable, ExternalStringResourceBaseVtable, ExternalStringResourceVtable,
};
use crate::src::copies::base::logging::cmp_ne_impl_u32;

impl CodeBuilder {
    /// Return an allocation suitable for InstructionStreams but without writing
    /// the map.
    pub unsafe fn allocate_uninitialized_instruction_stream(
        this: *mut Self,
        retry_allocation_or_fail: bool,
    ) -> TaggedHeapObject {
        let heap = LocalIsolate::heap_mut((*this).local_isolate);
        let mut result = TaggedHeapObject::new();
        let object_size = InstructionStream::size_for(CodeDesc::body_size((*this).code_desc));
        if retry_allocation_or_fail {
            // Only allowed to do `retry_allocation_or_fail` from the main thread.
            // TODO(leszeks): Remove the retrying allocation, always use try_build in
            // the code builder.
            result = HeapAllocator::allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
                Heap::allocator(LocalHeap::heap(heap)),
                object_size,
                AllocationType::Code,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            );
            check!(!result.is_null(), c"!result.is_null()");
            let _cmp = cmp_ne_impl_u32::<usize>(result.base.ptr() & CONTIGUOUS_READ_ONLY_SPACE_MASK, 0);
            rt::check!(_cmp, v8_fatal, c"result.ptr() & kContiguousReadOnlySpaceMask != 0");
            return result;
        }
        // Return null if we cannot allocate the code object.
        result = LocalHeap::allocate_raw_with::<{ AllocationRetryMode::LightRetry as u32 }>(
            heap,
            object_size,
            AllocationType::Code,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        check_implies!(
            !result.is_null(),
            (result.base.ptr() & CONTIGUOUS_READ_ONLY_SPACE_MASK) != 0,
            c"!result.is_null() implies (result.ptr() & kContiguousReadOnlySpaceMask) != 0"
        );
        result
    }
}

impl Factory {
    /// Creates a new external String object.  There are two String encodings
    /// in the system: one-byte and two-byte.  Unlike other String types, it does
    /// not make sense to have a UTF-8 factory function for external strings,
    /// because we cannot change the underlying buffer.  Note that these strings
    /// are backed by a string resource that resides outside the V8 heap.
    pub unsafe fn new_external_string_from_one_byte(
        this: *mut Self,
        resource: *mut ExternalOneByteStringResource,
    ) -> MaybeHandle<String> {
        let length: usize = ((**(resource as *const *const ExternalOneByteStringResourceVtable)).length)(resource);
        if length > String::MAX_LENGTH as usize {
            throw_new_error_4!(Self::isolate(this));
        }
        if length == 0 {
            return MaybeHandle::from_handle::<InternalizedString>(FactoryBase::<Self>::empty_string(
                this as *mut FactoryBase<Self>,
            ));
        }
        let map = DirectHandle::<Map>::from_handle(
            if ((**(resource as *const *const ExternalStringResourceBaseVtable)).is_cacheable)(
                resource as *const ExternalStringResourceBase,
            ) {
                FactoryBase::<Self>::external_one_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>)
            } else {
                FactoryBase::<Self>::uncached_external_one_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>)
            },
        );
        let wrapper = ExternalStringResourceWrapper::make(Self::isolate(this));
        let external_string = cast::<TaggedHeapObject, Tagged<ExternalOneByteString>, ExternalOneByteString, HeapObject>(
            Self::make(this, map, AllocationType::Old),
        );
        ExternalString::init_pointer_table_fields(external_string.arrow() as *mut ExternalString, Self::isolate(this));
        String::set_length(external_string.arrow() as *mut String, length as u32);
        Name::set_raw_hash_field(external_string.arrow() as *mut Name, Name::EMPTY_HASH_FIELD as u32);
        ExternalStringResourceWrapper::set_resource(wrapper, resource as *mut ExternalStringResourceBase);
        ExternalString::set_resource_wrapper(
            external_string.arrow() as *mut ExternalString,
            Self::isolate(this),
            wrapper,
        );
        Heap::register_external_string(
            Isolate::heap_mut(Self::isolate(this)),
            <Tagged<String>>::from_tagged::<ExternalOneByteString>(external_string),
        );
        MaybeHandle::from_handle::<String>(Handle::<String>::with_object(
            <Tagged<String>>::from_tagged::<ExternalOneByteString>(external_string),
            Self::isolate(this),
        ))
    }

    pub unsafe fn new_external_string_from_two_byte(
        this: *mut Self,
        resource: *mut ExternalStringResource,
    ) -> MaybeHandle<String> {
        let length: usize = ((**(resource as *const *const ExternalStringResourceVtable)).length)(resource);
        if length > String::MAX_LENGTH as usize {
            throw_new_error_4!(Self::isolate(this));
        }
        if length == 0 {
            return MaybeHandle::from_handle::<InternalizedString>(FactoryBase::<Self>::empty_string(
                this as *mut FactoryBase<Self>,
            ));
        }
        let map = DirectHandle::<Map>::from_handle(
            if ((**(resource as *const *const ExternalStringResourceBaseVtable)).is_cacheable)(
                resource as *const ExternalStringResourceBase,
            ) {
                FactoryBase::<Self>::external_two_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>)
            } else {
                FactoryBase::<Self>::uncached_external_two_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>)
            },
        );
        let wrapper = ExternalStringResourceWrapper::make(Self::isolate(this));
        let string = cast::<TaggedHeapObject, Tagged<ExternalTwoByteString>, ExternalTwoByteString, HeapObject>(
            Self::make(this, map, AllocationType::Old),
        );
        ExternalString::init_pointer_table_fields(string.arrow() as *mut ExternalString, Self::isolate(this));
        String::set_length(string.arrow() as *mut String, length as u32);
        Name::set_raw_hash_field(string.arrow() as *mut Name, Name::EMPTY_HASH_FIELD as u32);
        ExternalStringResourceWrapper::set_resource(wrapper, resource as *mut ExternalStringResourceBase);
        ExternalString::set_resource_wrapper(string.arrow() as *mut ExternalString, Self::isolate(this), wrapper);
        Heap::register_external_string(
            Isolate::heap_mut(Self::isolate(this)),
            <Tagged<String>>::from_tagged::<ExternalTwoByteString>(string),
        );
        MaybeHandle::from_handle::<ExternalTwoByteString>(Handle::<ExternalTwoByteString>::with_object(
            string,
            Self::isolate(this),
        ))
    }
}

impl Factory {
    /// Allocates a new code object and initializes it to point to the given
    /// off-heap entry point.
    ///
    /// Note it wouldn't be strictly necessary to create new Code objects, instead
    /// Code::instruction_start and instruction_stream could be reset. But creating
    /// a new Code object doesn't hurt much (it only makes mksnapshot slightly more
    /// expensive) and has real benefits:
    /// - it moves all special-casing to mksnapshot-time; at normal runtime, the
    ///   system only sees a) non-builtin Code objects (not in RO space, with
    ///   instruction_stream set) and b) builtin Code objects (maybe in RO space,
    ///   without instruction_stream set).
    /// - it's a convenient bottleneck to make the RO-space allocation decision.
    pub unsafe fn new_code_object_for_embedded_builtin(
        this: *mut Self,
        code: DirectHandle<Code>,
        off_heap_entry: usize,
    ) -> DirectHandle<Code> {
        check_not_null!(
            Isolate::embedded_blob_code(Self::isolate(this)),
            c"(isolate()->embedded_blob_code()) != nullptr"
        );
        let _cmp = cmp_ne_impl_i32_2::<u32>(0, Isolate::embedded_blob_code_size(Self::isolate(this)));
        rt::check!(_cmp, v8_fatal, c"0 != isolate()->embedded_blob_code_size()");
        check!(Builtins::IsIsolateIndependentBuiltin(code.deref()), c"Builtins::IsIsolateIndependentBuiltin(*code)");
        // .. because we don't explicitly initialize these flags:
        // This check would fail. We explicitly clear any existing position tables
        // below. Note this isn't strictly necessary - we could keep the position
        // tables if we'd properly allocate them into RO space when needed.
        // DCHECK_EQ(code->raw_position_table(), *empty_byte_array());

        // bytecode_offset_table=
        // source_position_table=
        let new_code_options = NewCodeOptions {
            kind: Code::kind(code.arrow().arrow().arrow()),
            builtin: Code::builtin_id(code.arrow().arrow().arrow()),
            is_context_specialized: Code::is_context_specialized(code.arrow().arrow().arrow()),
            is_turbofanned: Code::is_turbofanned(code.arrow().arrow().arrow()),
            parameter_count: Code::parameter_count(code.arrow().arrow().arrow()),
            instruction_size: Code::instruction_size(code.arrow().arrow().arrow()),
            metadata_size: Code::metadata_size(code.arrow().arrow().arrow()),
            inlined_bytecode_size: Code::inlined_bytecode_size(code.arrow().arrow().arrow()),
            osr_offset: Code::osr_offset(code.arrow().arrow().arrow()),
            handler_table_offset: Code::handler_table_offset(code.arrow().arrow().arrow()),
            constant_pool_offset: Code::constant_pool_offset(code.arrow().arrow().arrow()),
            code_comments_offset: Code::code_comments_offset(code.arrow().arrow().arrow()),
            jump_table_info_offset: Code::jump_table_info_offset(code.arrow().arrow().arrow()),
            unwinding_info_offset: Code::unwinding_info_offset(code.arrow().arrow().arrow()),
            bytecode_or_interpreter_data: MaybeHandle::<Union<BytecodeArray, InterpreterData>>::new(),
            deoptimization_data: MaybeHandle::<DeoptimizationData>::new(),
            bytecode_offset_table: MaybeHandle::<TrustedByteArray>::new(),
            source_position_table: MaybeHandle::<TrustedByteArray>::new(),
            instruction_stream: MaybeHandle::<InstructionStream>::new(),
            instruction_start: off_heap_entry,
        };
        let new_code = FactoryBase::<Self>::new_code(this as *mut FactoryBase<Self>, &raw const new_code_options);
        DirectHandle::from_handle(new_code)
    }

    pub unsafe fn new_synthetic_module(
        this: *mut Self,
        module_name: DirectHandle<String>,
        export_names: DirectHandle<FixedArray>,
        evaluation_steps: Option<unsafe extern "C" fn(usize, usize) -> usize>,
        host_defined_options: DirectHandle<Object>,
    ) -> Handle<SyntheticModule> {
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        let exports_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            export_names.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let exports =
            DirectHandle::<ObjectHashTable>::from_handle(HashTable::<ObjectHashTable, ObjectHashTableShape>::make(
                Self::isolate(this),
                exports_len,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
        let evaluation_steps_foreign =
            DirectHandle::<Foreign>::from_handle(Self::new_foreign::<{ SYNTHETIC_MODULE_TAG }>(
                this,
                rt::fn_address(evaluation_steps),
                AllocationType::Young,
            ));
        let module = cast::<TaggedHeapObject, Tagged<SyntheticModule>, SyntheticModule, HeapObject>(Self::make(
            this,
            DirectHandle::<Map>::from_handle(FactoryBase::<Self>::synthetic_module_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            AllocationType::Old,
        ));
        Module::set_hash(
            module.arrow() as *mut Module,
            Isolate::generate_identity_hash(Self::isolate(this), Smi::MAX_VALUE as u32),
        );
        Module::set_module_namespace(
            module.arrow() as *mut Module,
            <TaggedUnion<Union<Cell, Undefined>>>::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Module::set_deferred_module_namespace(
            module.arrow() as *mut Module,
            <TaggedUnion<Union<Cell, Undefined>>>::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Module::set_status(module.arrow() as *mut Module, ModuleStatus::Unlinked as i32);
        Module::set_exception(
            module.arrow() as *mut Module,
            TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Module::set_top_level_capability(
            module.arrow() as *mut Module,
            <TaggedUnion<Union<JSPromise, Undefined>>>::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        SyntheticModule::set_name(module.arrow(), module_name.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        SyntheticModule::set_export_names(module.arrow(), export_names.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Module::set_exports(module.arrow() as *mut Module, exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        SyntheticModule::set_evaluation_steps(
            module.arrow(),
            evaluation_steps_foreign.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        SyntheticModule::set_host_defined_options(
            module.arrow(),
            host_defined_options.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        handle::<Tagged<SyntheticModule>, SyntheticModule>(module, Self::isolate(this))
    }
}
