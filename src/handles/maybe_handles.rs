// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/maybe-handles-inl.h, src/handles/maybe-handles.h

use crate::include::v8_local_handle;
use crate::include::v8_maybe::NullMaybeType;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::src::base::address_region;
use crate::src::base::logging::check;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleHeapNumber, DirectHandleNullJSPrototype, Handle, HandleBase, New_3, UncheckedCast,
    direct_handle_tagged, print_code,
};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::CodeWrapper;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedByteArray};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBufferView, JSDataViewOrRabGsabDataView, JSTypedArray};
use crate::src::objects::js_function::{JSFunction, JSWrappedFunction};
use crate::src::objects::js_objects::{JSIteratorResult, JSObject, JSReceiver};
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::js_temporal_objects::JSTemporalZonedDateTime;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Null;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::shared_function_info::{
    InterpreterData, UncompiledData, UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseData,
    UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, SeqTwoByteString, String};
use crate::src::objects::struct_::{AccessorPair, ForInEnumeratorHolder};
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedHeapObjectReference, TaggedMaybeObject, TaggedObject, TaggedWeak, Weak,
    make_strong, make_weak_heap_object_reference,
};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{
    Union, UnionHeapNumberBigInt, UnionHeapNumberBigInt_4, UnionHeapObject, UnionHeapObjectWeakHeapObject,
};
use crate::src::wasm::wasm_objects::{
    WasmCapiFunctionData, WasmCustomMap, WasmExportedFunctionData, WasmFuncRef, WasmResumeData,
};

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
    pub _of: std::marker::PhantomData<T>,
}

pub type MaybeHandleByteArray = MaybeHandle<Union<ByteArray, FixedArray>>;

pub type MaybeHandleBytecodeArray = MaybeHandle<Union<BytecodeArray, InterpreterData>>;

pub type MaybeHandleJSPrototype = MaybeHandle<Union<JSReceiver, Null>>;

pub type MaybeHandleJSTemporalZonedDateTime = MaybeHandle<Union<JSTemporalZonedDateTime, Null>>;

pub type MaybeHandleSmi = MaybeHandle<Union<Smi, Cell>>;

pub type MaybeHandleNumber = MaybeHandle<Union<Smi, HeapNumber>>;

pub type MaybeHandleUncompiledDataWithPreparseDataAndJob =
    MaybeHandle<Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>>;

