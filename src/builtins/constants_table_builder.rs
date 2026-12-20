// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/constants-table-builder.cc, src/builtins/constants-table-builder.h

use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::thread_id::ThreadId;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::{CastTraitsImpl, is, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::objects::{CastTraitsCode, Object};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::allocation::FreeStoreAllocationPolicy;
use crate::src::utils::identity_map::{IdentityMap, IdentityMapBase, IdentityMapIterator, IteratableScope};
#[cfg(feature = "dchecks")]
use crate::{src::objects::object_predicates::is_heap_object, src::roots::roots::RootIndex, src::roots::roots::RootsTable};

/// Utility class to build the builtins constants table and store it on the root
/// list. The constants table contains constants used by builtins, and is there
/// to avoid directly embedding them into code objects, which would not be
/// possible for off-heap (and thus immutable) code objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsConstantsTableBuilder {
    pub isolate: *mut Isolate,
    pub map: IdentityMap<u32, FreeStoreAllocationPolicy>,
    /// Protects accesses to map, which is concurrently accessed when generating
    /// builtins off-main-thread.
    pub mutex: Mutex,
}

impl BuiltinsConstantsTableBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Mutex::destroy(&raw mut (*this).mutex);
        IdentityMap::<u32, FreeStoreAllocationPolicy>::destroy(&raw mut (*this).map);
    }

    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).map = IdentityMap::<u32, FreeStoreAllocationPolicy>::new(
            Isolate::heap_mut(isolate),
            rt::zeroed!(FreeStoreAllocationPolicy),
        );
        Mutex::construct(&raw mut (*this).mutex);
        // Ensure this is only called once per Isolate.
        // DCHECK_EQ(ReadOnlyRoots(isolate).empty_fixed_array(), isolate->heap()->builtins_constants_table());
        // And that the initial value of the builtins constants table can be treated
        // as a constant, which means that codegen will load it using the root
        // register.
        rt::dcheck!(RootsTable::is_immortal_immovable(RootIndex::EmptyFixedArray));
    }

    /// Returns the index within the builtins constants table for the given
    /// object, possibly adding the object to the table. Objects are deduplicated.
    pub unsafe fn add_object(this: *mut Self, object: Handle<Object>) -> u32 {
        // This method is called concurrently from both the main thread and
        // compilation threads. Constant indices need to be reproducible during
        // builtin generation, so the main thread pre-adds all the constants. A lock
        // is still needed since the map data structure is still being concurrently
        // accessed.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if ThreadId::current().ne(Isolate::thread_id((*this).isolate)) {
            let find_result = IdentityMap::find(&raw const (*this).map, DirectHandle::from_handle(object));
            rt::dcheck!(!find_result.is_null());
            *find_result
        } else {
            let find_result = IdentityMap::find_or_insert(&raw mut (*this).map, DirectHandle::from_handle(object));
            if !find_result.already_exists {
                rt::dcheck!(is_heap_object(object.deref_object()));
                *find_result.entry =
                    IdentityMapBase::size(&raw mut (*this).map as *const IdentityMapBase).wrapping_sub(1) as u32;
            }
            *find_result.entry
        }
    }

    pub unsafe fn has_object(this: *const Self, object: Handle<Object>) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        let find_result = IdentityMap::find(&raw const (*this).map, DirectHandle::from_handle(object));
        !find_result.is_null()
    }

    /// Self-references during code generation start out by referencing a handle
    /// with a temporary dummy object. Once the final InstructionStream object
    /// exists, such entries in the constants map must be patched up.
    pub unsafe fn patch_self_reference(
        this: *mut Self,
        self_reference: DirectHandle<Object>,
        code_object: Handle<InstructionStream>,
    ) {
        // DCHECK_EQ(*self_reference, ReadOnlyRoots(isolate).self_reference_marker());
        let mut key: u32 = 0;
        if IdentityMap::<u32, FreeStoreAllocationPolicy>::delete(&raw mut (*this).map, self_reference, &raw mut key) {
            // DCHECK(IsInstructionStream(*code_object));
            IdentityMap::<u32, FreeStoreAllocationPolicy>::insert(
                &raw mut (*this).map,
                DirectHandle::<Object>::from_handle_instruction_stream(code_object),
                key,
            );
        }
    }

    /// References to the array that stores basic block usage counters start out as
    /// references to a unique oddball. Once the actual array has been allocated,
    /// such entries in the constants map must be patched up.
    pub unsafe fn patch_basic_block_counters_reference(this: *mut Self, counters: Handle<ByteArray>) {
        let mut key: u32 = 0;
        if IdentityMap::delete_tagged(
            &raw mut (*this).map,
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate((*this).isolate).basic_block_counters_marker().base.base.base,
            ),
            &raw mut key,
        ) {
            IdentityMap::<u32, FreeStoreAllocationPolicy>::insert(
                &raw mut (*this).map,
                DirectHandle::from_handle_byte_array(counters),
                key,
            );
        }
    }

    /// Should be called after all affected code (e.g. builtins and bytecode
    /// handlers) has been generated.
    pub unsafe fn finalize(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        // DCHECK_EQ(ReadOnlyRoots(isolate).empty_fixed_array(), isolate->heap()->builtins_constants_table());
        rt::dcheck!(Isolate::is_generating_embedded_builtins((*this).isolate));
        // An empty map means there's nothing to do.
        if IdentityMapBase::empty(&raw mut (*this).map as *const IdentityMapBase) {
            return;
        }
        let table = DirectHandle::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            IdentityMapBase::size(&raw mut (*this).map as *const IdentityMapBase) as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let builtins = Isolate::builtins((*this).isolate);
        rt::scoped!(IteratableScope<u32, FreeStoreAllocationPolicy>, it_scope = <IteratableScope<u32, FreeStoreAllocationPolicy>>::new(&raw mut (*this).map));
        let mut it = IteratableScope::begin(&raw mut it_scope);
        while it.ne(IteratableScope::end(&raw mut it_scope)) {
            let index = *it.entry();
            let mut value = it.key();
            if is::<Object, _, CastTraitsImpl<Code>, CastTraitsCode, (), false, (), CastTraitsCode, (), _, _, _, _, _>(
                value,
            ) {
                let code = trusted_cast::<Code, Object, _, Tagged<Code>>(value);
                if matches!(Code::kind(code.arrow()), CodeKind::BUILTIN) {
                    // Replace placeholder code objects with the real builtin.
                    // See also: SetupIsolateDelegate::populate_with_placeholders.
                    // TODO(jgruber): Deduplicate placeholders and their corresponding
                    // builtin.
                    TaggedObject::assign(
                        &raw mut value,
                        Builtins::code(builtins, Code::builtin_id(code.arrow())).base.base,
                    );
                }
            }
            rt::dcheck!(is_heap_object(value));
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                table.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index,
                value,
                DEFAULT_MODE,
            );
            IdentityMapIterator::inc(&raw mut it);
        }
        Heap::set_builtins_constants_table_2(Isolate::heap_mut((*this).isolate), table.deref());
    }
}
