// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-factory-inl.h, src/heap/local-factory.cc, src/heap/local-factory.h

use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{AllocationAlignment, AllocationHint, AllocationType, ScriptEventType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, UncheckedCast};
use crate::src::heap::allocation_result::allocation_origin;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::logging::local_logger::LocalLogger;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::roots::roots::{ReadOnlyRoots, root_index};

impl LocalFactory {
    #[inline]
    pub unsafe fn function_length_accessor(this: *mut Self) -> DirectHandle<AccessorInfo> {
        DirectHandle::<AccessorInfo>::internal_new_T_674_f08ef(UncheckedCast::<Object, AccessorInfo>(
            Isolate::root_handle((*Self::isolate(this)).isolate_, root_index::kFunctionLengthAccessor),
        ))
    }

    #[inline]
    pub unsafe fn function_name_accessor(this: *mut Self) -> DirectHandle<AccessorInfo> {
        DirectHandle::<AccessorInfo>::internal_new_T_674_f08ef(UncheckedCast::<Object, AccessorInfo>(
            Isolate::root_handle((*Self::isolate(this)).isolate_, root_index::kFunctionNameAccessor),
        ))
    }

    #[inline]
    pub unsafe fn function_prototype_accessor(this: *mut Self) -> DirectHandle<AccessorInfo> {
        DirectHandle::<AccessorInfo>::internal_new_T_674_f08ef(UncheckedCast::<Object, AccessorInfo>(
            Isolate::root_handle((*Self::isolate(this)).isolate_, root_index::kFunctionPrototypeAccessor),
        ))
    }

    #[inline]
    pub unsafe fn AllocationTypeForInPlaceInternalizableString(this: *mut Self) -> AllocationType {
        Heap::allocation_type_for_in_place_internalizable_strings(LocalHeap::AsHeap(LocalIsolate::heap(Self::isolate(
            this,
        ))))
    }

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).roots_ = ReadOnlyRoots::new_Isolate_ptr(isolate);
    }

    // ------

    pub unsafe fn ProcessNewScript(this: *mut Self, script: DirectHandle<Script>, script_event_type: ScriptEventType) {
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
        let script_id = Script::id(script.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if (*v8_flags.p()).log.to_bool() {
            LocalLogger::ScriptEvent(LocalIsolate::v8_file_logger(Self::isolate(this)), script_event_type, script_id);
        }
    }

    /// ------
    /// Customization points for FactoryBase.
    pub unsafe fn AllocateRaw(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> Tagged_HeapObject {
        HeapObject::FromAddress(LocalHeap::AllocateRawOrFail(
            LocalIsolate::heap(Self::isolate(this)),
            size,
            allocation,
            allocation_origin::kRuntime,
            alignment,
            hint,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactory {
    // ------
    pub roots_: ReadOnlyRoots,
}

impl LocalFactory {
    #[inline]
    pub unsafe fn read_only_roots(self) -> ReadOnlyRoots { self.roots_ }

    /// The parser shouldn't allow the LocalFactory to get into a state where
    /// it generates errors.
    #[inline]
    pub unsafe fn NewInvalidStringLengthError(this: *mut Self) -> DirectHandle<Object> {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn NewRangeError(this: *mut Self, template_index: MessageTemplate) -> DirectHandle<Object> {
        rt::fatal!(V8_Fatal, c"unreachable code")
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
    pub unsafe fn CanAllocateInReadOnlySpace(this: *mut Self) -> bool { false }
}
