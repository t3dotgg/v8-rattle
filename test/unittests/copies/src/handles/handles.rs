// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles-inl.h, src/handles/handles.h

use crate::lib::vector::VectorJSObjectDirectHandleUnchecked;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked, DirectHandleVector, Handle, HandleBase};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakMap, JSWeakSet};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::microtask::{CallbackTask, Microtask};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, SmallOrderedHashMap, SmallOrderedHashSet};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, ExternalString, InternalizedString, String};
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedReadOnly, TaggedSmi};
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::union::UnionStringHoleUninitializedHeapNumber;
use crate::src::wasm::wasm_objects::{WasmCustomMap, WasmTableObject};

impl DirectHandle<ReadOnly<FixedArray>> {
    #[inline(always)]
    pub unsafe fn with_object_fixed_array(
        object: TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>,
        isolate: *mut Isolate,
    ) -> Self {
        Self {
            handle: Handle::<ReadOnly<FixedArray>>::with_object_read_only(object, isolate),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<ReadOnly<InternalizedString>> {
    #[inline(always)]
    pub unsafe fn with_object_internalized_string(
        object: TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>,
        isolate: *mut Isolate,
    ) -> Self {
        Self {
            handle: Handle::<ReadOnly<InternalizedString>>::with_object_read_only(object, isolate),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<FixedArray> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_fixed_array_read_only(handle: DirectHandle<ReadOnly<FixedArray>>) -> Self {
        Self {
            handle: Handle::<FixedArray>::from_handle::<ReadOnly<FixedArray>>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<JSWeakCollection> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_weak_map(handle: DirectHandle<JSWeakMap>) -> Self {
        Self {
            handle: Handle::<JSWeakCollection>::from_handle::<JSWeakMap>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_weak_set(handle: DirectHandle<JSWeakSet>) -> Self {
        Self {
            handle: Handle::<JSWeakCollection>::from_handle::<JSWeakSet>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_weak_set(handle: Handle<JSWeakSet>) -> Self {
        Self { handle: Handle::<JSWeakCollection>::from_handle::<JSWeakSet>(handle), _of: std::marker::PhantomData }
    }
}

impl DirectHandle<Microtask> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_callback_task(handle: DirectHandle<CallbackTask>) -> Self {
        Self { handle: Handle::<Microtask>::from_handle::<CallbackTask>(handle.handle), _of: std::marker::PhantomData }
    }
}

impl DirectHandle<Object> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_boolean(handle: DirectHandle<Boolean>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<Boolean>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_heap_number(handle: DirectHandle<HeapNumber>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<HeapNumber>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_load_handler(handle: DirectHandle<LoadHandler>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<LoadHandler>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_table_object(handle: DirectHandle<WasmTableObject>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<WasmTableObject>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_transition_array(handle: Handle<TransitionArray>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<TransitionArray>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union_3(handle: Handle<UnionStringHoleUninitializedHeapNumber>) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<UnionStringHoleUninitializedHeapNumber>(handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<String> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_cons_string(handle: DirectHandle<ConsString>) -> Self {
        Self { handle: Handle::<String>::from_handle::<ConsString>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_external_string(handle: DirectHandle<ExternalString>) -> Self {
        Self { handle: Handle::<String>::from_handle::<ExternalString>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_internalized_string_read_only(
        handle: DirectHandle<ReadOnly<InternalizedString>>,
    ) -> Self {
        Self {
            handle: Handle::<String>::from_handle::<ReadOnly<InternalizedString>>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_external_string(handle: Handle<ExternalString>) -> Self {
        Self { handle: Handle::<String>::from_handle::<ExternalString>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn equals(self, other: Self) -> bool { self.handle.equals(other.handle) }
}

impl DirectHandle<HeapObject> {
    #[inline(always)]
    pub unsafe fn from_handle_ordered_hash_map(handle: Handle<OrderedHashMap>) -> Self {
        Self { handle: Handle::<HeapObject>::from_handle::<OrderedHashMap>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_ordered_hash_set(handle: Handle<OrderedHashSet>) -> Self {
        Self { handle: Handle::<HeapObject>::from_handle::<OrderedHashSet>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_small_ordered_hash_map(handle: Handle<SmallOrderedHashMap>) -> Self {
        Self { handle: Handle::<HeapObject>::from_handle::<SmallOrderedHashMap>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_small_ordered_hash_set(handle: Handle<SmallOrderedHashSet>) -> Self {
        Self { handle: Handle::<HeapObject>::from_handle::<SmallOrderedHashSet>(handle), _of: std::marker::PhantomData }
    }
}

impl DirectHandle<Map> {
    #[inline(always)]
    pub unsafe fn from_handle_wasm_custom_map(handle: Handle<WasmCustomMap>) -> Self {
        Self { handle: Handle::<Map>::from_handle::<WasmCustomMap>(handle), _of: std::marker::PhantomData }
    }
}

impl DirectHandleVector<JSObject> {
    #[inline]
    pub unsafe fn emplace_back_js_object(this: *mut Self, args: Handle<JSObject>) {
        VectorJSObjectDirectHandleUnchecked::push_back_move(
            &raw mut (*this).backing,
            DirectHandleUnchecked::<JSObject>::from_direct_handle(DirectHandle::<JSObject>::from_handle(args)),
        );
    }
}

impl Handle<Smi> {
    #[inline(always)]
    pub unsafe fn with_object_and_local_heap_smi(object: TaggedSmi, local_heap: *mut LocalHeap) -> Self {
        Self {
            base: HandleBase::with_object_and_local_heap(object.base.ptr(), local_heap),
            _of: std::marker::PhantomData,
        }
    }
}
