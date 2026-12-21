// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/maybe-handles-inl.h, src/handles/maybe-handles.h

use std::marker::PhantomData;
use crate::include::v8_maybe::NullMaybeType;
use crate::lib::optional::NewWithNullMaybeType;
use crate::lib::ostream::{ostream, print_str};
use crate::src::api::api::ToHandle;
use crate::src::base::logging::check;
use crate::src::base::small_vector::{New, NewWithObject};
use crate::src::builtins::builtins_utils;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleJSReceiverFixedArray, Handle, HandleBase, Handle_2, Null, UncheckedCast,
    direct_handle_tagged,
};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::code::CodeWrapper;
use crate::src::objects::dictionary::NumberDictionary;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBufferView, JSDataViewOrRabGsabDataView, JSTypedArray};
use crate::src::objects::js_function::{JSFunction, JSWrappedFunction};
use crate::src::objects::js_objects::{JSIteratorResult, JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::shared_function_info::{UncompiledData, UncompiledDataWithoutPreparseData};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, SeqTwoByteString, String};
use crate::src::objects::struct_::{AccessorPair, ForInEnumeratorHolder};
use crate::src::objects::tagged::{
    TaggedHeapObject, TaggedObject, TaggedUnion, TaggedWeak, Weak, make_strong, make_weak_heap_object_reference,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{HeapObjectReference, JSAny, JSPrototype, MaybeObject, Number, Numeric};
use crate::src::wasm::wasm_objects::{
    WasmCapiFunctionData, WasmCustomMap, WasmExportedFunctionData, WasmFuncRef, WasmResumeData,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullMaybeHandleType {
    pub _empty: u8,
}

pub const NULL_MAYBE_HANDLE: NullMaybeHandleType = NullMaybeHandleType { _empty: 0 };

pub static NULL_MAYBE_HANDLE_STATIC: rt::Const<NullMaybeHandleType> = rt::Const::new(NULL_MAYBE_HANDLE);

/// ----------------------------------------------------------------------------
/// A Handle can be converted into a MaybeHandle. Converting a MaybeHandle
/// into a Handle requires checking that it does not point to nullptr. This
/// ensures nullptr checks before use.
///
/// Also note that MaybeHandles do not provide default equality comparison or
/// hashing operators on purpose. Such operators would be misleading, because
/// intended semantics is ambiguous between handle location and object identity.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle<T> {
    pub base: HandleBase,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] MaybeHandle<T>, base: HandleBase);

