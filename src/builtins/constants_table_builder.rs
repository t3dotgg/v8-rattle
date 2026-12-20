// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/constants-table-builder.cc, src/builtins/constants-table-builder.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::thread_id::ThreadId;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_Object, HandleScope, Handle_ByteArray, Handle_InstructionStream,
    Handle_Object,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::{Is_Code_Object, TrustedCast_Code_Object_Tagged};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::allocation::FreeStoreAllocationPolicy;
use crate::src::utils::identity_map::{
    IdentityMapBase, IdentityMap_u32_FreeStoreAllocationPolicy,
    IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope, IdentityMap_u32_FreeStoreAllocationPolicy_Iterator_,
};

impl BuiltinsConstantsTableBuilder {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).map_ = IdentityMap_u32_FreeStoreAllocationPolicy::new(
            Isolate::heap(isolate),
            rt::zeroed!(FreeStoreAllocationPolicy),
        );
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    pub unsafe fn AddObject(this: *mut Self, object: Handle_Object) -> u32 {
        // This method is called concurrently from both the main thread and
        // compilation threads. Constant indices need to be reproducible during
        // builtin generation, so the main thread pre-adds all the constants. A lock
        // is still needed since the map data structure is still being concurrently
        // accessed.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        if ThreadId::Current().op_ne(Isolate::thread_id((*this).isolate_)) {
            let find_result = IdentityMap_u32_FreeStoreAllocationPolicy::Find_DirectHandle_Object(
                &raw const (*this).map_,
                DirectHandle_Object::new_Object(object),
            );
            *find_result
        } else {
            let find_result = IdentityMap_u32_FreeStoreAllocationPolicy::FindOrInsert_DirectHandle_Object(
                &raw mut (*this).map_,
                DirectHandle_Object::new_Object(object),
            );
            if !find_result.already_exists {
                *find_result.entry =
                    IdentityMapBase::size(&raw mut (*this).map_ as *const IdentityMapBase).wrapping_sub(1) as u32;
            }
            *find_result.entry
        }
    }

    pub unsafe fn HasObject(this: *const Self, object: Handle_Object) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        let find_result = IdentityMap_u32_FreeStoreAllocationPolicy::Find_DirectHandle_Object(
            &raw const (*this).map_,
            DirectHandle_Object::new_Object(object),
        );
        !find_result.is_null()
    }

    pub unsafe fn PatchSelfReference(
        this: *mut Self,
        self_reference: DirectHandle_Object,
        code_object: Handle_InstructionStream,
    ) {
        let mut key: u32 = 0;
        if IdentityMap_u32_FreeStoreAllocationPolicy::Delete_DirectHandle_Object(
            &raw mut (*this).map_,
            self_reference,
            &raw mut key,
        ) {
            IdentityMap_u32_FreeStoreAllocationPolicy::Insert_DirectHandle_Object(
                &raw mut (*this).map_,
                DirectHandle_Object::new_InstructionStream(code_object),
                key,
            );
        }
    }

    pub unsafe fn PatchBasicBlockCountersReference(this: *mut Self, counters: Handle_ByteArray) {
        let mut key: u32 = 0;
        if IdentityMap_u32_FreeStoreAllocationPolicy::Delete(
            &raw mut (*this).map_,
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).basic_block_counters_marker().base.base.base,
            ),
            &raw mut key,
        ) {
            IdentityMap_u32_FreeStoreAllocationPolicy::Insert_DirectHandle_Object(
                &raw mut (*this).map_,
                DirectHandle_Object::new_ByteArray(counters),
                key,
            );
        }
    }

    pub unsafe fn Finalize(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        // An empty map means there's nothing to do.
        if IdentityMapBase::empty(&raw mut (*this).map_ as *const IdentityMapBase) {
            return;
        }
        let table = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            IdentityMapBase::size(&raw mut (*this).map_ as *const IdentityMapBase) as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        let builtins = Isolate::builtins((*this).isolate_);
        let mut it_scope = IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope::new(&raw mut (*this).map_);
        let _it_scope = rt::guard(&raw mut it_scope);
        let mut it = IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope::begin(&raw mut it_scope);
        while it.op_ne(IdentityMap_u32_FreeStoreAllocationPolicy_IteratableScope::end(&raw mut it_scope)) {
            let index = *it.entry();
            let mut value: Tagged_Object = it.key();
            if Is_Code_Object(value) {
                let code = TrustedCast_Code_Object_Tagged(value, SourceLocation::CurrentIfDebug());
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
            TaggedArrayBase_FixedArray_Object::set(
                table.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                index,
                value,
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            IdentityMap_u32_FreeStoreAllocationPolicy_Iterator_::op_inc(&raw mut it);
        }
        Heap::SetBuiltinsConstantsTable(Isolate::heap((*this).isolate_), table.op_deref());
    }
}

// Utility class to build the builtins constants table and store it on the root
// list. The constants table contains constants used by builtins, and is there
// to avoid directly embedding them into code objects, which would not be
// possible for off-heap (and thus immutable) code objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsConstantsTableBuilder {
    pub isolate_: *mut Isolate,
    pub map_: IdentityMap_u32_FreeStoreAllocationPolicy,
    // Protects accesses to map_, which is concurrently accessed when generating
    // builtins off-main-thread.
    pub mutex_: Mutex,
}

impl BuiltinsConstantsTableBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        IdentityMap_u32_FreeStoreAllocationPolicy::dtor(&raw mut (*this).map_);
    }
}