impl<T: Copy> MaybeHandle<T> {
    #[inline(always)]
    pub unsafe fn new() -> Self {
        Self { base: HandleBase::new(std::ptr::null_mut::<usize>()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type(p1: NullMaybeType) -> Self { Self::new() }

    #[inline(always)]
    pub unsafe fn from_null_maybe_handle_type(p1: NullMaybeHandleType) -> Self { Self::new() }

    /// Constructor for handling automatic up casting from Handle.
    /// Ex. Handle<JSArray> can be passed when MaybeHandle<Object> is expected.
    #[inline(always)]
    pub unsafe fn from_handle<S: Copy>(handle: Handle<S>) -> Self {
        Self { base: handle.base, _of: std::marker::PhantomData }
    }

    /// Constructor for handling automatic up casting.
    /// Ex. MaybeHandle<JSArray> can be passed when MaybeHandle<Object> is
    /// expected.
    #[inline(always)]
    pub unsafe fn from_maybe_handle<S: Copy>(maybe_handle: MaybeHandle<S>) -> Self {
        Self { base: maybe_handle.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn check(self) {
        check!(!self.base.is_null(), c"!is_null()");
    }

    #[inline(always)]
    pub unsafe fn to_handle_checked(self) -> Handle<T> {
        self.check();
        Handle::with_location(self.base.location)
    }

    /// Convert to a Handle with a type that can be upcasted to.
    #[inline(always)]
    pub unsafe fn to_handle(self, out: *mut Handle<T>) -> bool {
        if self.base.is_null() {
            *out = Handle::<T>::null();
            false
        } else {
            *out = Handle::<T>::with_location(self.base.location);
            true
        }
    }

    #[inline(always)]
    pub unsafe fn to_handle_2<S: Copy>(self, out: *mut Handle<S>) -> bool {
        if self.base.is_null() {
            *out = Handle::<S>::from_handle::<T>(Handle::<T>::null());
            false
        } else {
            *out = Handle::<S>::from_handle::<T>(Handle::<T>::with_location(self.base.location));
            true
        }
    }

    /// Adapter methods to make error handling macros like
    /// ASSIGN_RETURN_ON_EXCEPTION work with MaybeHandles.
    #[inline(always)]
    pub unsafe fn to(self, out: *mut Handle<T>) -> bool { self.to_handle(out) }

    #[inline(always)]
    pub unsafe fn to_object(self, out: *mut Handle<Object>) -> bool { self.to_handle_2::<Object>(out) }

    #[inline(always)]
    pub unsafe fn to_direct_handle(self, out: *mut DirectHandle<T>) -> bool { self.to_handle_direct_handle(out) }

    #[inline(always)]
    pub unsafe fn to_direct_handle_2<S: Copy>(self, out: *mut DirectHandle<S>) -> bool
    where
        DirectHandle<S>: v8_local_handle::New<DirectHandle<T>, T>,
    {
        self.to_handle_direct_handle_2::<S>(out)
    }

    /// Location equality.
    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.base.address() == other.base.address() }

    #[inline(always)]
    pub unsafe fn with_location(location: *mut usize) -> Self {
        Self { base: HandleBase::new(location), _of: std::marker::PhantomData }
    }

    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn with_object<U: Copy>(object: U, isolate: *mut Isolate) -> Self
    where
        Handle<T>: address_region::New<U, *mut Isolate>,
    {
        Self::from_handle::<T>(handles::handle::<U, T>(object, isolate))
    }

    #[inline(always)]
    pub unsafe fn to_handle_direct_handle(self, out: *mut DirectHandle<T>) -> bool {
        if self.base.location.is_null() {
            *out = DirectHandle::<T>::null();
            false
        } else {
            *out = DirectHandle::<T>::from_handle(Handle::<T>::with_location(self.base.location));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn to_handle_direct_handle_2<S: Copy>(self, out: *mut DirectHandle<S>) -> bool
    where
        DirectHandle<S>: v8_local_handle::New<DirectHandle<T>, T>,
    {
        if self.base.location.is_null() {
            *out = <DirectHandle<S> as v8_local_handle::New<DirectHandle<T>, T>>::new(DirectHandle::<T>::null());
            false
        } else {
            *out = <DirectHandle<S> as v8_local_handle::New<DirectHandle<T>, T>>::new(DirectHandle::<T>::from_handle(
                Handle::<T>::with_location(self.base.location),
            ));
            true
        }
    }
}

impl MaybeHandle<Object> {
    #[inline(always)]
    pub unsafe fn assert(self) {}

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.base.is_null() }
}

impl MaybeHandle<JSObject> {
    #[inline(always)]
    pub unsafe fn to_js_receiver(self, out: *mut Handle<JSReceiver>) -> bool { self.to_handle_2::<JSReceiver>(out) }
}

impl<S: Copy, T: Copy> v8_local_handle::New<Handle<S>, S> for MaybeHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle<S>) -> Self { MaybeHandle::<T>::from_handle::<S>(handle) }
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
    pub unsafe fn new() -> Self {
        Self { reference_type: HeapObjectReferenceType::STRONG, handle: MaybeHandle::<Object>::new() }
    }

    #[inline]
    pub unsafe fn is_null(self) -> bool { self.handle.base.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle<T> {
    pub handle: MaybeHandle<T>,
    pub _of: std::marker::PhantomData<T>,
}

pub type MaybeDirectHandleByteArray = MaybeDirectHandle<Union<ByteArray, FixedArray>>;

pub type MaybeDirectHandleJSPrototype = MaybeDirectHandle<Union<JSReceiver, Null>>;

pub type MaybeDirectHandleJSTemporalZonedDateTime = MaybeDirectHandle<Union<JSTemporalZonedDateTime, Null>>;

pub type MaybeDirectHandleSmi = MaybeDirectHandle<Union<Smi, Cell>>;

pub type MaybeDirectHandleNumber = MaybeDirectHandle<Union<Smi, HeapNumber>>;

impl<T: Copy> MaybeDirectHandle<T> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle: MaybeHandle::<T>::new(), _of: std::marker::PhantomData } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type(p1: NullMaybeType) -> Self {
        Self { handle: MaybeHandle::<T>::new(), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_null_maybe_handle_type(p1: NullMaybeHandleType) -> Self {
        Self { handle: MaybeHandle::<T>::new(), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object<U: Copy>(object: U, isolate: *mut Isolate) -> Self
    where
        Handle<T>: address_region::New<U, *mut Isolate>,
    {
        Self { handle: MaybeHandle::<T>::with_object::<U>(object, isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle(handle: DirectHandle<T>) -> Self {
        Self { handle: MaybeHandle::<T>::from_handle::<T>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_typed_array(handle: DirectHandle<JSTypedArray>) -> Self {
        Self { handle: MaybeHandle::<T>::from_handle::<JSTypedArray>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_object(handle: DirectHandle<JSObject>) -> Self {
        Self { handle: MaybeHandle::<T>::from_handle::<JSObject>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_string(handle: DirectHandle<String>) -> Self {
        Self { handle: MaybeHandle::<T>::from_handle::<String>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_seq_one_byte_string(handle: DirectHandle<SeqOneByteString>) -> Self {
        Self { handle: MaybeHandle::<T>::from_handle::<SeqOneByteString>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_seq_two_byte_string(handle: DirectHandle<SeqTwoByteString>) -> Self {
        Self { handle: MaybeHandle::<T>::from_handle::<SeqTwoByteString>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_smi(handle: DirectHandle<Smi>) -> Self {
        Self { handle: MaybeHandle::<T>::from_handle::<Smi>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_number(handle: DirectHandleHeapNumber) -> Self {
        Self {
            handle: MaybeHandle::<T>::from_handle::<Union<Smi, HeapNumber>>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle<S: Copy>(handle: Handle<S>) -> Self {
        Self { handle: MaybeHandle::<T>::from_handle::<S>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_maybe_direct_handle<S: Copy>(handle: MaybeDirectHandle<S>) -> Self {
        Self { handle: MaybeHandle::<T>::from_maybe_handle::<S>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_maybe_handle(handle: MaybeHandle<T>) -> Self { Self { handle, _of: std::marker::PhantomData } }

    #[inline(always)]
    pub unsafe fn from_maybe_handle_2<S: Copy>(handle: MaybeHandle<S>) -> Self {
        Self { handle: MaybeHandle::<T>::from_maybe_handle::<S>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn to_handle_checked(self) -> DirectHandle<T> {
        DirectHandle::<T>::from_handle(self.handle.to_handle_checked())
    }

    #[inline(always)]
    pub unsafe fn to_handle(self, out: *mut DirectHandle<T>) -> bool { self.handle.to_handle_direct_handle(out) }

    #[inline(always)]
    pub unsafe fn to_handle_2<S: Copy>(self, out: *mut DirectHandle<S>) -> bool
    where
        DirectHandle<S>: v8_local_handle::New<DirectHandle<T>, T>,
    {
        self.handle.to_handle_direct_handle_2::<S>(out)
    }

    /// Adapter methods to make error handling macros like
    /// ASSIGN_RETURN_ON_EXCEPTION work with MaybeDirectHandles.
    #[inline(always)]
    pub unsafe fn to(self, out: *mut DirectHandle<T>) -> bool { self.to_handle(out) }

    #[inline(always)]
    pub unsafe fn to_object(self, out: *mut DirectHandle<Object>) -> bool
    where
        DirectHandle<Object>: v8_local_handle::New<DirectHandle<T>, T>,
    {
        self.to_handle_2::<Object>(out)
    }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.is_null() }

    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle.base.is_null() }
}

impl MaybeDirectHandle<FixedArrayBase> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_fixed_array(handle: DirectHandle<FixedArray>) -> Self {
        Self {
            handle: MaybeHandle::<FixedArrayBase>::from_handle::<FixedArray>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl MaybeDirectHandle<HeapObject> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_for_in_enumerator_holder(handle: DirectHandle<ForInEnumeratorHolder>) -> Self {
        Self {
            handle: MaybeHandle::<HeapObject>::from_handle::<ForInEnumeratorHolder>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_function_template_info(handle: DirectHandle<FunctionTemplateInfo>) -> Self {
        Self {
            handle: MaybeHandle::<HeapObject>::from_handle::<FunctionTemplateInfo>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_map(handle: DirectHandle<Map>) -> Self {
        Self { handle: MaybeHandle::<HeapObject>::from_handle::<Map>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_capi_function_data(handle: DirectHandle<WasmCapiFunctionData>) -> Self {
        Self {
            handle: MaybeHandle::<HeapObject>::from_handle::<WasmCapiFunctionData>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_exported_function_data(
        handle: DirectHandle<WasmExportedFunctionData>,
    ) -> Self {
        Self {
            handle: MaybeHandle::<HeapObject>::from_handle::<WasmExportedFunctionData>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_resume_data(handle: DirectHandle<WasmResumeData>) -> Self {
        Self {
            handle: MaybeHandle::<HeapObject>::from_handle::<WasmResumeData>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl MaybeDirectHandle<JSArrayBufferView> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_data_view_or_rab_gsab_data_view(
        handle: DirectHandle<JSDataViewOrRabGsabDataView>,
    ) -> Self {
        Self {
            handle: MaybeHandle::<JSArrayBufferView>::from_handle::<JSDataViewOrRabGsabDataView>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl MaybeDirectHandle<JSReceiver> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_iterator_result(handle: DirectHandle<JSIteratorResult>) -> Self {
        Self {
            handle: MaybeHandle::<JSReceiver>::from_handle::<JSIteratorResult>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn to_js_any(self, out: *mut DirectHandle<UnionHeapNumberBigInt>) -> bool {
        self.to_handle_2::<UnionHeapNumberBigInt>(out)
    }
}

impl MaybeDirectHandle<Name> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_internalized_string(handle: DirectHandle<InternalizedString>) -> Self {
        Self {
            handle: MaybeHandle::<Name>::from_handle::<InternalizedString>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_symbol(handle: DirectHandle<Symbol>) -> Self {
        Self { handle: MaybeHandle::<Name>::from_handle::<Symbol>(handle.handle), _of: std::marker::PhantomData }
    }
}

impl MaybeDirectHandle<Object> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_accessor_pair(handle: DirectHandle<AccessorPair>) -> Self {
        Self {
            handle: MaybeHandle::<Object>::from_handle::<AccessorPair>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_code_wrapper(handle: DirectHandle<CodeWrapper>) -> Self {
        Self { handle: MaybeHandle::<Object>::from_handle::<CodeWrapper>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_heap_object(handle: DirectHandle<HeapObject>) -> Self {
        Self { handle: MaybeHandle::<Object>::from_handle::<HeapObject>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_array(handle: DirectHandle<JSArray>) -> Self {
        Self { handle: MaybeHandle::<Object>::from_handle::<JSArray>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_function(handle: DirectHandle<JSFunction>) -> Self {
        Self { handle: MaybeHandle::<Object>::from_handle::<JSFunction>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_receiver(handle: DirectHandle<JSReceiver>) -> Self {
        Self { handle: MaybeHandle::<Object>::from_handle::<JSReceiver>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_regexp(handle: DirectHandle<JSRegExp>) -> Self {
        Self { handle: MaybeHandle::<Object>::from_handle::<JSRegExp>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_wrapped_function(handle: DirectHandle<JSWrappedFunction>) -> Self {
        Self {
            handle: MaybeHandle::<Object>::from_handle::<JSWrappedFunction>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_name(handle: DirectHandle<Name>) -> Self {
        Self { handle: MaybeHandle::<Object>::from_handle::<Name>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_regexp_match_info(handle: DirectHandle<RegExpMatchInfo>) -> Self {
        Self {
            handle: MaybeHandle::<Object>::from_handle::<RegExpMatchInfo>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_prototype(handle: DirectHandleNullJSPrototype) -> Self {
        Self {
            handle: MaybeHandle::<Object>::from_handle::<Union<JSReceiver, Null>>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_any(handle: DirectHandle<UnionHeapNumberBigInt>) -> Self {
        Self {
            handle: MaybeHandle::<Object>::from_handle::<UnionHeapNumberBigInt>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_custom_map(handle: DirectHandle<WasmCustomMap>) -> Self {
        Self {
            handle: MaybeHandle::<Object>::from_handle::<WasmCustomMap>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_func_ref(handle: DirectHandle<WasmFuncRef>) -> Self {
        Self { handle: MaybeHandle::<Object>::from_handle::<WasmFuncRef>(handle.handle), _of: std::marker::PhantomData }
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
        Self {
            handle: MaybeHandle::<UncompiledData>::from_handle::<UncompiledDataWithoutPreparseData>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl MaybeDirectHandle<UnionHeapNumberBigInt_4> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_bigint(handle: DirectHandle<BigInt>) -> Self {
        Self {
            handle: MaybeHandle::<UnionHeapNumberBigInt_4>::from_handle::<BigInt>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

pub trait New<T>: Sized {
    unsafe fn new(p1: T) -> Self;
}

impl<T: Copy> New<NullMaybeType> for MaybeDirectHandle<T> {
    #[inline(always)]
    unsafe fn new(p1: NullMaybeType) -> Self { MaybeDirectHandle::<T>::from_null_maybe_type(p1) }
}

impl<T: Copy> v8_local_handle::New<DirectHandle<T>, T> for MaybeDirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<T>) -> Self { MaybeDirectHandle::<T>::from_direct_handle(handle) }
}

impl New_3 for MaybeDirectHandle<Name> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<InternalizedString>) -> Self {
        MaybeDirectHandle::<Name>::from_direct_handle_internalized_string(handle)
    }
}

impl<S: Copy, T: Copy> v8_local_handle::New<Handle<S>, S> for MaybeDirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle<S>) -> Self { MaybeDirectHandle::<T>::from_handle::<S>(handle) }
}

impl<T: Copy> v8_local_handle::New<MaybeHandle<T>, T> for MaybeDirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: MaybeHandle<T>) -> Self { MaybeDirectHandle::<T>::from_maybe_handle(handle) }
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
        Self { reference_type: HeapObjectReferenceType::STRONG, handle: MaybeDirectHandle::<Object>::new() }
    }

    #[inline]
    pub unsafe fn with_object(object: DirectHandle<Object>) -> Self {
        Self {
            reference_type: HeapObjectReferenceType::STRONG,
            handle: MaybeDirectHandle::<Object>::from_direct_handle(object),
        }
    }

    #[inline]
    pub unsafe fn weak(object: DirectHandle<Object>) -> Self {
        Self::with_object_and_reference_type(object, HeapObjectReferenceType::WEAK)
    }

    #[inline]
    pub unsafe fn object(self) -> DirectHandle<Object> { self.handle.to_handle_checked() }

    #[inline]
    pub unsafe fn is_null(self) -> bool { self.handle.is_null() }

    #[inline]
    pub unsafe fn reference_type(self) -> HeapObjectReferenceType { self.reference_type }

    #[inline]
    pub unsafe fn with_object_and_reference_type(
        object: DirectHandle<Object>,
        reference_type: HeapObjectReferenceType,
    ) -> Self {
        Self { reference_type, handle: MaybeDirectHandle::<Object>::from_direct_handle(object) }
    }
}

#[inline]
pub unsafe fn unchecked_cast<From: Copy, To: Copy>(value: MaybeHandle<From>) -> MaybeHandle<To> {
    MaybeHandle::<To>::with_location(value.base.location())
}

impl<To: Copy, From: Copy> UncheckedCast<MaybeHandle<To>, To, From> for MaybeHandle<From> {
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> MaybeHandle<To> { unchecked_cast::<From, To>(value) }
}

impl MaybeObjectHandle {
    #[inline]
    pub unsafe fn with_object_maybe_object(object: TaggedMaybeObject, isolate: *mut Isolate) -> Self {
        let mut this = Self { reference_type: HeapObjectReferenceType::WEAK, handle: MaybeHandle::<Object>::new() };
        let mut heap_object = TaggedHeapObject::new();
        if object.base.get_heap_object_if_weak(&raw mut heap_object) {
            this.handle = MaybeHandle::<Object>::from_handle::<HeapObject>(handles::handle::<
                TaggedHeapObject,
                HeapObject,
            >(heap_object, isolate));
            this.reference_type = HeapObjectReferenceType::WEAK;
        } else {
            this.handle = MaybeHandle::<Object>::from_handle::<Object>(handles::handle::<TaggedObject, Object>(
                cast::<TaggedMaybeObject, TaggedObject, Object, UnionHeapObject>(object),
                isolate,
            ));
            this.reference_type = HeapObjectReferenceType::STRONG;
        }
        this
    }

    #[inline]
    pub unsafe fn with_object_maybe_object_with_local_heap(
        object: TaggedMaybeObject,
        local_heap: *mut LocalHeap,
    ) -> Self {
        let mut this = Self { reference_type: HeapObjectReferenceType::WEAK, handle: MaybeHandle::<Object>::new() };
        let mut heap_object = TaggedHeapObject::new();
        if object.base.get_heap_object_if_weak(&raw mut heap_object) {
            this.handle = MaybeHandle::<Object>::from_handle::<HeapObject>(handles::handle_local_heap::<
                TaggedHeapObject,
                HeapObject,
            >(heap_object, local_heap));
            this.reference_type = HeapObjectReferenceType::WEAK;
        } else {
            this.handle =
                MaybeHandle::<Object>::from_handle::<Object>(handles::handle_local_heap::<TaggedObject, Object>(
                    cast::<TaggedMaybeObject, TaggedObject, Object, UnionHeapObject>(object),
                    local_heap,
                ));
            this.reference_type = HeapObjectReferenceType::STRONG;
        }
        this
    }

    #[inline]
    pub unsafe fn with_object(object: Handle<Object>) -> Self {
        Self {
            reference_type: HeapObjectReferenceType::STRONG,
            handle: MaybeHandle::<Object>::from_handle::<Object>(object),
        }
    }

    #[inline]
    pub unsafe fn with_object_tagged(object: TaggedObject, isolate: *mut Isolate) -> Self {
        Self {
            reference_type: HeapObjectReferenceType::STRONG,
            handle: MaybeHandle::<Object>::with_object::<TaggedObject>(object, isolate),
        }
    }

    #[inline]
    pub unsafe fn with_object_tagged_with_reference_type(
        object: TaggedObject,
        reference_type: HeapObjectReferenceType,
        isolate: *mut Isolate,
    ) -> Self {
        Self {
            reference_type,
            handle: MaybeHandle::<Object>::from_handle::<Object>(handles::handle::<TaggedObject, Object>(
                object, isolate,
            )),
        }
    }

    #[inline]
    pub unsafe fn with_object_and_reference_type(
        object: Handle<Object>,
        reference_type: HeapObjectReferenceType,
    ) -> Self {
        Self { reference_type, handle: MaybeHandle::<Object>::from_handle::<Object>(object) }
    }

    #[inline]
    pub unsafe fn weak(object: Handle<Object>) -> Self {
        Self::with_object_and_reference_type(object, HeapObjectReferenceType::WEAK)
    }

    #[inline]
    pub unsafe fn weak_tagged(object: TaggedObject, isolate: *mut Isolate) -> Self {
        Self::with_object_tagged_with_reference_type(object, HeapObjectReferenceType::WEAK, isolate)
    }

    #[inline]
    pub unsafe fn deref(self) -> TaggedMaybeObject {
        if matches!(self.reference_type, HeapObjectReferenceType::WEAK) {
            TaggedMaybeObject::from_tagged_heap_object_weak(make_weak_heap_object_reference(cast::<
                TaggedObject,
                TaggedHeapObjectReference,
                UnionHeapObjectWeakHeapObject,
                Object,
            >(
                self.handle.to_handle_checked().deref_object(),
            )))
        } else {
            TaggedMaybeObject::from_tagged_object(self.handle.to_handle_checked().deref_object())
        }
    }

    #[inline]
    pub unsafe fn object(self) -> Handle<Object> { self.handle.to_handle_checked() }
}

#[inline]
pub unsafe fn handle(object: TaggedMaybeObject, isolate: *mut Isolate) -> MaybeObjectHandle {
    MaybeObjectHandle::with_object_maybe_object(object, isolate)
}

#[inline]
pub unsafe fn handle_local_heap(object: TaggedMaybeObject, local_heap: *mut LocalHeap) -> MaybeObjectHandle {
    MaybeObjectHandle::with_object_maybe_object_with_local_heap(object, local_heap)
}

#[inline]
pub unsafe fn print_map(os: *mut basic_ostream, handle: MaybeHandle<Map>) -> *mut basic_ostream {
    if handle.base.is_null() {
        return print_str(os, c"null".as_ptr());
    }
    print_code::<Map>(os, handle.to_handle_checked())
}

#[inline]
pub unsafe fn unchecked_cast_maybe_direct_handle<From: Copy>(
    value: MaybeDirectHandle<From>,
) -> MaybeDirectHandle<TrustedByteArray> {
    MaybeDirectHandle::<TrustedByteArray>::from_maybe_handle(unchecked_cast::<From, TrustedByteArray>(value.handle))
}

impl MaybeObjectDirectHandle {
    #[inline]
    pub unsafe fn with_object_tagged_maybe_object(object: TaggedMaybeObject, isolate: *mut Isolate) -> Self {
        let mut this =
            Self { reference_type: HeapObjectReferenceType::WEAK, handle: MaybeDirectHandle::<Object>::new() };
        let mut heap_object = TaggedHeapObject::new();
        if object.base.get_heap_object_if_weak(&raw mut heap_object) {
            this.handle =
                MaybeDirectHandle::<Object>::from_direct_handle_heap_object(direct_handle_tagged::<
                    TaggedHeapObject,
                    HeapObject,
                >(heap_object, isolate));
            this.reference_type = HeapObjectReferenceType::WEAK;
        } else {
            this.handle =
                MaybeDirectHandle::<Object>::from_direct_handle(direct_handle_tagged::<TaggedObject, Object>(
                    cast::<TaggedMaybeObject, TaggedObject, Object, UnionHeapObject>(object),
                    isolate,
                ));
            this.reference_type = HeapObjectReferenceType::STRONG;
        }
        this
    }

    #[inline]
    pub unsafe fn with_object_tagged_code_wrapper(
        object: TaggedWeak<Weak<CodeWrapper>>,
        isolate: *mut Isolate,
    ) -> Self {
        let mut this =
            Self { reference_type: HeapObjectReferenceType::WEAK, handle: MaybeDirectHandle::<Object>::new() };
        this.handle = MaybeDirectHandle::<Object>::from_direct_handle_code_wrapper(direct_handle_tagged::<
            Tagged<CodeWrapper>,
            CodeWrapper,
        >(
            make_strong::<CodeWrapper>(object),
            isolate,
        ));
        this.reference_type = HeapObjectReferenceType::WEAK;
        this
    }

    #[inline]
    pub unsafe fn with_object_tagged_object_2(
        object: TaggedObject,
        reference_type: HeapObjectReferenceType,
        isolate: *mut Isolate,
    ) -> Self {
        Self { reference_type, handle: MaybeDirectHandle::<Object>::with_object::<TaggedObject>(object, isolate) }
    }

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn from_maybe_object_handle(object: MaybeObjectHandle) -> Self {
        Self {
            reference_type: object.reference_type,
            handle: MaybeDirectHandle::<Object>::from_maybe_handle(object.handle),
        }
    }

    #[inline]
    pub unsafe fn weak_tagged(object: TaggedObject, isolate: *mut Isolate) -> Self {
        Self::with_object_tagged_object_2(object, HeapObjectReferenceType::WEAK, isolate)
    }

    #[inline]
    pub unsafe fn is_identical_to(self, other: *const Self) -> bool {
        let mut this_handle = DirectHandle::<Object>::new();
        let mut other_handle = DirectHandle::<Object>::new();
        self.reference_type == (*other).reference_type
            && self.handle.to_handle(&raw mut this_handle) == (*other).handle.to_handle(&raw mut other_handle)
            && this_handle.is_identical_to_direct_handle::<Object>(other_handle)
    }

    #[inline]
    pub unsafe fn deref(self) -> TaggedMaybeObject {
        if matches!(self.reference_type, HeapObjectReferenceType::WEAK) {
            TaggedMaybeObject::from_tagged_heap_object_weak(make_weak_heap_object_reference(cast::<
                TaggedObject,
                TaggedHeapObjectReference,
                UnionHeapObjectWeakHeapObject,
                Object,
            >(
                self.handle.to_handle_checked().deref_object(),
            )))
        } else {
            TaggedMaybeObject::from_tagged_object(self.handle.to_handle_checked().deref_object())
        }
    }
}

#[inline(always)]
pub unsafe fn indirect_handle(maybe_handle: MaybeDirectHandle<String>, isolate: *mut Isolate) -> MaybeHandle<String> {
    maybe_handle.handle
}