impl<T: Copy> MaybeHandle<T> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(Ptr::null()), _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type(p1: NullMaybeType) -> Self { Self::new() }

    #[inline(always)]
    pub unsafe fn from_null_maybe_handle_type(p1: NullMaybeHandleType) -> Self { Self::new() }

    /// Constructor for handling automatic up casting from Handle.
    /// Ex. Handle<JSArray> can be passed when MaybeHandle<Object> is expected.
    #[inline(always)]
    pub unsafe fn from_handle<S: Copy>(handle: Handle_2<S>) -> Self { Self { base: handle.base, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_handle_2(handle: Handle<T>) -> Self { Self { base: handle.base, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_handle_smi(handle: Handle<Smi>) -> Self { Self { base: handle.base, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_handle_number(handle: Handle<Number>) -> Self { Self { base: handle.base, _of: PhantomData } }

    /// Constructor for handling automatic up casting.
    /// Ex. MaybeHandle<JSArray> can be passed when MaybeHandle<Object> is
    /// expected.
    #[inline(always)]
    pub unsafe fn from_maybe_handle<S: Copy>(maybe_handle: MaybeHandle<S>) -> Self {
        Self { base: maybe_handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn check(self) {
        check!(!self.is_null(), c"!is_null()");
    }

    #[inline(always)]
    pub unsafe fn to_handle_checked(self) -> Handle_2<T> {
        self.check();
        Handle_2::with_location(self.location)
    }

    #[inline(always)]
    pub unsafe fn to_handle_checked_2(self) -> Handle<T> {
        self.check();
        Handle::with_location(self.location)
    }

    /// Convert to a Handle with a type that can be upcasted to.
    #[inline(always)]
    pub unsafe fn to_handle(self, out: Ptr<Handle_2<T>>) -> bool {
        if self.is_null() {
            *out.m() = Handle_2::null();
            false
        } else {
            *out.m() = Handle_2::with_location(self.location);
            true
        }
    }

    #[inline(always)]
    pub unsafe fn to_handle_3<U: Copy, V: Copy>(self, out: Ptr<U>) -> bool
    where
        U: New<V, T>,
        V: Null + builtins_utils::New,
    {
        if self.is_null() {
            *out.m() = <U as New<V, T>>::new(<V as Null>::null());
            false
        } else {
            *out.m() = <U as New<V, T>>::new(<V as builtins_utils::New>::new(self.location));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn to_handle_2(self, out: Ptr<Handle<T>>) -> bool {
        if self.is_null() {
            *out.m() = Handle::null();
            false
        } else {
            *out.m() = Handle::with_location(self.location);
            true
        }
    }

    /// Adapter methods to make error handling macros like
    /// ASSIGN_RETURN_ON_EXCEPTION work with MaybeHandles.
    #[inline(always)]
    pub unsafe fn to(self, out: Ptr<Handle_2<T>>) -> bool { self.to_handle(out) }

    #[inline(always)]
    pub unsafe fn to_3<U: Copy, V: Copy>(self, out: Ptr<U>) -> bool
    where
        U: New<V, T>,
        V: Null + builtins_utils::New,
    {
        self.to_handle_3::<U, V>(out)
    }

    #[inline(always)]
    pub unsafe fn to_2(self, out: Ptr<Handle<T>>) -> bool { self.to_handle_2(out) }

    #[inline(always)]
    pub unsafe fn to_direct_handle_direct_handle_ptr(self, out: Ptr<DirectHandle<T>>) -> bool {
        self.to_handle_direct_handle(out)
    }

    #[inline(always)]
    pub unsafe fn to_direct_handle(self, out: Ptr<DirectHandle<T, Handle<T>>>) -> bool {
        self.to_handle_direct_handle_direct_handle_ptr(out)
    }

    /// Location equality.
    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.address() == other.address() }

    #[inline(always)]
    pub unsafe fn with_location(location: Ptr<usize>) -> Self {
        Self { base: HandleBase::new(location), _of: PhantomData }
    }

    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn with_object<U: Copy, V: Copy>(object: U, isolate: Ptr<Isolate>) -> Self
    where
        Self: New<V, T>,
        V: NewWithObject<U, Ptr<Isolate>>,
    {
        <Self as New<V, T>>::new(handles::handle::<_, V>(object, isolate))
    }

    #[inline(always)]
    pub unsafe fn to_handle_direct_handle(self, out: Ptr<DirectHandle<T>>) -> bool {
        if self.location.is_null() {
            *out.m() = DirectHandle::null();
            false
        } else {
            *out.m() = DirectHandle::from_handle(Handle_2::<T>::with_location(self.location));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn to_handle_direct_handle_direct_handle_ptr(self, out: Ptr<DirectHandle<T, Handle<T>>>) -> bool {
        if self.location.is_null() {
            *out.m() = DirectHandle::null();
            false
        } else {
            *out.m() = DirectHandle::from_handle(Handle::<T>::with_location(self.location));
            true
        }
    }
}

impl MaybeHandle<Object> {
    #[inline(always)]
    pub unsafe fn from_handle_js_prototype(handle: Handle<JSPrototype>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_any(handle: Handle<JSAny>) -> Self { Self { base: handle.base, _of: PhantomData } }

    #[inline(always)]
    // DCHECK(!is_null());
    pub unsafe fn assert(self) {}

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.is_null() }
}

impl MaybeHandle<JSFunction> {
    #[inline(always)]
    pub unsafe fn to_direct_handle_js_function(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        self.to_handle_direct_handle_direct_handle_ptr_2(out)
    }
}

impl MaybeHandle<JSObject> {
    #[inline(always)]
    pub unsafe fn to_direct_handle_js_object(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        self.to_handle_direct_handle_js_object(out)
    }

    #[inline(always)]
    pub unsafe fn to_handle_direct_handle_js_object(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        if self.location.is_null() {
            *out.m() = DirectHandle::from_direct_handle_js_object(DirectHandle::null());
            false
        } else {
            *out.m() = DirectHandle::from_direct_handle_js_object(DirectHandle::from_handle(
                Handle_2::<JSObject>::with_location(self.location),
            ));
            true
        }
    }
}

impl MaybeHandle<JSReceiver> {
    #[inline(always)]
    pub unsafe fn to_direct_handle_js_receiver(self, out: Ptr<DirectHandle<JSAny, Handle<JSAny>>>) -> bool {
        self.to_handle_direct_handle_direct_handle_ptr_2(out)
    }
}

impl MaybeHandle<NumberDictionary> {
    #[inline(always)]
    pub unsafe fn to_direct_handle_number_dictionary(self, out: Ptr<DirectHandleJSReceiverFixedArray>) -> bool {
        self.to_handle_direct_handle_number_dictionary(out)
    }

    #[inline(always)]
    pub unsafe fn to_handle_direct_handle_number_dictionary(self, out: Ptr<DirectHandleJSReceiverFixedArray>) -> bool {
        if self.location.is_null() {
            *out.m() = DirectHandleJSReceiverFixedArray::from_direct_handle_number_dictionary(DirectHandle::null());
            false
        } else {
            *out.m() = DirectHandleJSReceiverFixedArray::from_direct_handle_number_dictionary(
                DirectHandle::from_handle(Handle_2::<NumberDictionary>::with_location(self.location)),
            );
            true
        }
    }
}

impl MaybeHandle<SeqOneByteString> {
    #[inline(always)]
    pub unsafe fn to_direct_handle_seq_one_byte_string(self, out: Ptr<DirectHandle<String>>) -> bool {
        self.to_handle_direct_handle_seq_one_byte_string(out)
    }

    #[inline(always)]
    pub unsafe fn to_handle_direct_handle_seq_one_byte_string(self, out: Ptr<DirectHandle<String>>) -> bool {
        if self.location.is_null() {
            *out.m() = DirectHandle::from_direct_handle_seq_one_byte_string(DirectHandle::null());
            false
        } else {
            *out.m() = DirectHandle::from_direct_handle_seq_one_byte_string(DirectHandle::from_handle(Handle_2::<
                SeqOneByteString,
            >::with_location(
                self.location
            )));
            true
        }
    }
}

impl MaybeHandle<SeqTwoByteString> {
    #[inline(always)]
    pub unsafe fn to_direct_handle_seq_two_byte_string(self, out: Ptr<DirectHandle<String>>) -> bool {
        self.to_handle_direct_handle_seq_two_byte_string(out)
    }

    #[inline(always)]
    pub unsafe fn to_handle_direct_handle_seq_two_byte_string(self, out: Ptr<DirectHandle<String>>) -> bool {
        if self.location.is_null() {
            *out.m() = DirectHandle::from_direct_handle_seq_two_byte_string(DirectHandle::null());
            false
        } else {
            *out.m() = DirectHandle::from_direct_handle_seq_two_byte_string(DirectHandle::from_handle(Handle_2::<
                SeqTwoByteString,
            >::with_location(
                self.location
            )));
            true
        }
    }
}

impl MaybeHandle<String> {
    #[inline(always)]
    pub unsafe fn to_direct_handle_string(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        self.to_handle_direct_handle_string(out)
    }

    #[inline(always)]
    pub unsafe fn to_handle_direct_handle_string(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        if self.location.is_null() {
            *out.m() = DirectHandle::from_direct_handle(DirectHandle::null());
            false
        } else {
            *out.m() = DirectHandle::from_direct_handle(DirectHandle::from_handle(Handle_2::<String>::with_location(
                self.location,
            )));
            true
        }
    }
}

impl MaybeHandle<JSAny> {
    #[inline(always)]
    pub unsafe fn to_direct_handle_js_any(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        self.to_handle_direct_handle_js_any(out)
    }

    #[inline(always)]
    pub unsafe fn to_handle_direct_handle_js_any(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        if self.location.is_null() {
            *out.m() = DirectHandle::from_direct_handle_js_any(DirectHandle::null());
            false
        } else {
            *out.m() = DirectHandle::from_direct_handle_js_any(DirectHandle::from_handle(
                Handle::<JSAny>::with_location(self.location),
            ));
            true
        }
    }
}

impl MaybeHandle<Number> {
    #[inline(always)]
    pub unsafe fn to_direct_handle_number(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        self.to_handle_direct_handle_number(out)
    }

    #[inline(always)]
    pub unsafe fn to_handle_direct_handle_number(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        if self.location.is_null() {
            *out.m() = DirectHandle::<Object, Handle<Object>>::from_direct_handle_number(DirectHandle::null());
            false
        } else {
            *out.m() = DirectHandle::<Object, Handle<Object>>::from_direct_handle_number(DirectHandle::from_handle(
                Handle::<Number>::with_location(self.location),
            ));
            true
        }
    }
}

impl<S: Copy, T: Copy> New<Handle_2<S>, S> for MaybeHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle_2<S>) -> Self { MaybeHandle::<T>::from_handle::<S>(handle) }
}

impl<T: Copy> New<Handle<T>, T> for MaybeHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle<T>) -> Self { MaybeHandle::<T>::from_handle_2(handle) }
}

/// A handle which contains a potentially weak pointer. Keeps it alive (strongly)
/// while the MaybeObjectHandle is alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeObjectHandle {
    pub reference_type: HeapObjectReferenceType,
    pub handle: MaybeHandle<Object>,
}

impl MaybeObjectHandle {
    #[inline]
    pub unsafe fn new() -> Self { Self { reference_type: HeapObjectReferenceType::STRONG, handle: MaybeHandle::new() } }

    #[inline]
    pub unsafe fn is_null(self) -> bool { self.handle.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle<T> {
    pub handle: MaybeHandle<T>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> MaybeDirectHandle<T> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle: MaybeHandle::new(), _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type(p1: NullMaybeType) -> Self {
        Self { handle: MaybeHandle::new(), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_null_maybe_handle_type(p1: NullMaybeHandleType) -> Self {
        Self { handle: MaybeHandle::new(), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object<U: Copy, V: Copy>(object: U, isolate: Ptr<Isolate>) -> Self
    where
        MaybeHandle<T>: New<V, T>,
        V: NewWithObject<U, Ptr<Isolate>>,
    {
        Self { handle: MaybeHandle::<T>::with_object::<U, V>(object, isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle(handle: DirectHandle<T>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_typed_array(handle: DirectHandle<JSTypedArray>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_object(handle: DirectHandle<JSObject>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_string(handle: DirectHandle<String>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_2(handle: DirectHandle<T, Handle<T>>) -> Self {
        Self { handle: MaybeHandle::from_handle_2(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_seq_one_byte_string(handle: DirectHandle<SeqOneByteString>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_seq_two_byte_string(handle: DirectHandle<SeqTwoByteString>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_smi(handle: DirectHandle<Smi, Handle<Smi>>) -> Self {
        Self { handle: MaybeHandle::from_handle_smi(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_number(handle: DirectHandle<Number, Handle<Number>>) -> Self {
        Self { handle: MaybeHandle::from_handle_number(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle<S: Copy, U: Copy>(handle: U) -> Self
    where
        MaybeHandle<T>: New<U, S>,
    {
        Self { handle: <MaybeHandle<T> as New<U, S>>::new(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_number(handle: Handle<Number>) -> Self {
        Self { handle: MaybeHandle::from_handle_number(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_maybe_direct_handle<S: Copy>(handle: MaybeDirectHandle<S>) -> Self {
        Self { handle: MaybeHandle::from_maybe_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_maybe_handle(handle: MaybeHandle<T>) -> Self { Self { handle, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_maybe_handle_2<S: Copy>(handle: MaybeHandle<S>) -> Self {
        Self { handle: MaybeHandle::from_maybe_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn to_handle_checked(self) -> DirectHandle<T> {
        DirectHandle::from_handle(self.handle.to_handle_checked())
    }

    #[inline(always)]
    pub unsafe fn to_handle_checked_2(self) -> DirectHandle<T, Handle<T>> {
        DirectHandle::from_handle(self.handle.to_handle_checked_2())
    }

    #[inline(always)]
    pub unsafe fn to_handle(self, out: Ptr<DirectHandle<T>>) -> bool { self.handle.to_handle_direct_handle(out) }

    #[inline(always)]
    pub unsafe fn to_handle_direct_handle_ptr(self, out: Ptr<DirectHandle<T, Handle<T>>>) -> bool {
        self.handle.to_handle_direct_handle_direct_handle_ptr(out)
    }

    /// Adapter methods to make error handling macros like
    /// ASSIGN_RETURN_ON_EXCEPTION work with MaybeDirectHandles.
    #[inline(always)]
    pub unsafe fn to(self, out: Ptr<DirectHandle<T>>) -> bool { self.to_handle(out) }

    #[inline(always)]
    pub unsafe fn to_direct_handle_ptr(self, out: Ptr<DirectHandle<T, Handle<T>>>) -> bool {
        self.to_handle_direct_handle_ptr(out)
    }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.is_null() }

    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle.is_null() }
}

impl MaybeDirectHandle<FixedArrayBase> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_fixed_array(handle: DirectHandle<FixedArray>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl MaybeDirectHandle<HeapObject> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_for_in_enumerator_holder(handle: DirectHandle<ForInEnumeratorHolder>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_function_template_info(handle: DirectHandle<FunctionTemplateInfo>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_map(handle: DirectHandle<Map>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_capi_function_data(handle: DirectHandle<WasmCapiFunctionData>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_exported_function_data(
        handle: DirectHandle<WasmExportedFunctionData>,
    ) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_resume_data(handle: DirectHandle<WasmResumeData>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl MaybeDirectHandle<JSArrayBufferView> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_data_view_or_rab_gsab_data_view(
        handle: DirectHandle<JSDataViewOrRabGsabDataView>,
    ) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl MaybeDirectHandle<JSReceiver> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_iterator_result(handle: DirectHandle<JSIteratorResult>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn to_js_receiver_object(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        self.to_handle_direct_handle_ptr_2(out)
    }

    #[inline(always)]
    pub unsafe fn to_js_receiver_js_any(self, out: Ptr<DirectHandle<JSAny, Handle<JSAny>>>) -> bool {
        self.to_handle_direct_handle_ptr_2(out)
    }
}

impl MaybeDirectHandle<Name> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_internalized_string(handle: DirectHandle<InternalizedString>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_symbol(handle: DirectHandle<Symbol>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl MaybeDirectHandle<Object> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_accessor_pair(handle: DirectHandle<AccessorPair>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_code_wrapper(handle: DirectHandle<CodeWrapper>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_heap_object(handle: DirectHandle<HeapObject>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_array(handle: DirectHandle<JSArray>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_function(handle: DirectHandle<JSFunction>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_receiver(handle: DirectHandle<JSReceiver>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_regexp(handle: DirectHandle<JSRegExp>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_wrapped_function(handle: DirectHandle<JSWrappedFunction>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_name(handle: DirectHandle<Name>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_regexp_match_info(handle: DirectHandle<RegExpMatchInfo>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_prototype(handle: DirectHandle<JSPrototype, Handle<JSPrototype>>) -> Self {
        Self { handle: MaybeHandle::<Object>::from_handle_js_prototype(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_any(handle: DirectHandle<JSAny, Handle<JSAny>>) -> Self {
        Self { handle: MaybeHandle::<Object>::from_handle_js_any(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_custom_map(handle: DirectHandle<WasmCustomMap>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_func_ref(handle: DirectHandle<WasmFuncRef>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_any(handle: Handle<JSAny>) -> Self {
        Self { handle: MaybeHandle::<Object>::from_handle_js_any(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn assert(self) {}

    #[inline(always)]
    pub unsafe fn check(self) { self.handle.check(); }
}

impl MaybeDirectHandle<UncompiledData> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_uncompiled_data_without_preparse_data(
        handle: DirectHandle<UncompiledDataWithoutPreparseData>,
    ) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl MaybeDirectHandle<Numeric> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_bigint(handle: DirectHandle<BigInt>) -> Self {
        Self { handle: MaybeHandle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl MaybeDirectHandle<BigInt> {
    #[inline(always)]
    pub unsafe fn to_handle_bigint(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        self.handle.to_handle_direct_handle_bigint(out)
    }

    #[inline(always)]
    pub unsafe fn to_bigint(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool { self.to_handle_bigint(out) }
}

impl MaybeDirectHandle<JSFunction> {
    #[inline(always)]
    pub unsafe fn to_handle_js_function(self, out: Ptr<DirectHandle<JSReceiver>>) -> bool {
        self.handle.to_handle_direct_handle_direct_handle_ptr_2(out)
    }
}

impl MaybeDirectHandle<JSObject> {
    #[inline(always)]
    pub unsafe fn to_handle_js_object(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        self.handle.to_handle_direct_handle_js_object(out)
    }

    #[inline(always)]
    pub unsafe fn to_js_object(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        self.to_handle_js_object(out)
    }
}

impl MaybeDirectHandle<JSPromise> {
    #[inline(always)]
    pub unsafe fn to_handle_js_promise(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        self.handle.to_handle_direct_handle_js_promise(out)
    }
}

impl MaybeDirectHandle<JSReceiver> {
    #[inline(always)]
    pub unsafe fn to_handle_direct_handle_ptr_2<S: Copy>(self, out: Ptr<DirectHandle<S, Handle<S>>>) -> bool {
        self.handle.to_handle_direct_handle_direct_handle_ptr_2(out)
    }
}

impl MaybeDirectHandle<String> {
    #[inline(always)]
    pub unsafe fn to_handle_string(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        self.handle.to_handle_direct_handle_string(out)
    }

    #[inline(always)]
    pub unsafe fn to_string(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool { self.to_handle_string(out) }
}

impl MaybeDirectHandle<JSPrototype> {
    #[inline(always)]
    pub unsafe fn to_handle_js_prototype(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        self.handle.to_handle_direct_handle_js_prototype(out)
    }

    #[inline(always)]
    pub unsafe fn to_js_prototype(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        self.to_handle_js_prototype(out)
    }
}

impl MaybeDirectHandle<JSAny> {
    #[inline(always)]
    pub unsafe fn to_handle_js_any(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        self.handle.to_handle_direct_handle_js_any(out)
    }

    #[inline(always)]
    pub unsafe fn to_js_any(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool { self.to_handle_js_any(out) }
}

impl MaybeDirectHandle<Number> {
    #[inline(always)]
    pub unsafe fn to_handle_number(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        self.handle.to_handle_direct_handle_number(out)
    }

    #[inline(always)]
    pub unsafe fn to_number(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool { self.to_handle_number(out) }
}

impl<T: Copy> NewWithNullMaybeType<NullMaybeType> for MaybeDirectHandle<T> {
    #[inline(always)]
    unsafe fn new(p1: NullMaybeType) -> Self { MaybeDirectHandle::<T>::from_null_maybe_type(p1) }
}

impl<T: Copy> New<DirectHandle<T>, T> for MaybeDirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<T>) -> Self { MaybeDirectHandle::<T>::from_direct_handle(handle) }
}

impl<T: Copy> New<MaybeHandle<T>, T> for MaybeDirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: MaybeHandle<T>) -> Self { MaybeDirectHandle::<T>::from_maybe_handle(handle) }
}

impl<T: Copy> ToHandle<T, Handle_2<T>> for MaybeDirectHandle<T> {
    #[inline(always)]
    unsafe fn to_handle(&self, out: Ptr<DirectHandle<T>>) -> bool { MaybeDirectHandle::<T>::to_handle(*self, out) }
}

impl<T: Copy> ToHandle<T, Handle<T>> for MaybeDirectHandle<T> {
    #[inline(always)]
    unsafe fn to_handle(&self, out: Ptr<DirectHandle<T, Handle<T>>>) -> bool {
        MaybeDirectHandle::<T>::to_handle_direct_handle_ptr(*self, out)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeObjectDirectHandle {
    pub reference_type: HeapObjectReferenceType,
    pub handle: MaybeDirectHandle<Object>,
}

impl MaybeObjectDirectHandle {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { reference_type: HeapObjectReferenceType::STRONG, handle: MaybeDirectHandle::new() }
    }

    #[inline]
    pub unsafe fn with_object(object: DirectHandle<Object, Handle<Object>>) -> Self {
        Self {
            reference_type: HeapObjectReferenceType::STRONG,
            handle: MaybeDirectHandle::from_direct_handle_2(object),
        }
    }

    #[inline]
    pub unsafe fn weak(object: DirectHandle<Object, Handle<Object>>) -> Self {
        Self::with_object_and_reference_type(object, HeapObjectReferenceType::WEAK)
    }

    #[inline]
    pub unsafe fn object(self) -> DirectHandle<Object, Handle<Object>> { self.handle.to_handle_checked_2() }

    #[inline]
    pub unsafe fn is_null(self) -> bool { self.handle.is_null() }

    #[inline]
    pub unsafe fn reference_type(self) -> HeapObjectReferenceType { self.reference_type }

    #[inline]
    pub unsafe fn with_object_and_reference_type(
        object: DirectHandle<Object, Handle<Object>>,
        reference_type: HeapObjectReferenceType,
    ) -> Self {
        Self { reference_type, handle: MaybeDirectHandle::from_direct_handle_2(object) }
    }
}

#[inline]
pub unsafe fn unchecked_cast<To: Copy, From: Copy>(value: MaybeHandle<From>) -> MaybeHandle<To> {
    MaybeHandle::with_location(value.location())
}

impl<To: Copy, From: Copy> UncheckedCast<MaybeHandle<To>, To, From> for MaybeHandle<From> {
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> MaybeHandle<To> { unchecked_cast::<To, From>(value) }
}

impl MaybeHandle<BigInt> {
    #[inline(always)]
    pub unsafe fn to_handle_direct_handle_bigint(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        if self.location.is_null() {
            *out.m() = DirectHandle::from_direct_handle_bigint(DirectHandle::null());
            false
        } else {
            *out.m() = DirectHandle::from_direct_handle_bigint(DirectHandle::from_handle(
                Handle_2::<BigInt>::with_location(self.location),
            ));
            true
        }
    }
}

impl MaybeHandle<JSFunction> {
    #[inline(always)]
    pub unsafe fn to_handle_direct_handle_direct_handle_ptr_2<S: Copy, T: Copy>(
        self,
        out: Ptr<DirectHandle<S, T>>,
    ) -> bool
    where
        T: New<Handle_2<JSFunction>, JSFunction>,
    {
        if self.location.is_null() {
            *out.m() = DirectHandle::<S, T>::from_direct_handle_js_function(DirectHandle::null());
            false
        } else {
            *out.m() =
                DirectHandle::<S, T>::from_direct_handle_js_function(DirectHandle::from_handle(
                    Handle_2::<JSFunction>::with_location(self.location),
                ));
            true
        }
    }
}

impl MaybeHandle<JSPromise> {
    #[inline(always)]
    pub unsafe fn to_handle_direct_handle_js_promise(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        if self.location.is_null() {
            *out.m() = DirectHandle::from_direct_handle_js_promise(DirectHandle::null());
            false
        } else {
            *out.m() = DirectHandle::from_direct_handle_js_promise(DirectHandle::from_handle(
                Handle_2::<JSPromise>::with_location(self.location),
            ));
            true
        }
    }
}

impl MaybeHandle<JSReceiver> {
    #[inline(always)]
    pub unsafe fn to_handle_direct_handle_direct_handle_ptr_2<S: Copy>(
        self,
        out: Ptr<DirectHandle<S, Handle<S>>>,
    ) -> bool {
        if self.location.is_null() {
            *out.m() = DirectHandle::from_direct_handle_js_receiver(DirectHandle::null());
            false
        } else {
            *out.m() = DirectHandle::from_direct_handle_js_receiver(DirectHandle::from_handle(
                Handle_2::<JSReceiver>::with_location(self.location),
            ));
            true
        }
    }
}

impl MaybeHandle<JSPrototype> {
    #[inline(always)]
    pub unsafe fn to_handle_direct_handle_js_prototype(self, out: Ptr<DirectHandle<Object, Handle<Object>>>) -> bool {
        if self.location.is_null() {
            *out.m() = DirectHandle::from_direct_handle_js_prototype(DirectHandle::null());
            false
        } else {
            *out.m() = DirectHandle::from_direct_handle_js_prototype(DirectHandle::from_handle(
                Handle::<JSPrototype>::with_location(self.location),
            ));
            true
        }
    }
}

impl MaybeObjectHandle {
    #[inline]
    pub unsafe fn with_object_maybe_object(
        object: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        isolate: Ptr<Isolate>,
    ) -> Self {
        let mut this = Self { reference_type: HeapObjectReferenceType::WEAK, handle: MaybeHandle::new() };
        let mut heap_object = TaggedHeapObject::new();
        rt::dcheck!(!object.base.is_cleared_weak());
        if object.get_heap_object_if_weak_weak(heap_object.p()) {
            this.handle =
                MaybeHandle::<Object>::from_handle(handles::handle::<_, Handle_2<HeapObject>>(heap_object, isolate));
            this.reference_type = HeapObjectReferenceType::WEAK;
        } else {
            this.handle = MaybeHandle::from_handle_2(handles::handle::<_, Handle<Object>>(
                cast::<Object, MaybeObject, _, TaggedObject>(object),
                isolate,
            ));
            this.reference_type = HeapObjectReferenceType::STRONG;
        }
        this
    }

    #[inline]
    pub unsafe fn with_object_maybe_object_with_local_heap(
        object: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        local_heap: Ptr<LocalHeap>,
    ) -> Self {
        let mut this = Self { reference_type: HeapObjectReferenceType::WEAK, handle: MaybeHandle::new() };
        let mut heap_object = TaggedHeapObject::new();
        rt::dcheck!(!object.base.is_cleared_weak());
        if object.get_heap_object_if_weak_weak(heap_object.p()) {
            this.handle = MaybeHandle::<Object>::from_handle(handles::handle_local_heap::<_, Handle_2<HeapObject>>(
                heap_object,
                local_heap,
            ));
            this.reference_type = HeapObjectReferenceType::WEAK;
        } else {
            this.handle = MaybeHandle::from_handle_2(handles::handle_local_heap::<_, Handle<Object>>(
                cast::<Object, MaybeObject, _, TaggedObject>(object),
                local_heap,
            ));
            this.reference_type = HeapObjectReferenceType::STRONG;
        }
        this
    }

    #[inline]
    pub unsafe fn with_object(object: Handle<Object>) -> Self {
        Self { reference_type: HeapObjectReferenceType::STRONG, handle: MaybeHandle::from_handle_2(object) }
    }

    #[inline]
    pub unsafe fn with_object_tagged(object: TaggedObject, isolate: Ptr<Isolate>) -> Self {
        Self {
            reference_type: HeapObjectReferenceType::STRONG,
            handle: MaybeHandle::with_object::<_, Handle<Object>>(object, isolate),
        }
    }

    #[inline]
    pub unsafe fn with_object_tagged_with_reference_type(
        object: TaggedObject,
        reference_type: HeapObjectReferenceType,
        isolate: Ptr<Isolate>,
    ) -> Self {
        Self {
            reference_type,
            handle: MaybeHandle::from_handle_2(handles::handle::<_, Handle<Object>>(object, isolate)),
        }
    }

    #[inline]
    pub unsafe fn with_object_and_reference_type(
        object: Handle<Object>,
        reference_type: HeapObjectReferenceType,
    ) -> Self {
        Self { reference_type, handle: MaybeHandle::from_handle_2(object) }
    }

    #[inline]
    pub unsafe fn weak(object: Handle<Object>) -> Self {
        Self::with_object_and_reference_type(object, HeapObjectReferenceType::WEAK)
    }

    #[inline]
    pub unsafe fn weak_tagged(object: TaggedObject, isolate: Ptr<Isolate>) -> Self {
        Self::with_object_tagged_with_reference_type(object, HeapObjectReferenceType::WEAK, isolate)
    }

    #[inline]
    pub unsafe fn deref(self) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        if matches!(self.reference_type, HeapObjectReferenceType::WEAK) {
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object_weak(make_weak_heap_object_reference(cast::<HeapObjectReference, Object, _, _>(self.handle.to_handle_checked_2().deref_object())))
        } else {
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_object(
                self.handle.to_handle_checked_2().deref_object(),
            )
        }
    }

    #[inline]
    pub unsafe fn object(self) -> Handle<Object> { self.handle.to_handle_checked_2() }
}

#[inline]
pub unsafe fn handle(
    object: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    isolate: Ptr<Isolate>,
) -> MaybeObjectHandle {
    MaybeObjectHandle::with_object_maybe_object(object, isolate)
}

#[inline]
pub unsafe fn handle_local_heap(
    object: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    local_heap: Ptr<LocalHeap>,
) -> MaybeObjectHandle {
    MaybeObjectHandle::with_object_maybe_object_with_local_heap(object, local_heap)
}

#[inline]
pub unsafe fn print_map(os: Ptr<ostream>, handle: MaybeHandle<Map>) -> Ptr<ostream> {
    if handle.is_null() {
        return print_str(os, c"null".p());
    }
    handles::print_map(os, handle.to_handle_checked())
}

#[inline]
pub unsafe fn unchecked_cast_maybe_direct_handle<From: Copy>(
    value: MaybeDirectHandle<From>,
) -> MaybeDirectHandle<TrustedByteArray> {
    MaybeDirectHandle::from_maybe_handle(unchecked_cast::<TrustedByteArray, _>(value.handle))
}

impl MaybeObjectDirectHandle {
    #[inline]
    pub unsafe fn with_object_tagged_maybe_object(
        object: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        isolate: Ptr<Isolate>,
    ) -> Self {
        let mut this = Self { reference_type: HeapObjectReferenceType::WEAK, handle: MaybeDirectHandle::new() };
        let mut heap_object = TaggedHeapObject::new();
        if object.get_heap_object_if_weak_weak(heap_object.p()) {
            this.handle =
                MaybeDirectHandle::<Object>::from_direct_handle_heap_object(direct_handle_tagged(heap_object, isolate));
            this.reference_type = HeapObjectReferenceType::WEAK;
        } else {
            this.handle = MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<Object, _, Handle<Object>>(
                cast::<Object, MaybeObject, _, TaggedObject>(object),
                isolate,
            ));
            this.reference_type = HeapObjectReferenceType::STRONG;
        }
        this
    }

    #[inline]
    pub unsafe fn with_object_tagged_code_wrapper(
        object: TaggedWeak<Weak<CodeWrapper>>,
        isolate: Ptr<Isolate>,
    ) -> Self {
        let mut this = Self { reference_type: HeapObjectReferenceType::WEAK, handle: MaybeDirectHandle::new() };
        // DCHECK(!object.IsCleared());
        this.handle = MaybeDirectHandle::<Object>::from_direct_handle_code_wrapper(direct_handle_tagged(
            make_strong(object),
            isolate,
        ));
        this.reference_type = HeapObjectReferenceType::WEAK;
        this
    }

    #[inline]
    pub unsafe fn with_object_tagged_object_2(
        object: TaggedObject,
        reference_type: HeapObjectReferenceType,
        isolate: Ptr<Isolate>,
    ) -> Self {
        Self { reference_type, handle: MaybeDirectHandle::with_object::<_, Handle<Object>>(object, isolate) }
    }

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn from_maybe_object_handle(object: MaybeObjectHandle) -> Self {
        Self { reference_type: object.reference_type, handle: MaybeDirectHandle::from_maybe_handle(object.handle) }
    }

    #[inline]
    pub unsafe fn weak_tagged(object: TaggedObject, isolate: Ptr<Isolate>) -> Self {
        Self::with_object_tagged_object_2(object, HeapObjectReferenceType::WEAK, isolate)
    }

    #[inline]
    pub unsafe fn is_identical_to(self, other: Ptr<Self>) -> bool {
        let mut this_handle = DirectHandle::<Object, Handle<Object>>::new();
        let mut other_handle = DirectHandle::<Object, Handle<Object>>::new();
        self.reference_type == other.reference_type
            && self.handle.to_handle_direct_handle_ptr(this_handle.p())
                == other.handle.to_handle_direct_handle_ptr(other_handle.p())
            && this_handle.is_identical_to_direct_handle(other_handle)
    }

    #[inline]
    pub unsafe fn deref(self) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        if matches!(self.reference_type, HeapObjectReferenceType::WEAK) {
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object_weak(make_weak_heap_object_reference(cast::<HeapObjectReference, Object, _, _>(self.handle.to_handle_checked_2().deref_object())))
        } else {
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_object(
                self.handle.to_handle_checked_2().deref_object(),
            )
        }
    }
}

#[inline(always)]
pub unsafe fn indirect_handle(maybe_handle: MaybeDirectHandle<String>, isolate: Ptr<Isolate>) -> MaybeHandle<String> {
    maybe_handle.handle
}
