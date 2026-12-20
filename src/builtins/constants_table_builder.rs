// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/constants-table-builder.cc, src/builtins/constants-table-builder.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::thread_id::ThreadId;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::{Is_Code_Object, internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, kDefaultMode};
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::allocation::FreeStoreAllocationPolicy;
use crate::src::utils::identity_map::{
    IdentityMapBase, IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope,
    IdentityMap_u32_FreeStoreAllocationPolicy_Iterator_, internal_IdentityMap_03147,
};

impl BuiltinsConstantsTableBuilder {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).map_ = internal_IdentityMap_03147::<u32, FreeStoreAllocationPolicy>::new_FreeStoreAllocationPolicy(
            Isolate::heap(isolate),
            rt::zeroed!(FreeStoreAllocationPolicy),
        );
        Mutex::ctor(&raw mut (*this).mutex_);
        // Ensure this is only called once per Isolate.
        // And that the initial value of the builtins constants table can be treated
        // as a constant, which means that codegen will load it using the root
        // register.
    }

    /// Returns the index within the builtins constants table for the given
    /// object, possibly adding the object to the table. Objects are deduplicated.
    pub unsafe fn AddObject(this: *mut Self, object: Handle<Object>) -> u32 {
        // This method is called concurrently from both the main thread and
        // compilation threads. Constant indices need to be reproducible during
        // builtin generation, so the main thread pre-adds all the constants. A lock
        // is still needed since the map data structure is still being concurrently
        // accessed.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if ThreadId::Current().op_ne(Isolate::thread_id((*this).isolate_)) {
            let find_result = internal_IdentityMap_03147::<u32, FreeStoreAllocationPolicy>::Find_DirectHandle_Object(
                &raw const (*this).map_,
                DirectHandle::<Object>::internal_new_T_674_f08ef(object),
            );
            *find_result
        } else {
            let find_result =
                internal_IdentityMap_03147::<u32, FreeStoreAllocationPolicy>::FindOrInsert_DirectHandle_Object(
                    &raw mut (*this).map_,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(object),
                );
            if !find_result.already_exists {
                *find_result.entry =
                    IdentityMapBase::size(&raw mut (*this).map_ as *const IdentityMapBase).wrapping_sub(1) as u32;
            }
            *find_result.entry
        }
    }

    pub unsafe fn HasObject(this: *const Self, object: Handle<Object>) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
        let find_result = internal_IdentityMap_03147::<u32, FreeStoreAllocationPolicy>::Find_DirectHandle_Object(
            &raw const (*this).map_,
            DirectHandle::<Object>::internal_new_T_674_f08ef(object),
        );
        !find_result.is_null()
    }

    /// Self-references during code generation start out by referencing a handle
    /// with a temporary dummy object. Once the final InstructionStream object
    /// exists, such entries in the constants map must be patched up.
    pub unsafe fn PatchSelfReference(
        this: *mut Self,
        self_reference: DirectHandle<Object>,
        code_object: Handle<InstructionStream>,
    ) {
        let mut key: u32 = 0;
        if internal_IdentityMap_03147::<u32, FreeStoreAllocationPolicy>::Delete_DirectHandle_Object(
            &raw mut (*this).map_,
            self_reference,
            &raw mut key,
        ) {
            internal_IdentityMap_03147::<u32, FreeStoreAllocationPolicy>::Insert_DirectHandle_Object(
                &raw mut (*this).map_,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<InstructionStream>(code_object),
                key,
            );
        }
    }

    /// References to the array that stores basic block usage counters start out as
    /// references to a unique oddball. Once the actual array has been allocated,
    /// such entries in the constants map must be patched up.
    pub unsafe fn PatchBasicBlockCountersReference(this: *mut Self, counters: Handle<ByteArray>) {
        let mut key: u32 = 0;
        if internal_IdentityMap_03147::<u32, FreeStoreAllocationPolicy>::Delete(
            &raw mut (*this).map_,
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).basic_block_counters_marker().base.base.base,
            ),
            &raw mut key,
        ) {
            internal_IdentityMap_03147::<u32, FreeStoreAllocationPolicy>::Insert_DirectHandle_Object(
                &raw mut (*this).map_,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<ByteArray>(counters),
                key,
            );
        }
    }

    /// Should be called after all affected code (e.g. builtins and bytecode
    /// handlers) has been generated.
    pub unsafe fn Finalize(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        // An empty map means there's nothing to do.
        if IdentityMapBase::empty(&raw mut (*this).map_ as *const IdentityMapBase) {
            return;
        }
        let table = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                IdentityMapBase::size(&raw mut (*this).map_ as *const IdentityMapBase) as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        let builtins = Isolate::builtins((*this).isolate_);
        let mut it_scope = IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope::new(&raw mut (*this).map_);
        let _it_scope = rt::guard(&raw mut it_scope);
        let mut it = IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope::begin(&raw mut it_scope);
        while it.op_ne(IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope::end(&raw mut it_scope)) {
            let index = *it.entry();
            let mut value = it.key();
            if Is_Code_Object(value) {
                let code = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<Code>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                );
                if Code::kind(code.op_arrow()) == code_kind::BUILTIN {
                    // Replace placeholder code objects with the real builtin.
                    // See also: SetupIsolateDelegate::PopulateWithPlaceholders.
                    // TODO(jgruber): Deduplicate placeholders and their corresponding
                    // builtin.
                    Tagged_Object::op_assign(
                        &raw mut value,
                        Builtins::code(builtins, Code::builtin_id(code.op_arrow())).base.base,
                    );
                }
            }
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                index,
                value,
                kDefaultMode,
            );
            IdentityMap_u32_FreeStoreAllocationPolicy_Iterator_::op_inc(&raw mut it);
        }
        Heap::SetBuiltinsConstantsTable(Isolate::heap((*this).isolate_), table.internal_op_deref_const_6bcd5());
    }
}

/// Utility class to build the builtins constants table and store it on the root
/// list. The constants table contains constants used by builtins, and is there
/// to avoid directly embedding them into code objects, which would not be
/// possible for off-heap (and thus immutable) code objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsConstantsTableBuilder {
    pub isolate_: *mut Isolate,
    pub map_: internal_IdentityMap_03147<u32, FreeStoreAllocationPolicy>,
    /// Protects accesses to map_, which is concurrently accessed when generating
    /// builtins off-main-thread.
    pub mutex_: Mutex,
}

impl BuiltinsConstantsTableBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        internal_IdentityMap_03147::<u32, FreeStoreAllocationPolicy>::internal_dtor_9f51f(&raw mut (*this).map_);
    }
}
