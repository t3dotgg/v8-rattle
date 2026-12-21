// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/constants-table-builder.cc, src/builtins/constants-table-builder.h

use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::thread_id::ThreadId;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::objects::casting::{CastTraitsImpl, is, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::objects::{CastTraitsCode, Object};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::allocation::FreeStoreAllocationPolicy;
use crate::src::utils::identity_map::{IdentityMap, IdentityMapBase, IteratableScope};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::object_predicates::is_heap_object, src::roots::roots::RootIndex, src::roots::roots::RootsTable};

/// Utility class to build the builtins constants table and store it on the root
/// list. The constants table contains constants used by builtins, and is there
/// to avoid directly embedding them into code objects, which would not be
/// possible for off-heap (and thus immutable) code objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsConstantsTableBuilder {
    pub isolate: Ptr<Isolate>,
    pub map: IdentityMap<u32, FreeStoreAllocationPolicy>,
    /// Protects accesses to map, which is concurrently accessed when generating
    /// builtins off-main-thread.
    pub mutex: Mutex,
}

impl BuiltinsConstantsTableBuilder {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.mutex.destroy();
        self.map.destroy();
    }

    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().map = IdentityMap::<u32, FreeStoreAllocationPolicy>::new(
            isolate.heap_mut(),
            rt::zeroed!(FreeStoreAllocationPolicy),
        );
        self.mutex.construct();
        // Ensure this is only called once per Isolate.
        // DCHECK_EQ(ReadOnlyRoots(isolate).empty_fixed_array(), isolate->heap()->builtins_constants_table());
        // And that the initial value of the builtins constants table can be treated
        // as a constant, which means that codegen will load it using the root
        // register.
        rt::dcheck!(RootsTable::is_immortal_immovable(RootIndex::EmptyFixedArray));
    }

    /// Returns the index within the builtins constants table for the given
    /// object, possibly adding the object to the table. Objects are deduplicated.
    pub unsafe fn add_object(&self, object: Handle<Object>) -> u32 {
        // This method is called concurrently from both the main thread and
        // compilation threads. Constant indices need to be reproducible during
        // builtin generation, so the main thread pre-adds all the constants. A lock
        // is still needed since the map data structure is still being concurrently
        // accessed.
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if ThreadId::current().ne(self.isolate.thread_id()) {
            let find_result = self.map.find(DirectHandle::from_handle(object));
            rt::dcheck!(!find_result.is_null());
            *find_result
        } else {
            let find_result = self.map.find_or_insert(DirectHandle::from_handle(object));
            if !find_result.already_exists {
                rt::dcheck!(is_heap_object(object.deref_object()));
                *find_result.entry.m() = self.map.p().cast::<IdentityMapBase>().size().wrapping_sub(1) as u32;
            }
            *find_result.entry
        }
    }

    pub unsafe fn has_object(&self, object: Handle<Object>) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let find_result = self.map.find(DirectHandle::from_handle(object));
        !find_result.is_null()
    }

    /// Self-references during code generation start out by referencing a handle
    /// with a temporary dummy object. Once the final InstructionStream object
    /// exists, such entries in the constants map must be patched up.
    pub unsafe fn patch_self_reference(
        &self,
        self_reference: DirectHandle<Object, Handle<Object>>,
        code_object: Handle_2<InstructionStream>,
    ) {
        // DCHECK_EQ(*self_reference, ReadOnlyRoots(isolate).self_reference_marker());
        let mut key: u32 = 0;
        if self.map.delete(self_reference, key.p()) {
            // DCHECK(IsInstructionStream(*code_object));
            self.map.insert(DirectHandle::<Object, Handle<Object>>::from_handle_instruction_stream(code_object), key);
        }
    }

    /// References to the array that stores basic block usage counters start out as
    /// references to a unique oddball. Once the actual array has been allocated,
    /// such entries in the constants map must be patched up.
    pub unsafe fn patch_basic_block_counters_reference(&self, counters: Handle_2<ByteArray>) {
        let mut key: u32 = 0;
        if self.map.delete_tagged(
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(self.isolate).basic_block_counters_marker().base.base.base,
            ),
            key.p(),
        ) {
            self.map.insert(DirectHandle::from_handle_byte_array(counters), key);
        }
    }

    /// Should be called after all affected code (e.g. builtins and bytecode
    /// handlers) has been generated.
    pub unsafe fn finalize(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        // DCHECK_EQ(ReadOnlyRoots(isolate).empty_fixed_array(), isolate->heap()->builtins_constants_table());
        rt::dcheck!(self.isolate.is_generating_embedded_builtins());
        // An empty map means there's nothing to do.
        if self.map.p().cast::<IdentityMapBase>().empty() {
            return;
        }
        let table = <DirectHandle<FixedArray>>::from_handle(self.isolate.factory().new_fixed_array(
            self.map.p().cast::<IdentityMapBase>().size() as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let builtins = self.isolate.builtins();
        rt::scoped!(IteratableScope<u32, FreeStoreAllocationPolicy>, it_scope = <IteratableScope<u32, FreeStoreAllocationPolicy>>::new(self.map.p()));
        let it = it_scope.begin();
        while it.ne(it_scope.end()) {
            let index = *it.entry();
            let value = it.key();
            if is::<Object, _, CastTraitsImpl<Code>, CastTraitsCode, (), _, CastTraitsCode, (), _, _, _, _>(value) {
                let code = trusted_cast::<Code, Object, _, Tagged<Code>>(value);
                if matches!(code.kind(), CodeKind::BUILTIN) {
                    // Replace placeholder code objects with the real builtin.
                    // See also: SetupIsolateDelegate::populate_with_placeholders.
                    // TODO(jgruber): Deduplicate placeholders and their corresponding
                    // builtin.
                    value.assign(builtins.code(code.builtin_id()).base.base);
                }
            }
            rt::dcheck!(is_heap_object(value));
            table.set_value(index, value, DEFAULT_MODE);
            it.inc();
        }
        self.isolate.heap_mut().set_builtins_constants_table_2(table.deref());
    }
}
