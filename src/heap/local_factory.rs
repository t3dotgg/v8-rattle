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
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, unchecked_cast_2};
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::log::log;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn new_invalid_string_length_error(&self) -> DirectHandle<Object, Handle<Object>> { unreachable!() }

    #[inline]
    pub unsafe fn new_range_error(&self, template_index: MessageTemplate) -> DirectHandle<Object, Handle<Object>> {
        unreachable!()
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<LocalIsolate> {
        // Downcast to the privately inherited sub-class using c-style casts to
        // avoid undefined behavior (as static_cast cannot cast across private
        // bases).
        // NOLINTNEXTLINE (google-readability-casting)
        // NOLINT(readability/casting)
        self.p().cast()
    }

    #[inline]
    pub unsafe fn can_allocate_in_read_only_space(&self) -> bool { false }
}

rt::derives!(LocalFactory as FactoryBase<LocalFactory>);

impl LocalFactory {
    #[inline]
    pub unsafe fn function_length_accessor(&self) -> DirectHandle<AccessorInfo> {
        DirectHandle::from_handle(unchecked_cast_2::<_, Handle_2<AccessorInfo>>(
            self.isolate().isolate.root_handle(RootIndex::FunctionLengthAccessor),
        ))
    }

    #[inline]
    pub unsafe fn function_name_accessor(&self) -> DirectHandle<AccessorInfo> {
        DirectHandle::from_handle(unchecked_cast_2::<_, Handle_2<AccessorInfo>>(
            self.isolate().isolate.root_handle(RootIndex::FunctionNameAccessor),
        ))
    }

    #[inline]
    pub unsafe fn function_prototype_accessor(&self) -> DirectHandle<AccessorInfo> {
        DirectHandle::from_handle(unchecked_cast_2::<_, Handle_2<AccessorInfo>>(
            self.isolate().isolate.root_handle(RootIndex::FunctionPrototypeAccessor),
        ))
    }

    #[inline]
    pub unsafe fn allocation_type_for_in_place_internalizable_string(&self) -> AllocationType {
        self.isolate().heap_mut().as_heap().allocation_type_for_in_place_internalizable_strings()
    }

    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) { self.m().roots = ReadOnlyRoots::from_isolate(isolate); }

    // ------

    pub unsafe fn process_new_script(&self, script: DirectHandle<Script>, script_event_type: ScriptEventType) {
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
        let script_id = script.id();
        log!(self.isolate(), script_event(script_event_type, script_id));
    }

    /// ------
    /// Customization points for FactoryBase.
    // DCHECK(allocation == AllocationType::Old || allocation == AllocationType::SharedOld || allocation ==
    //     AllocationType::Trusted);
    pub unsafe fn allocate_raw(
        &self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        HeapObject::from_address(self.isolate().heap_mut().allocate_raw_or_fail(
            size,
            allocation,
            AllocationOrigin::Runtime,
            alignment,
            hint,
        ))
    }
}
