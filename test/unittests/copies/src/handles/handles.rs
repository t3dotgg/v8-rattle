// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles-inl.h, src/handles/handles.h

use std::marker::PhantomData;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleDeleteCounter, DirectHandleFixedArray, DirectHandleInternalizedString,
    DirectHandleUnchecked, DirectHandleVector, DirectHandleWithSharedManagedTag, Handle, HandleBase, Handle_2,
};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::descriptor_array::EnumCache;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakMap, JSWeakSet};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::managed::{Managed, TrustedManaged};
use crate::src::objects::map::Map;
use crate::src::objects::microtask::{CallbackTask, Microtask};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, SmallOrderedHashMap, SmallOrderedHashSet};
use crate::src::objects::shared_function_info::PreparseData;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, ExternalString, InternalizedString, String};
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedReadOnly, TaggedSmi};
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::union::{JSAny, UnionStringHoleUninitializedHeapNumber};
use crate::src::wasm::wasm_objects::{WasmCustomMap, WasmTableObject};
use crate::test_::unittests::objects::managed_unittest::{DeleteCounter, WithSharedManagedTag};
use rt::{Place as _, Ptr, Text as _};

impl Handle_2<HeapObject> {
    /// Constructor for handling automatic up casting.
    /// Ex. Handle<JSFunction> can be passed when Handle<Object> is expected.
    #[inline(always)]
    pub unsafe fn from_handle_undefined(handle: Handle<ReadOnly<Undefined>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }
}

impl Handle<Object> {
    #[inline(always)]
    pub unsafe fn from_handle_smi_union_5(handle: Handle<UnionStringHoleUninitializedHeapNumber>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }
}

impl Handle_2<String> {
    #[inline(always)]
    pub unsafe fn from_handle_internalized_string(handle: Handle<ReadOnly<InternalizedString>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }
}

impl DirectHandleFixedArray {
    #[inline(always)]
    pub unsafe fn with_object_fixed_array(
        object: TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>,
        isolate: Ptr<Isolate>,
    ) -> Self {
        Self { handle: Handle::with_object_read_only(object, isolate), _of: PhantomData }
    }
}

impl DirectHandleInternalizedString {
    #[inline(always)]
    pub unsafe fn with_object_internalized_string(
        object: TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>,
        isolate: Ptr<Isolate>,
    ) -> Self {
        Self { handle: Handle::with_object_read_only(object, isolate), _of: PhantomData }
    }
}

impl DirectHandle<FixedArray> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_fixed_array_read_only(handle: DirectHandleFixedArray) -> Self {
        Self { handle: Handle_2::from_handle_read_only(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<JSWeakCollection> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_weak_map(handle: DirectHandle<JSWeakMap>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_weak_set(handle: DirectHandle<JSWeakSet, Handle_2<JSWeakSet>>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_weak_set(handle: Handle_2<JSWeakSet>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<Microtask> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_callback_task(handle: DirectHandle<CallbackTask>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<Object, Handle<Object>> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_boolean(handle: DirectHandle<Boolean>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_heap_number(handle: DirectHandle<HeapNumber>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_load_handler(handle: DirectHandle<LoadHandler>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_table_object(handle: DirectHandle<WasmTableObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_transition_array(handle: Handle_2<TransitionArray>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union_3(handle: Handle<UnionStringHoleUninitializedHeapNumber>) -> Self {
        Self { handle: Handle::<Object>::from_handle_smi_union_5(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn is_identical_to_js_any(self, other: Handle<JSAny>) -> bool {
        self.handle.is_identical_to_handle_base(other.base)
    }
}

impl DirectHandle<String> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_cons_string(handle: DirectHandle<ConsString>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_external_string(handle: DirectHandle<ExternalString>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_internalized_string_read_only(handle: DirectHandleInternalizedString) -> Self {
        Self { handle: Handle_2::<String>::from_handle_internalized_string(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_external_string(handle: Handle_2<ExternalString>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn equals(self, other: Self) -> bool { self.handle.equals(other.handle) }
}

impl DirectHandle<HeapObject> {
    #[inline(always)]
    pub unsafe fn from_handle_ordered_hash_map(handle: Handle_2<OrderedHashMap>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_ordered_hash_set(handle: Handle_2<OrderedHashSet>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_small_ordered_hash_map(handle: Handle_2<SmallOrderedHashMap>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_small_ordered_hash_set(handle: Handle_2<SmallOrderedHashSet>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<Map> {
    #[inline(always)]
    pub unsafe fn from_handle_wasm_custom_map(handle: Handle_2<WasmCustomMap>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }
}

/// ----------------------------------------------------------------------------
/// When conservative stack scanning is disabled, DirectHandle is a wrapper
/// around IndirectHandle (i.e. Handle). To preserve conservative stack scanning
/// semantics, DirectHandle be implicitly created from an IndirectHandle, but
/// does not implicitly convert to an IndirectHandle.
rt::leads!(DirectHandle<EnumCache> => EnumCache, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSWeakMap> => JSWeakMap, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSWeakSet, Handle_2<JSWeakSet>> => JSWeakSet, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandleWithSharedManagedTag => Managed<WithSharedManagedTag>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<PreparseData> => PreparseData, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandleDeleteCounter => TrustedManaged<DeleteCounter>, |this| this.arrow().arrow().arrow());

impl DirectHandleVector<JSObject> {
    #[inline]
    pub unsafe fn emplace_back_js_object(&self, args: Handle_2<JSObject>) {
        self.backing
            .push_back_move(DirectHandleUnchecked::from_direct_handle(<DirectHandle<JSObject>>::from_handle(args)));
    }
}

impl Handle<Smi> {
    #[inline(always)]
    pub unsafe fn with_object_and_local_heap(object: TaggedSmi, local_heap: Ptr<LocalHeap>) -> Self {
        Self { base: HandleBase::with_object_and_local_heap(object.ptr(), local_heap), _of: PhantomData }
    }
}
