// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-factory-inl.h, src/heap/local-factory.cc, src/heap/local-factory.h

use crate::src::base::logging::unreachable;
use crate::src::common::globals::{AllocationAlignment, AllocationHint, AllocationType, ScriptEventType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, unchecked_cast};
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::factory::{
    AllocateRaw, AllocationTypeForInPlaceInternalizableString, CanAllocateInReadOnlySpace, ProcessNewScript,
};
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::logging::local_logger::LocalLogger;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactory {
    // ------
    pub roots: ReadOnlyRoots,
}

impl LocalFactory {
    #[inline]
    pub unsafe fn read_only_roots(self) -> ReadOnlyRoots { self.roots }

    /// The parser shouldn't allow the LocalFactory to get into a state where
    /// it generates errors.
    #[inline]
    pub unsafe fn new_invalid_string_length_error(this: *mut Self) -> DirectHandle<Object> { unreachable!() }

    #[inline]
    pub unsafe fn new_range_error(this: *mut Self, template_index: MessageTemplate) -> DirectHandle<Object> {
        unreachable!()
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut LocalIsolate {
        // Downcast to the privately inherited sub-class using c-style casts to
        // avoid undefined behavior (as static_cast cannot cast across private
        // bases).
        // NOLINTNEXTLINE (google-readability-casting)
        // NOLINT(readability/casting)
        this as *mut LocalIsolate
    }

    #[inline]
    pub unsafe fn can_allocate_in_read_only_space(this: *mut Self) -> bool { false }
}

impl CanAllocateInReadOnlySpace for LocalFactory {
    #[inline(always)]
    unsafe fn can_allocate_in_read_only_space(this: *mut Self) -> bool {
        LocalFactory::can_allocate_in_read_only_space(this)
    }
}

impl LocalFactory {
    #[inline]
    pub unsafe fn function_length_accessor(this: *mut Self) -> DirectHandle<AccessorInfo> {
        DirectHandle::<AccessorInfo>::from_handle(unchecked_cast::<Object, AccessorInfo>(Isolate::root_handle(
            (*Self::isolate(this)).isolate,
            RootIndex::FunctionLengthAccessor,
        )))
    }

    #[inline]
    pub unsafe fn function_name_accessor(this: *mut Self) -> DirectHandle<AccessorInfo> {
        DirectHandle::<AccessorInfo>::from_handle(unchecked_cast::<Object, AccessorInfo>(Isolate::root_handle(
            (*Self::isolate(this)).isolate,
            RootIndex::FunctionNameAccessor,
        )))
    }

    #[inline]
    pub unsafe fn function_prototype_accessor(this: *mut Self) -> DirectHandle<AccessorInfo> {
        DirectHandle::<AccessorInfo>::from_handle(unchecked_cast::<Object, AccessorInfo>(Isolate::root_handle(
            (*Self::isolate(this)).isolate,
            RootIndex::FunctionPrototypeAccessor,
        )))
    }

    #[inline]
    pub unsafe fn allocation_type_for_in_place_internalizable_string(this: *mut Self) -> AllocationType {
        Heap::allocation_type_for_in_place_internalizable_strings(LocalHeap::as_heap(LocalIsolate::heap(
            Self::isolate(this),
        )))
    }
}

impl AllocationTypeForInPlaceInternalizableString for LocalFactory {
    #[inline(always)]
    unsafe fn allocation_type_for_in_place_internalizable_string(this: *mut Self) -> AllocationType {
        LocalFactory::allocation_type_for_in_place_internalizable_string(this)
    }
}

impl LocalFactory {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).roots = ReadOnlyRoots::from_isolate(isolate);
    }

    // ------

    pub unsafe fn process_new_script(
        this: *mut Self,
        script: DirectHandle<Script>,
        script_event_type: ScriptEventType,
    ) {
        // TODO(leszeks): Actually add the script to the main Isolate's script list,
        // in a thread-safe way.
        //
        // At the moment, we have to do one final fix-up during off-thread
        // finalization, where we add the created script to the script list, but this
        // relies on there being exactly one script created during the lifetime of
        // this LocalFactory.
        //
        // For now, prevent accidentally creating more scripts that don't get added to
        // the script list with a simple DCHECK.
        let script_id = Script::id(script.arrow().arrow().arrow());
        if (*V8_FLAGS.p()).log.to_bool() {
            LocalLogger::script_event(LocalIsolate::v8_file_logger(Self::isolate(this)), script_event_type, script_id);
        }
    }
}

impl ProcessNewScript for LocalFactory {
    #[inline(always)]
    unsafe fn process_new_script(this: *mut Self, script: DirectHandle<Script>, script_event_type: ScriptEventType) {
        LocalFactory::process_new_script(this, script, script_event_type)
    }
}

impl LocalFactory {
    /// ------
    /// Customization points for FactoryBase.
    pub unsafe fn allocate_raw(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        HeapObject::from_address(LocalHeap::allocate_raw_or_fail(
            LocalIsolate::heap(Self::isolate(this)),
            size,
            allocation,
            AllocationOrigin::Runtime,
            alignment,
            hint,
        ))
    }
}

impl AllocateRaw for LocalFactory {
    #[inline(always)]
    unsafe fn allocate_raw(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        LocalFactory::allocate_raw(this, size, allocation, alignment, hint)
    }
}
