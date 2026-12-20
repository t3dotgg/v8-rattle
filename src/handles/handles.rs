// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles-inl.h, src/handles/handles.cc, src/handles/handles.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_handle_base::{StackAllocated_0, StackAllocated_0_no_checking_tag};
use crate::include::v8_internal::{HandleScopeData, WrappedIterator};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__split_buffer::{__Cr___split_buffer_03b59, __split_buffer__ConstructTransaction};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_6a31, vector_DirectHandleUnchecked_JSPromise, vector__ConstructTransaction, vector_e381,
};
use crate::src::api::api::Utils;
use crate::src::base::hashing::hash;
use crate::src::base::small_vector::{
    SmallVector_DirectHandleUnchecked_Map_4, SmallVector_DirectHandleUnchecked_Object_8, base_SmallVector_fb147,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handle_scope_implementer::{HandleScopeImplementer, kHandleBlockSize};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessCheckInfo, InterceptorInfo};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Is_4178, Is_5ed9, Is_674a, Is_839f, Is_JSArrayBuffer_064c, Is_Tagged_SourceTextModule, Is_fbff,
    internal_Is_T_202_0c9a1, internal_Is_T_202_4531b, internal_Is_T_202_bf60f, internal_Is_T_202_c758d,
    internal_Is_T_202_cc3fb, internal_Is_T_202_da579, internal_Is_T_202_fcde9,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedIntegerArrayBase, TrustedByteArray};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::RegExpData;
use crate::src::objects::js_temporal_objects::JSTemporalZonedDateTime;
use crate::src::objects::map::Map;
use crate::src::objects::module::{
    Module, Module_InState_Module_1_2, Module_InState_SourceTextModule_1_2_3_5_6_7, internal_Module_InState_25c13,
};
use crate::src::objects::objects::{Brief, Object};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::promise::PromiseReaction;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{
    InterpreterData, SharedFunctionInfo, UncompiledDataWithPreparseData, UncompiledDataWithPreparseDataAndJob,
    UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{
    ReadOnly, Tagged_HeapObject, Tagged_Object, Tagged_ReadOnly_Undefined, Tagged_Smi, internal_Tagged_351e1,
    internal_Tagged_c3d49, internal_Tagged_c7fbf,
};
use crate::src::objects::templates::{FunctionTemplateInfo, ObjectTemplateInfo};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{
    JSAny, Union_Code_BytecodeArray_Undefined, Union_Map_PropertyCell_1f90, internal_Union_e13b5,
};
use crate::src::utils::detachable_vector::{DetachableVector, DetachableVectorBase};
use crate::src::wasm::wasm_objects::{WasmImportData, WasmTrustedInstanceData};

impl HandleBase {
    #[inline(always)]
    pub unsafe fn new_usize_Isolate_ptr(object: usize, isolate: *mut Isolate) -> Self {
        Self { location_: HandleScope::CreateHandle(isolate, object) }
    }

    #[inline(always)]
    pub unsafe fn new_usize_LocalIsolate_ptr(object: usize, isolate: *mut LocalIsolate) -> Self {
        Self { location_: LocalHandleScope::GetHandle(LocalIsolate::heap(isolate), object) }
    }

    #[inline(always)]
    pub unsafe fn new_usize_LocalHeap_ptr(object: usize, local_heap: *mut LocalHeap) -> Self {
        Self { location_: LocalHandleScope::GetHandle(local_heap, object) }
    }

    /// Check if this handle refers to the exact same object as the other handle.
    #[inline(always)]
    pub unsafe fn is_identical_to(self, that: Self) -> bool {
        if self.location_ == that.location_ {
            return true;
        }
        if self.location_.is_null() || that.location_.is_null() {
            return false;
        }
        Tagged_Object::new_usize(*self.location_).base.op_eq::<1>(Tagged_Object::new_usize(*that.location_).base)
    }
}

impl<T: Copy> Handle<T> {
    /// Allocate a new handle for the object.
    /// Allocate a new handle for the object, do not canonicalize.
    #[inline(always)]
    pub unsafe fn New(object: internal_Tagged_c3d49<T, Tagged_HeapObject>, isolate: *mut Isolate) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, object.base.base.ptr()))
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_Isolate_ptr_8d6f3(
        object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        isolate: *mut Isolate,
    ) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_Isolate_ptr_7cd87(
        object: internal_Tagged_351e1<T, Tagged_HeapObject>,
        isolate: *mut Isolate,
    ) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_Isolate_ptr_9baf5(
        object: internal_Tagged_351e1<T, Tagged_Object>,
        isolate: *mut Isolate,
    ) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_T_LocalIsolate_ptr(
        object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        isolate: *mut LocalIsolate,
    ) -> Self {
        Self {
            base: HandleBase::new_usize_LocalIsolate_ptr(object.base.base.ptr(), isolate),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn new_T_LocalHeap_ptr(
        object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        local_heap: *mut LocalHeap,
    ) -> Self {
        Self {
            base: HandleBase::new_usize_LocalHeap_ptr(object.base.base.ptr(), local_heap),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn new() -> Self {
        Self { base: HandleBase::new(std::ptr::null_mut::<usize>()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: HandleBase::new(location), _of: std::marker::PhantomData }
    }

    /// Constructor for handling automatic up casting.
    /// Ex. Handle<JSFunction> can be passed when Handle<Object> is expected.
    #[inline(always)]
    pub unsafe fn new_T_172<S: Copy>(handle: Handle<S>) -> Self {
        Self { base: handle.base, _of: std::marker::PhantomData }
    }

    /// Access a member of the T object referenced by this handle.
    ///
    /// This is actually a double dereference -- first it dereferences the Handle
    /// pointing to a Tagged<T>, and then continues through Tagged<T>::operator->.
    /// This means that this is only permitted for Tagged<T> with an operator->,
    /// i.e. for on-heap object T.
    #[inline(always)]
    pub unsafe fn internal_op_arrow_const_e867b(self) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.internal_op_deref_const_a21ff()
    }

    #[inline(always)]
    pub unsafe fn internal_op_arrow_const_98e75(self) -> internal_Tagged_351e1<T, Tagged_HeapObject> {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.internal_op_deref_const_693fd()
    }

    #[inline(always)]
    pub unsafe fn internal_op_deref_const_a21ff(self) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        internal_Tagged_c3d49::<T, Tagged_HeapObject>::internal_new_usize_70aa1(*self.base.location())
    }

    #[inline(always)]
    pub unsafe fn internal_op_deref_const_693fd(self) -> internal_Tagged_351e1<T, Tagged_HeapObject> {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        internal_Tagged_351e1::<T, Tagged_HeapObject>::internal_new_usize_eb8cf(*self.base.location())
    }

    #[inline(always)]
    pub unsafe fn internal_op_deref_const_fd519(self) -> internal_Tagged_351e1<T, Tagged_Object> {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        internal_Tagged_351e1::<T, Tagged_Object>::internal_new_usize_380c7(*self.base.location())
    }

    /// Consider declaring values that contain empty handles as
    /// MaybeHandle to force validation before being used as handles.
    #[inline]
    pub unsafe fn null() -> Self { Self::new() }

    /// Location equality.
    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.base.address() == other.base.address() }

    /// Patches this Handle's value, in-place, with a new value. All indirect
    /// handles with the same location will see this update.
    #[inline]
    pub unsafe fn PatchValue(this: *mut Self, new_value: internal_Tagged_c3d49<T, Tagged_HeapObject>) {
        *(*this).base.location_ = new_value.base.base.ptr();
    }
}

impl Handle<HeapObject> {
    #[inline(always)]
    pub unsafe fn New_Tagged_HeapObject(object: Tagged_HeapObject, isolate: *mut Isolate) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, object.base.ptr()))
    }

    #[inline(always)]
    pub unsafe fn new_Tagged_HeapObject_Isolate_ptr(object: Tagged_HeapObject, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_Tagged_HeapObject_LocalIsolate_ptr(
        object: Tagged_HeapObject,
        isolate: *mut LocalIsolate,
    ) -> Self {
        Self { base: HandleBase::new_usize_LocalIsolate_ptr(object.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_Tagged_HeapObject_LocalHeap_ptr(object: Tagged_HeapObject, local_heap: *mut LocalHeap) -> Self {
        Self { base: HandleBase::new_usize_LocalHeap_ptr(object.base.ptr(), local_heap), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_op_arrow_const_3ce6b(self) -> Tagged_HeapObject {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.internal_op_deref_const_34859()
    }

    #[inline(always)]
    pub unsafe fn internal_op_deref_const_34859(self) -> Tagged_HeapObject {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        Tagged_HeapObject::new_usize(*self.base.location())
    }

    #[inline]
    pub unsafe fn PatchValue_Tagged_HeapObject(this: *mut Self, new_value: Tagged_HeapObject) {
        *(*this).base.location_ = new_value.base.ptr();
    }
}

#[inline]
pub unsafe fn Is_c587(value: Handle<HeapObject>) -> bool { Is_4178(value.internal_op_deref_const_34859()) }

#[inline]
pub unsafe fn Is_AtomRegExpData_TrustedObject(value: Handle<TrustedObject>) -> bool {
    crate::src::objects::casting::Is_AtomRegExpData_TrustedObject(value.internal_op_deref_const_a21ff())
}

#[inline]
pub unsafe fn Is_Code_HeapObject(value: Handle<HeapObject>) -> bool {
    crate::src::objects::casting::Is_Code_HeapObject(value.internal_op_deref_const_34859())
}

#[inline]
pub unsafe fn Is_FixedArray_Object(value: Handle<Object>) -> bool {
    crate::src::objects::casting::Is_FixedArray_Object(value.internal_op_deref_const_2e33d())
}

#[inline]
pub unsafe fn Is_HeapObject_Object(value: Handle<Object>) -> bool {
    crate::src::objects::casting::Is_HeapObject_Object(value.internal_op_deref_const_2e33d())
}

#[inline]
pub unsafe fn Is_JSFunction_HeapObject(value: Handle<HeapObject>) -> bool {
    crate::src::objects::casting::Is_JSFunction_HeapObject(value.internal_op_deref_const_34859())
}

#[inline]
pub unsafe fn Is_JSFunction_JSAny(value: Handle<JSAny>) -> bool {
    crate::src::objects::casting::Is_JSFunction_JSAny(value.internal_op_deref_const_fd519())
}

#[inline]
pub unsafe fn Is_JSReceiver_Object(value: Handle<Object>) -> bool {
    crate::src::objects::casting::Is_JSReceiver_Object(value.internal_op_deref_const_2e33d())
}

#[inline]
pub unsafe fn Is_JSReceiver_JSAny(value: Handle<JSAny>) -> bool {
    internal_Is_T_202_fcde9::<JSAny>(value.internal_op_deref_const_fd519())
}

#[inline]
pub unsafe fn Is_Module_Object(value: Handle<Object>) -> bool {
    crate::src::objects::casting::Is_Module_Object(value.internal_op_deref_const_2e33d())
}

#[inline]
pub unsafe fn Is<const N: i32>(value: Handle<internal_Module_InState_25c13<Module, N>>) -> bool {
    internal_Is_T_202_0c9a1::<N>(value.internal_op_deref_const_a21ff())
}

#[inline]
pub unsafe fn Is_Handle_SourceTextModule<const N: i32, const M: i32, const K: i32>(
    value: Handle<SourceTextModule>,
) -> bool {
    Is_Tagged_SourceTextModule::<N, M, K>(value.internal_op_deref_const_a21ff())
}

#[inline]
pub unsafe fn Is_f7f8(value: Handle<Module_InState_SourceTextModule_1_2_3_5_6_7>) -> bool {
    Is_839f(value.internal_op_deref_const_a21ff())
}

#[inline]
pub unsafe fn Is_51a4(value: Handle<Module>) -> bool { Is_5ed9(value.internal_op_deref_const_a21ff()) }

#[inline]
pub unsafe fn Is_9328(value: Handle<HeapObject>) -> bool { Is_674a(value.internal_op_deref_const_34859()) }

#[inline]
pub unsafe fn Is_RegExpData_TrustedObject(value: Handle<TrustedObject>) -> bool {
    crate::src::objects::casting::Is_RegExpData_TrustedObject(value.internal_op_deref_const_a21ff())
}

#[inline]
pub unsafe fn Is_SharedFunctionInfo_JSAny(value: Handle<JSAny>) -> bool {
    crate::src::objects::casting::Is_SharedFunctionInfo_JSAny(value.internal_op_deref_const_fd519())
}

#[inline]
pub unsafe fn Is_SourceTextModule_Module(value: Handle<Module>) -> bool {
    internal_Is_T_202_4531b::<Module>(value.internal_op_deref_const_a21ff())
}

#[inline]
pub unsafe fn Is_JSAny_Object(value: Handle<Object>) -> bool {
    crate::src::objects::casting::Is_JSAny_Object(value.internal_op_deref_const_2e33d())
}

#[inline]
pub unsafe fn UncheckedCast<From: Copy, To: Copy>(value: Handle<From>) -> Handle<To> {
    Handle::<To>::new_usize_ptr(value.base.location())
}

impl Handle<FieldType> {
    #[inline(always)]
    pub unsafe fn new_Tagged_FieldType(
        object: internal_Tagged_c3d49<FieldType, Tagged_Object>,
        isolate: *mut Isolate,
    ) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_op_deref_const_2c754(self) -> internal_Tagged_c3d49<FieldType, Tagged_Object> {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        internal_Tagged_c3d49::<FieldType, Tagged_Object>::internal_new_usize_4fbfc(*self.base.location())
    }
}

impl Handle<Object> {
    #[inline(always)]
    pub unsafe fn new_Tagged_Object_Isolate_ptr(object: Tagged_Object, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_Tagged_Object_LocalIsolate_ptr(object: Tagged_Object, isolate: *mut LocalIsolate) -> Self {
        Self { base: HandleBase::new_usize_LocalIsolate_ptr(object.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_Tagged_Object_LocalHeap_ptr(object: Tagged_Object, local_heap: *mut LocalHeap) -> Self {
        Self { base: HandleBase::new_usize_LocalHeap_ptr(object.base.ptr(), local_heap), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_op_deref_const_2e33d(self) -> Tagged_Object {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        Tagged_Object::new_usize(*self.base.location())
    }

    #[inline]
    pub unsafe fn PatchValue_Tagged_Object(this: *mut Self, new_value: Tagged_Object) {
        *(*this).base.location_ = new_value.base.ptr();
    }
}

impl<T: Copy> Handle<ReadOnly<T>> {
    #[inline(always)]
    pub unsafe fn internal_new_T_Isolate_ptr_0ed17(
        object: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
        isolate: *mut Isolate,
    ) -> Self {
        Self {
            base: HandleBase::new_usize_Isolate_ptr(object.base.base.base.ptr(), isolate),
            _of: std::marker::PhantomData,
        }
    }
}

impl Handle<Smi> {
    #[inline(always)]
    pub unsafe fn new_Tagged_Smi_Isolate_ptr(object: Tagged_Smi, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_Tagged_Smi_LocalIsolate_ptr(object: Tagged_Smi, isolate: *mut LocalIsolate) -> Self {
        Self { base: HandleBase::new_usize_LocalIsolate_ptr(object.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_op_deref_const_dc0a4(self) -> Tagged_Smi {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        Tagged_Smi::new_usize(*self.base.location())
    }
}

impl Handle<ReadOnly<Undefined>> {
    #[inline(always)]
    pub unsafe fn new_Tagged_ReadOnly_Undefined(object: Tagged_ReadOnly_Undefined, isolate: *mut LocalIsolate) -> Self {
        Self {
            base: HandleBase::new_usize_LocalIsolate_ptr(object.base.base.base.ptr(), isolate),
            _of: std::marker::PhantomData,
        }
    }
}

#[inline(always)]
pub unsafe fn internal_handle_T_Isolate_ptr_72_3c72b<T: Copy>(
    object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    isolate: *mut Isolate,
) -> Handle<T> {
    Handle::<T>::internal_new_T_Isolate_ptr_8d6f3(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_HeapObject(object: Tagged_HeapObject, isolate: *mut Isolate) -> Handle<HeapObject> {
    Handle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_Object(object: Tagged_Object, isolate: *mut Isolate) -> Handle<Object> {
    Handle::<Object>::new_Tagged_Object_Isolate_ptr(object, isolate)
}

#[inline(always)]
pub unsafe fn internal_handle_T_Isolate_ptr_72_9e799<T: Copy>(
    object: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    isolate: *mut Isolate,
) -> Handle<ReadOnly<T>> {
    Handle::<ReadOnly<T>>::internal_new_T_Isolate_ptr_0ed17(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_Smi(object: Tagged_Smi, isolate: *mut Isolate) -> Handle<Smi> {
    Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(object, isolate)
}

#[inline(always)]
pub unsafe fn internal_handle_T_Isolate_ptr_72_f71df<T: Copy, U: Copy>(
    object: internal_Tagged_351e1<internal_Union_e13b5<T, U>, Tagged_HeapObject>,
    isolate: *mut Isolate,
) -> Handle<internal_Union_e13b5<T, U>> {
    Handle::<internal_Union_e13b5<T, U>>::internal_new_T_Isolate_ptr_7cd87(object, isolate)
}

#[inline(always)]
pub unsafe fn internal_handle_T_Isolate_ptr_72_a2e4f<T: Copy>(
    object: internal_Tagged_351e1<T, Tagged_Object>,
    isolate: *mut Isolate,
) -> Handle<T> {
    Handle::<T>::internal_new_T_Isolate_ptr_9baf5(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_T_LocalIsolate_ptr_77<T: Copy>(
    object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    isolate: *mut LocalIsolate,
) -> Handle<T> {
    Handle::<T>::new_T_LocalIsolate_ptr(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_HeapObject_LocalIsolate_ptr(
    object: Tagged_HeapObject,
    isolate: *mut LocalIsolate,
) -> Handle<HeapObject> {
    Handle::<HeapObject>::new_Tagged_HeapObject_LocalIsolate_ptr(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_Object_LocalIsolate_ptr(object: Tagged_Object, isolate: *mut LocalIsolate) -> Handle<Object> {
    Handle::<Object>::new_Tagged_Object_LocalIsolate_ptr(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_ReadOnly_Undefined(
    object: Tagged_ReadOnly_Undefined,
    isolate: *mut LocalIsolate,
) -> Handle<ReadOnly<Undefined>> {
    Handle::<ReadOnly<Undefined>>::new_Tagged_ReadOnly_Undefined(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_Smi_LocalIsolate_ptr(object: Tagged_Smi, isolate: *mut LocalIsolate) -> Handle<Smi> {
    Handle::<Smi>::new_Tagged_Smi_LocalIsolate_ptr(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_LocalHeap_ptr<T: Copy>(
    object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    local_heap: *mut LocalHeap,
) -> Handle<T> {
    Handle::<T>::new_T_LocalHeap_ptr(object, local_heap)
}

#[inline(always)]
pub unsafe fn handle_HeapObject_LocalHeap_ptr(
    object: Tagged_HeapObject,
    local_heap: *mut LocalHeap,
) -> Handle<HeapObject> {
    Handle::<HeapObject>::new_Tagged_HeapObject_LocalHeap_ptr(object, local_heap)
}

#[inline(always)]
pub unsafe fn handle_Object_LocalHeap_ptr(object: Tagged_Object, local_heap: *mut LocalHeap) -> Handle<Object> {
    Handle::<Object>::new_Tagged_Object_LocalHeap_ptr(object, local_heap)
}

#[inline(always)]
pub unsafe fn handle_87<T: Copy>(object: *const T, isolate: *mut Isolate) -> Handle<T> {
    internal_handle_T_Isolate_ptr_72_3c72b::<T>(internal_Tagged_c3d49::<T, Tagged_HeapObject>::new_T(object), isolate)
}

#[inline(always)]
pub unsafe fn handle_T_LocalIsolate_ptr_92<T: Copy>(object: *const T, isolate: *mut LocalIsolate) -> Handle<T> {
    handle_T_LocalIsolate_ptr_77::<T>(internal_Tagged_c3d49::<T, Tagged_HeapObject>::new_T(object), isolate)
}

#[inline]
pub unsafe fn op_shl<T: Copy>(os: *mut ostream, handle: Handle<T>) -> *mut ostream {
    crate::src::objects::objects::op_shl(os, &Brief::new::<1>(handle.internal_op_deref_const_a21ff().base.base))
}

#[inline]
pub unsafe fn op_shl_HeapObject(os: *mut ostream, handle: Handle<HeapObject>) -> *mut ostream {
    crate::src::objects::objects::op_shl(os, &Brief::new::<1>(handle.internal_op_deref_const_34859().base))
}

#[inline]
pub unsafe fn op_shl_Object(os: *mut ostream, handle: Handle<Object>) -> *mut ostream {
    crate::src::objects::objects::op_shl(os, &Brief::new::<1>(handle.internal_op_deref_const_2e33d().base))
}

#[inline]
pub unsafe fn op_shl_882c(os: *mut ostream, handle: Handle<Union_Map_PropertyCell_1f90>) -> *mut ostream {
    crate::src::objects::objects::op_shl(os, &Brief::new::<1>(handle.internal_op_deref_const_693fd().base.base))
}

#[inline]
pub unsafe fn Is_AccessorPair_Object(value: DirectHandle<Object>) -> bool {
    crate::src::objects::casting::Is_AccessorPair_Object(value.internal_op_deref_const_1a7e3())
}

#[inline]
pub unsafe fn Is_41c8(value: DirectHandle<HeapObject>) -> bool { Is_4178(value.internal_op_deref_const_e170f()) }

#[inline]
pub unsafe fn Is_BytecodeArray_e801(value: DirectHandle<Union_Code_BytecodeArray_Undefined>) -> bool {
    internal_Is_T_202_da579::<Union_Code_BytecodeArray_Undefined>(value.internal_op_deref_const_5a375())
}

#[inline]
pub unsafe fn Is_Code_HeapObject_DirectHandle_HeapObject(value: DirectHandle<HeapObject>) -> bool {
    crate::src::objects::casting::Is_Code_HeapObject(value.internal_op_deref_const_e170f())
}

#[inline]
pub unsafe fn Is_Code_fc7b(value: DirectHandle<Union_Code_BytecodeArray_Undefined>) -> bool {
    internal_Is_T_202_bf60f::<Union_Code_BytecodeArray_Undefined>(value.internal_op_deref_const_5a375())
}

#[inline]
pub unsafe fn Is_ContextCell_Object(value: DirectHandle<Object>) -> bool {
    crate::src::objects::casting::Is_ContextCell_Object(value.internal_op_deref_const_1a7e3())
}

#[inline]
pub unsafe fn Is_HeapObject_Object_DirectHandle_Object(value: DirectHandle<Object>) -> bool {
    crate::src::objects::casting::Is_HeapObject_Object(value.internal_op_deref_const_1a7e3())
}

#[inline]
pub unsafe fn Is_InternalizedString_String_(value: DirectHandle<String_>) -> bool {
    internal_Is_T_202_cc3fb::<String_>(value.internal_op_deref_const_6bcd5())
}

#[inline]
pub unsafe fn Is_IrRegExpData_RegExpData(value: DirectHandle<RegExpData>) -> bool {
    internal_Is_T_202_c758d::<RegExpData>(value.internal_op_deref_const_6bcd5())
}

#[inline]
pub unsafe fn Is_JSArray_Object(value: DirectHandle<Object>) -> bool {
    crate::src::objects::casting::Is_JSArray_Object(value.internal_op_deref_const_1a7e3())
}

#[inline]
pub unsafe fn Is_JSArrayBuffer_d726(value: DirectHandle_Union_JSArrayBuffer_Undefined) -> bool {
    Is_JSArrayBuffer_064c(value.internal_op_deref_const_5a375())
}

#[inline]
pub unsafe fn Is_JSBoundFunction_Object(value: DirectHandle<Object>) -> bool {
    crate::src::objects::casting::Is_JSBoundFunction_Object(value.internal_op_deref_const_1a7e3())
}

#[inline]
pub unsafe fn Is_JSFunction_Object(value: DirectHandle<Object>) -> bool {
    crate::src::objects::casting::Is_JSFunction_Object(value.internal_op_deref_const_1a7e3())
}

#[inline]
pub unsafe fn Is_JSObject_Object(value: DirectHandle<Object>) -> bool {
    crate::src::objects::casting::Is_JSObject_Object(value.internal_op_deref_const_1a7e3())
}

#[inline]
pub unsafe fn Is_JSPromise_Object(value: DirectHandle<Object>) -> bool {
    crate::src::objects::casting::Is_JSPromise_Object(value.internal_op_deref_const_1a7e3())
}

#[inline]
pub unsafe fn Is_JSReceiver_Object_DirectHandle_Object(value: DirectHandle<Object>) -> bool {
    crate::src::objects::casting::Is_JSReceiver_Object(value.internal_op_deref_const_1a7e3())
}

#[inline]
pub unsafe fn Is_JSReceiver_JSAny_DirectHandle_JSAny(value: DirectHandle<JSAny>) -> bool {
    internal_Is_T_202_fcde9::<JSAny>(value.internal_op_deref_const_8c205())
}

#[inline]
pub unsafe fn Is_JSWrappedFunction_Object(value: DirectHandle<Object>) -> bool {
    crate::src::objects::casting::Is_JSWrappedFunction_Object(value.internal_op_deref_const_1a7e3())
}

#[inline]
pub unsafe fn Is_92fa(value: DirectHandle<Module_InState_Module_1_2>) -> bool {
    Is_fbff(value.internal_op_deref_const_6bcd5())
}

#[inline]
pub unsafe fn Is_3cd0(value: DirectHandle<Module_InState_SourceTextModule_1_2_3_5_6_7>) -> bool {
    Is_839f(value.internal_op_deref_const_6bcd5())
}

#[inline]
pub unsafe fn Is_NativeContext_Context(value: DirectHandle<Context>) -> bool {
    crate::src::objects::casting::Is_NativeContext_Context(value.internal_op_deref_const_6bcd5())
}

#[inline]
pub unsafe fn Is_e3ce(value: DirectHandle<HeapObject>) -> bool { Is_674a(value.internal_op_deref_const_e170f()) }

#[inline]
pub unsafe fn Is_SharedFunctionInfo_Object(value: DirectHandle<Object>) -> bool {
    crate::src::objects::casting::Is_SharedFunctionInfo_Object(value.internal_op_deref_const_1a7e3())
}

#[inline]
pub unsafe fn Is_SourceTextModule_98ce(value: DirectHandle<Module_InState_Module_1_2>) -> bool {
    internal_Is_T_202_4531b::<Module_InState_Module_1_2>(value.internal_op_deref_const_6bcd5())
}

#[inline]
pub unsafe fn Is_SyntheticModule_Module(value: DirectHandle<Module>) -> bool {
    crate::src::objects::casting::Is_SyntheticModule_Module(value.internal_op_deref_const_6bcd5())
}

#[inline]
pub unsafe fn Is_Undefined_Object(value: DirectHandle<Object>) -> bool {
    crate::src::objects::casting::Is_Undefined_Object(value.internal_op_deref_const_1a7e3())
}

#[inline]
pub unsafe fn Is_JSPrototype_Object(value: DirectHandle<Object>) -> bool {
    crate::src::objects::casting::Is_JSPrototype_Object(value.internal_op_deref_const_1a7e3())
}

#[inline]
pub unsafe fn Is_JSAny_Object_DirectHandle_Object(value: DirectHandle<Object>) -> bool {
    crate::src::objects::casting::Is_JSAny_Object(value.internal_op_deref_const_1a7e3())
}

#[inline]
pub unsafe fn Is_WasmModuleObject_Object(value: DirectHandle<Object>) -> bool {
    crate::src::objects::casting::Is_WasmModuleObject_Object(value.internal_op_deref_const_1a7e3())
}

#[inline]
pub unsafe fn UncheckedCast_128<From: Copy, To: Copy>(value: DirectHandle<From>) -> DirectHandle<To> {
    DirectHandle::<To>::internal_new_T_674_f08ef(UncheckedCast::<From, To>(value.handle_))
}

#[inline]
pub unsafe fn op_shl_135<T: Copy>(os: *mut ostream, handle: DirectHandle<T>) -> *mut ostream {
    crate::src::objects::objects::op_shl(os, &Brief::new::<1>(handle.internal_op_deref_const_6bcd5().base.base))
}

#[inline(always)]
pub unsafe fn internal_direct_handle_T_Isolate_ptr_140_6c2a3<T: Copy>(
    object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    isolate: *mut Isolate,
) -> DirectHandle<T> {
    DirectHandle::<T>::internal_new_T_Isolate_ptr_439a9(object, isolate)
}

#[inline(always)]
pub unsafe fn direct_handle_FieldType(
    object: internal_Tagged_c3d49<FieldType, Tagged_Object>,
    isolate: *mut Isolate,
) -> DirectHandle<FieldType> {
    DirectHandle::<FieldType>::new_Tagged_FieldType(object, isolate)
}

#[inline(always)]
pub unsafe fn direct_handle_HeapObject(object: Tagged_HeapObject, isolate: *mut Isolate) -> DirectHandle<HeapObject> {
    DirectHandle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(object, isolate)
}

#[inline(always)]
pub unsafe fn direct_handle_Object(object: Tagged_Object, isolate: *mut Isolate) -> DirectHandle<Object> {
    DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(object, isolate)
}

#[inline(always)]
pub unsafe fn internal_direct_handle_T_Isolate_ptr_140_2837b<T: Copy>(
    object: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    isolate: *mut Isolate,
) -> DirectHandle<ReadOnly<T>> {
    DirectHandle::<ReadOnly<T>>::internal_new_T_Isolate_ptr_00f31(object, isolate)
}

#[inline(always)]
pub unsafe fn direct_handle_Smi(object: Tagged_Smi, isolate: *mut Isolate) -> DirectHandle<Smi> {
    DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(object, isolate)
}

#[inline(always)]
pub unsafe fn internal_direct_handle_T_Isolate_ptr_140_b792d<T: Copy>(
    object: internal_Tagged_351e1<T, Tagged_HeapObject>,
    isolate: *mut Isolate,
) -> DirectHandle<T> {
    DirectHandle::<T>::internal_new_T_Isolate_ptr_8f423(object, isolate)
}

#[inline(always)]
pub unsafe fn internal_direct_handle_T_Isolate_ptr_140_5390d<T: Copy>(
    object: internal_Tagged_351e1<T, Tagged_Object>,
    isolate: *mut Isolate,
) -> DirectHandle<T> {
    DirectHandle::<T>::internal_new_T_Isolate_ptr_654e3(object, isolate)
}

#[inline(always)]
pub unsafe fn direct_handle_T_LocalIsolate_ptr_145<T: Copy>(
    object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    isolate: *mut LocalIsolate,
) -> DirectHandle<T> {
    DirectHandle::<T>::new_T_LocalIsolate_ptr(object, isolate)
}

#[inline(always)]
pub unsafe fn direct_handle_HeapObject_LocalIsolate_ptr(
    object: Tagged_HeapObject,
    isolate: *mut LocalIsolate,
) -> DirectHandle<HeapObject> {
    DirectHandle::<HeapObject>::new_Tagged_HeapObject_LocalIsolate_ptr(object, isolate)
}

#[inline(always)]
pub unsafe fn direct_handle_Smi_LocalIsolate_ptr(object: Tagged_Smi, isolate: *mut LocalIsolate) -> DirectHandle<Smi> {
    DirectHandle::<Smi>::new_Tagged_Smi_LocalIsolate_ptr(object, isolate)
}

#[inline(always)]
pub unsafe fn direct_handle_LocalHeap_ptr<T: Copy>(
    object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    local_heap: *mut LocalHeap,
) -> DirectHandle<T> {
    DirectHandle::<T>::new_T_LocalHeap_ptr(object, local_heap)
}

#[inline(always)]
pub unsafe fn direct_handle_T_Isolate_ptr_157<T: Copy>(object: *const T, isolate: *mut Isolate) -> DirectHandle<T> {
    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<T>(
        internal_Tagged_c3d49::<T, Tagged_HeapObject>::new_T(object),
        isolate,
    )
}

#[inline(always)]
pub unsafe fn direct_handle_T_LocalIsolate_ptr_162<T: Copy>(
    object: *const T,
    isolate: *mut LocalIsolate,
) -> DirectHandle<T> {
    direct_handle_T_LocalIsolate_ptr_145::<T>(internal_Tagged_c3d49::<T, Tagged_HeapObject>::new_T(object), isolate)
}

impl HandleScope {
    #[inline(always)]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let data = Isolate::handle_scope_data(isolate);
        let this = Self { isolate_: isolate, prev_next_: (*data).next, prev_limit_: (*data).limit };
        (*data).level_ = (*data).level_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn new_HandleScope_ref(other: *mut Self) -> Self {
        let this =
            Self { isolate_: (*other).isolate_, prev_next_: (*other).prev_next_, prev_limit_: (*other).prev_limit_ };
        (*other).isolate_ = std::ptr::null_mut::<Isolate>();
        this
    }

    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).isolate_.is_null() {
            return;
        }
        Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if (*this).isolate_.is_null() {
            (*this).isolate_ = (*other).isolate_;
        } else {
            Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
        }
        (*this).prev_next_ = (*other).prev_next_;
        (*this).prev_limit_ = (*other).prev_limit_;
        (*other).isolate_ = std::ptr::null_mut::<Isolate>();
        this
    }

    /// Close the handle scope resetting limits to a previous state.
    #[inline(always)]
    pub unsafe fn CloseScope(isolate: *mut Isolate, mut prev_next: *mut usize, prev_limit: *mut usize) {
        let current = Isolate::handle_scope_data(isolate);
        __Cr_swap_T_T_41_4e003::<*mut usize>(&raw mut (*current).next, &raw mut prev_next);
        (*current).level_ = (*current).level_.wrapping_sub(1);
        let mut limit = prev_next;
        if (*current).limit != prev_limit {
            (*current).limit = prev_limit;
            limit = prev_limit;
            Self::DeleteExtensions(isolate);
        }
    }

    /// Closes the HandleScope (invalidating all handles
    /// created in the scope of the HandleScope) and returns
    /// a Handle backed by the parent scope holding the
    /// value of the argument handle.
    ///
    /// TODO(42203211): When direct handles are enabled, the version with
    /// HandleType = DirectHandle does not need to be called, as it simply
    /// closes the scope (which is done by the scope's destructor anyway)
    /// and returns its parameter. This will be cleaned up after direct
    /// handles ship.
    pub unsafe fn internal_CloseAndEscape_T_254_d0f9d<T: Copy>(this: *mut Self, handle_value: Handle<T>) -> Handle<T> {
        let current = Isolate::handle_scope_data((*this).isolate_);
        let value = handle_value.internal_op_deref_const_a21ff();
        // Throw away all handles in the current scope.
        Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
        // Allocate one handle in the parent scope.
        let result = Handle::<T>::internal_new_T_Isolate_ptr_8d6f3(value, (*this).isolate_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn internal_CloseAndEscape_T_254_693d5<T: Copy>(
        this: *mut Self,
        handle_value: DirectHandle<T>,
    ) -> DirectHandle<T> {
        let current = Isolate::handle_scope_data((*this).isolate_);
        let value = handle_value.internal_op_deref_const_6bcd5();
        // Throw away all handles in the current scope.
        Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
        // Allocate one handle in the parent scope.
        let result = DirectHandle::<T>::internal_new_T_Isolate_ptr_439a9(value, (*this).isolate_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn CloseAndEscape_HeapObject_DirectHandle(
        this: *mut Self,
        handle_value: DirectHandle<HeapObject>,
    ) -> DirectHandle<HeapObject> {
        let current = Isolate::handle_scope_data((*this).isolate_);
        let value = handle_value.internal_op_deref_const_e170f();
        // Throw away all handles in the current scope.
        Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
        // Allocate one handle in the parent scope.
        let result = DirectHandle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(value, (*this).isolate_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn CloseAndEscape_Object_DirectHandle(
        this: *mut Self,
        handle_value: DirectHandle<Object>,
    ) -> DirectHandle<Object> {
        let current = Isolate::handle_scope_data((*this).isolate_);
        let value = handle_value.internal_op_deref_const_1a7e3();
        // Throw away all handles in the current scope.
        Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
        // Allocate one handle in the parent scope.
        let result = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(value, (*this).isolate_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn CloseAndEscape_Object_Handle(this: *mut Self, handle_value: Handle<Object>) -> Handle<Object> {
        let current = Isolate::handle_scope_data((*this).isolate_);
        let value = handle_value.internal_op_deref_const_2e33d();
        // Throw away all handles in the current scope.
        Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
        // Allocate one handle in the parent scope.
        let result = Handle::<Object>::new_Tagged_Object_Isolate_ptr(value, (*this).isolate_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn CloseAndEscape_JSAny_DirectHandle(
        this: *mut Self,
        handle_value: DirectHandle<JSAny>,
    ) -> DirectHandle<JSAny> {
        let current = Isolate::handle_scope_data((*this).isolate_);
        let value = handle_value.internal_op_deref_const_8c205();
        // Throw away all handles in the current scope.
        Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
        // Allocate one handle in the parent scope.
        let result = DirectHandle::<JSAny>::internal_new_T_Isolate_ptr_654e3(value, (*this).isolate_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn CloseAndEscape_JSAny_Handle(this: *mut Self, handle_value: Handle<JSAny>) -> Handle<JSAny> {
        let current = Isolate::handle_scope_data((*this).isolate_);
        let value = handle_value.internal_op_deref_const_fd519();
        // Throw away all handles in the current scope.
        Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
        // Allocate one handle in the parent scope.
        let result = Handle::<JSAny>::internal_new_T_Isolate_ptr_9baf5(value, (*this).isolate_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    /// Creates a new handle with the given value.
    #[inline(always)]
    pub unsafe fn CreateHandle(isolate: *mut Isolate, value: usize) -> *mut usize {
        let data = Isolate::handle_scope_data(isolate);
        let result = (*data).next;
        if result == (*data).limit {
            return Self::ExtendAndCreateHandle(isolate, value);
        }
        Self::CreateHandleUnchecked(data, result, value)
    }

    #[inline(always)]
    pub unsafe fn CreateHandleUnchecked(data: *mut HandleScopeData, result: *mut usize, value: usize) -> *mut usize {
        (*data).next = (result as usize).wrapping_add(size_of::<usize>()) as *mut usize;
        *result = value;
        result
    }

    pub unsafe fn NumberOfHandles(isolate: *mut Isolate) -> i32 {
        let impl_ = Isolate::handle_scope_implementer(isolate);
        let n = DetachableVectorBase::size(HandleScopeImplementer::blocks(impl_) as *const DetachableVectorBase) as i32;
        if n == 0 {
            return 0;
        }
        n.wrapping_sub(1).wrapping_mul(kHandleBlockSize).wrapping_add(rt::ptr_diff(
            (*Isolate::handle_scope_data(isolate)).next,
            *DetachableVector::<*mut usize>::back(HandleScopeImplementer::blocks(impl_)),
        ) as i32)
    }

    #[inline(never)]
    pub unsafe fn Extend(isolate: *mut Isolate) -> *mut usize {
        let current = Isolate::handle_scope_data(isolate);
        let mut result = (*current).next;
        // Make sure there's at least one scope on the stack and that the
        // top of the scope stack isn't a barrier.
        if !Utils::ApiCheck(
            (*current).level_ != (*current).sealed_level,
            c"v8::HandleScope::CreateHandle()".as_ptr(),
            c"Cannot create a handle without a HandleScope".as_ptr(),
        ) {
            return std::ptr::null_mut::<usize>();
        }
        let impl_ = Isolate::handle_scope_implementer(isolate);
        // If there's more room in the last block, we use that. This is used
        // for fast creation of scopes after scope barriers.
        if !DetachableVectorBase::empty(HandleScopeImplementer::blocks(impl_) as *const DetachableVectorBase) {
            let limit = (*DetachableVector::<*mut usize>::back(HandleScopeImplementer::blocks(impl_)))
                .offset(kHandleBlockSize as isize);
            if (*current).limit != limit {
                (*current).limit = limit;
            }
        }
        // If we still haven't found a slot for the handle, we extend the
        // current handle scope by allocating a new handle block.
        if result == (*current).limit {
            // If there's a spare block, use it for growing the current scope.
            result = HandleScopeImplementer::GetSpareOrNewBlock(impl_);
            // Add the extension to the global list of blocks, but count the
            // extension as part of the current scope.
            DetachableVector::<*mut usize>::internal_push_back_T_90881(
                HandleScopeImplementer::blocks(impl_),
                &raw const result,
            );
            (*current).limit = result.offset(kHandleBlockSize as isize);
        }
        result
    }

    #[inline(never)]
    pub unsafe fn ExtendAndCreateHandle(isolate: *mut Isolate, value: usize) -> *mut usize {
        let result = Self::Extend(isolate);
        let data = Isolate::handle_scope_data(isolate);
        Self::CreateHandleUnchecked(data, result, value)
    }

    pub unsafe fn DeleteExtensions(isolate: *mut Isolate) {
        let current = Isolate::handle_scope_data(isolate);
        HandleScopeImplementer::DeleteExtensions(Isolate::handle_scope_implementer(isolate), (*current).limit);
    }

    pub unsafe fn current_level_address(isolate: *mut Isolate) -> usize {
        &raw mut (*Isolate::handle_scope_data(isolate)).level_ as usize
    }

    pub unsafe fn current_next_address(isolate: *mut Isolate) -> usize {
        &raw mut (*Isolate::handle_scope_data(isolate)).next as usize
    }

    pub unsafe fn current_limit_address(isolate: *mut Isolate) -> usize {
        &raw mut (*Isolate::handle_scope_data(isolate)).limit as usize
    }
}

/// ----------------------------------------------------------------------------
/// Base class for Handle instantiations. Don't use directly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleBase {
    /// This uses type Address* as opposed to a pointer type to a typed
    /// wrapper class, because it doesn't point to instances of such a
    /// wrapper class. Design overview:
    /// https://docs.google.com/document/d/1_w49sakC1XM1OptjTurBDqO86NE16FH8LwbeUAtrbCo
    pub location_: *mut usize,
}

impl HandleBase {
    #[inline(always)]
    pub unsafe fn is_identical_to_T<T: Copy>(self, that: DirectHandle<T>) -> bool {
        self.is_identical_to(that.handle_.base)
    }

    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.location_.is_null() }

    /// Returns the raw address where this handle is stored. This should only be
    /// used for hashing handles; do not ever try to dereference it.
    #[inline(always)]
    pub unsafe fn address(self) -> usize { self.location_ as usize }

    /// Returns the address to where the raw pointer is stored.
    /// TODO(leszeks): This should probably be a const Address*, to encourage using
    /// PatchValue for modifying the handle's value.
    #[inline(always)]
    pub unsafe fn location(self) -> *mut usize { self.location_ }

    #[inline(always)]
    pub unsafe fn repr(self) -> *mut usize { self.location_ }

    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { location_: location } }
}

/// ----------------------------------------------------------------------------
/// A Handle provides a reference to an object that survives relocation by
/// the garbage collector.
///
/// Handles are only valid within a HandleScope. When a handle is created
/// for an object a cell is allocated in the current HandleScope.
///
/// Also note that Handles do not provide default equality comparison or hashing
/// operators on purpose. Such operators would be misleading, because intended
/// semantics is ambiguous between Handle location and object identity. Instead
/// use either {is_identical_to} or {location} explicitly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handle<T> {
    pub base: HandleBase,
    pub _of: std::marker::PhantomData<T>,
}

pub type Handle_FixedInt32Array = Handle<FixedIntegerArrayBase<i32, ByteArray>>;

pub type Handle_FixedUInt32Array = Handle<FixedIntegerArrayBase<u32, ByteArray>>;

pub type Handle_3826 = Handle<FixedIntegerArrayBase<usize, TrustedByteArray>>;

pub type Handle_FixedUInt16Array = Handle<FixedIntegerArrayBase<u16, ByteArray>>;

pub type Handle_InState_Module_6 = Handle<internal_Module_InState_25c13<Module, 6>>;

pub type Handle_InState_Module_7 = Handle<internal_Module_InState_25c13<Module, 7>>;

pub type Handle_InState_Module_4 = Handle<internal_Module_InState_25c13<Module, 4>>;

pub type Handle_InState_Module_5 = Handle<internal_Module_InState_25c13<Module, 5>>;

pub type Handle_InState_Module_0 = Handle<internal_Module_InState_25c13<Module, 0>>;

pub type Handle_InState_Module_3 = Handle<internal_Module_InState_25c13<Module, 3>>;

pub type Handle_InState_Module_2 = Handle<internal_Module_InState_25c13<Module, 2>>;

pub type Handle_InState_Module_1 = Handle<internal_Module_InState_25c13<Module, 1>>;

pub type Handle_InState_SourceTextModule_6 = Handle<internal_Module_InState_25c13<SourceTextModule, 6>>;

pub type Handle_InState_SourceTextModule_7 = Handle<internal_Module_InState_25c13<SourceTextModule, 7>>;

pub type Handle_InState_SourceTextModule_4 = Handle<internal_Module_InState_25c13<SourceTextModule, 4>>;

pub type Handle_InState_SourceTextModule_5 = Handle<internal_Module_InState_25c13<SourceTextModule, 5>>;

pub type Handle_InState_SourceTextModule_3 = Handle<internal_Module_InState_25c13<SourceTextModule, 3>>;

pub type Handle_InState_SourceTextModule_2 = Handle<internal_Module_InState_25c13<SourceTextModule, 2>>;

pub type Handle_InState_SourceTextModule_1 = Handle<internal_Module_InState_25c13<SourceTextModule, 1>>;

pub type Handle_InState_SyntheticModule_6 = Handle<internal_Module_InState_25c13<SyntheticModule, 6>>;

pub type Handle_InState_SyntheticModule_7 = Handle<internal_Module_InState_25c13<SyntheticModule, 7>>;

pub type Handle_InState_SyntheticModule_4 = Handle<internal_Module_InState_25c13<SyntheticModule, 4>>;

pub type Handle_InState_SyntheticModule_3 = Handle<internal_Module_InState_25c13<SyntheticModule, 3>>;

pub type Handle_InState_SyntheticModule_1 = Handle<internal_Module_InState_25c13<SyntheticModule, 1>>;

pub type Handle_Union_ByteArray_FixedArray = Handle<internal_Union_e13b5<ByteArray, FixedArray>>;

pub type Handle_30dd = Handle<internal_Union_e13b5<BytecodeArray, InterpreterData>>;

pub type Handle_Union_Code_BytecodeArray = Handle<internal_Union_e13b5<Code, BytecodeArray>>;

pub type Handle_Union_FunctionTemplateInfo_Null = Handle<internal_Union_e13b5<FunctionTemplateInfo, Null>>;

pub type Handle_d16d = Handle<internal_Union_e13b5<HeapNumber, UninitializedHeapNumber>>;

pub type Handle_Union_JSArrayBuffer_Undefined = Handle<internal_Union_e13b5<JSArrayBuffer, Undefined>>;

pub type Handle_Union_JSObject_JSProxy = Handle<internal_Union_e13b5<JSObject, JSProxy>>;

pub type Handle_Union_JSObject_TheHole = Handle<internal_Union_e13b5<JSObject, TheHole>>;

pub type Handle_JSObjectOrUndefined = Handle<internal_Union_e13b5<JSObject, Undefined>>;

pub type Handle_JSPrototype = Handle<internal_Union_e13b5<JSReceiver, Null>>;

pub type Handle_Union_JSReceiver_Undefined = Handle<internal_Union_e13b5<JSReceiver, Undefined>>;

pub type Handle_dde4 = Handle<internal_Union_e13b5<JSTemporalZonedDateTime, Null>>;

pub type Handle_Union_Map_PropertyCell = Handle<internal_Union_e13b5<Map, PropertyCell>>;

pub type Handle_Union_SharedFunctionInfo_Script = Handle<internal_Union_e13b5<SharedFunctionInfo, Script>>;

pub type Handle_Union_Smi_AllocationSite = Handle<internal_Union_e13b5<Smi, AllocationSite>>;

pub type Handle_Union_Smi_Cell = Handle<internal_Union_e13b5<Smi, Cell>>;

pub type Handle_Union_Smi_FixedArray = Handle<internal_Union_e13b5<Smi, FixedArray>>;

pub type Handle_Union_Smi_Foreign = Handle<internal_Union_e13b5<Smi, Foreign>>;

pub type Handle_Number = Handle<internal_Union_e13b5<Smi, HeapNumber>>;

pub type Handle_Union_Smi_JSFunction = Handle<internal_Union_e13b5<Smi, JSFunction>>;

pub type Handle_Union_Smi_PromiseReaction = Handle<internal_Union_e13b5<Smi, PromiseReaction>>;

pub type Handle_Union_String__Undefined = Handle<internal_Union_e13b5<String_, Undefined>>;

pub type Handle_Union_TheHole_JSObject = Handle<internal_Union_e13b5<TheHole, JSObject>>;

pub type Handle_8c80 =
    Handle<internal_Union_e13b5<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>>;

pub type Handle_ed83 =
    Handle<internal_Union_e13b5<UncompiledDataWithoutPreparseDataWithJob, UncompiledDataWithPreparseData>>;

pub type Handle_Union_Undefined_AccessCheckInfo = Handle<internal_Union_e13b5<Undefined, AccessCheckInfo>>;

pub type Handle_Union_Undefined_FixedArray = Handle<internal_Union_e13b5<Undefined, FixedArray>>;

pub type Handle_c62f = Handle<internal_Union_e13b5<Undefined, FunctionTemplateInfo>>;

pub type Handle_Union_Undefined_InterceptorInfo = Handle<internal_Union_e13b5<Undefined, InterceptorInfo>>;

pub type Handle_4d99 = Handle<internal_Union_e13b5<Undefined, ObjectTemplateInfo>>;

pub type Handle_Union_Undefined_String_ = Handle<internal_Union_e13b5<Undefined, String_>>;

pub type Handle_7884 = Handle<internal_Union_e13b5<WasmTrustedInstanceData, WasmImportData>>;

/// Provide function object for location equality comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handle_equal_to<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> Handle_equal_to<T> {
    #[inline(always)]
    pub unsafe fn call(self, lhs: Handle<T>, rhs: Handle<T>) -> bool { lhs.equals(rhs) }
}

/// Provide function object for location hashing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handle_hash<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> Handle_hash<T> {
    #[inline(always)]
    pub unsafe fn call(self, handle: Handle<T>) -> usize {
        rt::zeroed!(hash<usize>).call_usize_ref(handle.base.address())
    }
}

/// ----------------------------------------------------------------------------
/// A stack-allocated class that governs a number of local handles.
/// After a handle scope has been created, all local handles will be
/// allocated within that handle scope until either the handle scope is
/// deleted or another handle scope is created.  If there is already a
/// handle scope and a new one is created, all allocations will take
/// place in the new handle scope until it is deleted.  After that,
/// new handles will again be allocated in the original handle scope.
///
/// After the handle scope of a local handle has been deleted the
/// garbage collector will no longer track the object stored in the
/// handle and may deallocate it.  The behavior of accessing a handle
/// for which the handle scope has been deleted is undefined.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleScope {
    pub isolate_: *mut Isolate,
    pub prev_next_: *mut usize,
    pub prev_limit_: *mut usize,
}

impl rt::Destroy for HandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut HandleScope) { HandleScope::dtor(this) }
}

impl HandleScope {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    /// Limit for number of handles with --check-handle-count. This is
    /// large enough to compile natives and pass unit tests with some
    /// slack for future changes to natives.
    pub const kCheckHandleThreshold: i32 = 48 * 1024;
}

/// ----------------------------------------------------------------------------
/// When conservative stack scanning is disabled, DirectHandle is a wrapper
/// around IndirectHandle (i.e. Handle). To preserve conservative stack scanning
/// semantics, DirectHandle be implicitly created from an IndirectHandle, but
/// does not implicitly convert to an IndirectHandle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandle<T> {
    pub handle_: Handle<T>,
    pub _of: std::marker::PhantomData<T>,
}

pub type DirectHandle_FixedInt32Array = DirectHandle<FixedIntegerArrayBase<i32, ByteArray>>;

pub type DirectHandle_FixedUInt32Array = DirectHandle<FixedIntegerArrayBase<u32, ByteArray>>;

pub type DirectHandle_FixedUInt16Array = DirectHandle<FixedIntegerArrayBase<u16, ByteArray>>;

pub type DirectHandle_InState_Module_6 = DirectHandle<internal_Module_InState_25c13<Module, 6>>;

pub type DirectHandle_InState_Module_7 = DirectHandle<internal_Module_InState_25c13<Module, 7>>;

pub type DirectHandle_InState_Module_4 = DirectHandle<internal_Module_InState_25c13<Module, 4>>;

pub type DirectHandle_InState_Module_5 = DirectHandle<internal_Module_InState_25c13<Module, 5>>;

pub type DirectHandle_InState_Module_0 = DirectHandle<internal_Module_InState_25c13<Module, 0>>;

pub type DirectHandle_InState_Module_2 = DirectHandle<internal_Module_InState_25c13<Module, 2>>;

pub type DirectHandle_InState_SourceTextModule_6 = DirectHandle<internal_Module_InState_25c13<SourceTextModule, 6>>;

pub type DirectHandle_InState_SourceTextModule_7 = DirectHandle<internal_Module_InState_25c13<SourceTextModule, 7>>;

pub type DirectHandle_InState_SourceTextModule_4 = DirectHandle<internal_Module_InState_25c13<SourceTextModule, 4>>;

pub type DirectHandle_InState_SourceTextModule_5 = DirectHandle<internal_Module_InState_25c13<SourceTextModule, 5>>;

pub type DirectHandle_InState_SourceTextModule_3 = DirectHandle<internal_Module_InState_25c13<SourceTextModule, 3>>;

pub type DirectHandle_InState_SourceTextModule_2 = DirectHandle<internal_Module_InState_25c13<SourceTextModule, 2>>;

pub type DirectHandle_InState_SourceTextModule_1 = DirectHandle<internal_Module_InState_25c13<SourceTextModule, 1>>;

pub type DirectHandle_InState_SyntheticModule_6 = DirectHandle<internal_Module_InState_25c13<SyntheticModule, 6>>;

pub type DirectHandle_InState_SyntheticModule_7 = DirectHandle<internal_Module_InState_25c13<SyntheticModule, 7>>;

pub type DirectHandle_InState_SyntheticModule_4 = DirectHandle<internal_Module_InState_25c13<SyntheticModule, 4>>;

pub type DirectHandle_InState_SyntheticModule_3 = DirectHandle<internal_Module_InState_25c13<SyntheticModule, 3>>;

pub type DirectHandle_InState_SyntheticModule_1 = DirectHandle<internal_Module_InState_25c13<SyntheticModule, 1>>;

pub type DirectHandle_Union_ByteArray_FixedArray = DirectHandle<internal_Union_e13b5<ByteArray, FixedArray>>;

pub type DirectHandle_Union_FunctionTemplateInfo_Null = DirectHandle<internal_Union_e13b5<FunctionTemplateInfo, Null>>;

pub type DirectHandle_Union_JSArrayBuffer_Undefined = DirectHandle<internal_Union_e13b5<JSArrayBuffer, Undefined>>;

pub type DirectHandle_Union_JSObject_JSProxy = DirectHandle<internal_Union_e13b5<JSObject, JSProxy>>;

pub type DirectHandle_JSObjectOrUndefined = DirectHandle<internal_Union_e13b5<JSObject, Undefined>>;

pub type DirectHandle_JSPrototype = DirectHandle<internal_Union_e13b5<JSReceiver, Null>>;

pub type DirectHandle_Union_JSReceiver_Undefined = DirectHandle<internal_Union_e13b5<JSReceiver, Undefined>>;

pub type DirectHandle_1ed7 = DirectHandle<internal_Union_e13b5<JSTemporalZonedDateTime, Null>>;

pub type DirectHandle_Union_Map_PropertyCell = DirectHandle<internal_Union_e13b5<Map, PropertyCell>>;

pub type DirectHandle_Union_SharedFunctionInfo_Script = DirectHandle<internal_Union_e13b5<SharedFunctionInfo, Script>>;

pub type DirectHandle_Union_Smi_Cell = DirectHandle<internal_Union_e13b5<Smi, Cell>>;

pub type DirectHandle_Union_Smi_FixedArray = DirectHandle<internal_Union_e13b5<Smi, FixedArray>>;

pub type DirectHandle_Union_Smi_Foreign = DirectHandle<internal_Union_e13b5<Smi, Foreign>>;

pub type DirectHandle_Number = DirectHandle<internal_Union_e13b5<Smi, HeapNumber>>;

pub type DirectHandle_Union_Smi_JSFunction = DirectHandle<internal_Union_e13b5<Smi, JSFunction>>;

pub type DirectHandle_Union_Smi_PromiseReaction = DirectHandle<internal_Union_e13b5<Smi, PromiseReaction>>;

pub type DirectHandle_Union_String__Undefined = DirectHandle<internal_Union_e13b5<String_, Undefined>>;

pub type DirectHandle_Union_Undefined_AccessCheckInfo = DirectHandle<internal_Union_e13b5<Undefined, AccessCheckInfo>>;

pub type DirectHandle_326b = DirectHandle<internal_Union_e13b5<Undefined, FunctionTemplateInfo>>;

pub type DirectHandle_Union_Undefined_InterceptorInfo = DirectHandle<internal_Union_e13b5<Undefined, InterceptorInfo>>;

pub type DirectHandle_08df = DirectHandle<internal_Union_e13b5<Undefined, ObjectTemplateInfo>>;

pub type DirectHandle_Union_Undefined_String_ = DirectHandle<internal_Union_e13b5<Undefined, String_>>;

pub type DirectHandle_acfd = DirectHandle<internal_Union_e13b5<WasmTrustedInstanceData, WasmImportData>>;

impl<T: Copy> DirectHandle<T> {
    #[inline(always)]
    pub unsafe fn null() -> Self { Self::internal_new_T_674_f08ef(Handle::<T>::null()) }

    #[inline(always)]
    pub unsafe fn New(object: internal_Tagged_c3d49<T, Tagged_HeapObject>, isolate: *mut Isolate) -> Self {
        Self::internal_new_T_674_f08ef(Handle::<T>::New(object, isolate))
    }

    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: Handle::<T>::new(), _of: std::marker::PhantomData } }

    #[inline(always)]
    pub unsafe fn internal_new_T_Isolate_ptr_439a9(
        object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        isolate: *mut Isolate,
    ) -> Self {
        Self { handle_: Handle::<T>::internal_new_T_Isolate_ptr_8d6f3(object, isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_Isolate_ptr_8f423(
        object: internal_Tagged_351e1<T, Tagged_HeapObject>,
        isolate: *mut Isolate,
    ) -> Self {
        Self { handle_: Handle::<T>::internal_new_T_Isolate_ptr_7cd87(object, isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_Isolate_ptr_654e3(
        object: internal_Tagged_351e1<T, Tagged_Object>,
        isolate: *mut Isolate,
    ) -> Self {
        Self { handle_: Handle::<T>::internal_new_T_Isolate_ptr_9baf5(object, isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_T_LocalIsolate_ptr(
        object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        isolate: *mut LocalIsolate,
    ) -> Self {
        Self { handle_: Handle::<T>::new_T_LocalIsolate_ptr(object, isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_T_LocalHeap_ptr(
        object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        local_heap: *mut LocalHeap,
    ) -> Self {
        Self { handle_: Handle::<T>::new_T_LocalHeap_ptr(object, local_heap), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_T_669<S: Copy>(handle: DirectHandle<S>) -> Self {
        Self { handle_: Handle::<T>::new_T_172::<S>(handle.handle_), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_f08ef(handle: Handle<T>) -> Self {
        Self { handle_: handle, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_84c5b<S: Copy>(handle: Handle<S>) -> Self {
        Self { handle_: Handle::<T>::new_T_172::<S>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::internal_new_T_674_f08ef(Handle::<T>::new_usize_ptr(slot))
    }

    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Handle<T> { self.handle_ }

    #[inline(always)]
    pub unsafe fn internal_op_deref_const_6bcd5(self) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        self.handle_.internal_op_deref_const_a21ff()
    }

    #[inline(always)]
    pub unsafe fn internal_op_deref_const_5a375(self) -> internal_Tagged_351e1<T, Tagged_HeapObject> {
        self.handle_.internal_op_deref_const_693fd()
    }

    #[inline(always)]
    pub unsafe fn internal_op_deref_const_8c205(self) -> internal_Tagged_351e1<T, Tagged_Object> {
        self.handle_.internal_op_deref_const_fd519()
    }

    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }

    /// Sets this Handle's value, in place, with a new value. Notice that, for
    /// efficiency reasons, this is implemented by calling method PatchValue of the
    /// underlying indirect handle. However, it should be considered as equivalent
    /// to a simple handle assignment, i.e., as if affecting only the specific
    /// handle and not all other indirect handles with the same location.
    /// TODO(42203211): Calls to this method will eventually be replaced by direct
    /// handle assignments, when the migration to direct handles is complete.
    #[inline(always)]
    pub unsafe fn SetValue(this: *mut Self, new_value: internal_Tagged_c3d49<T, Tagged_HeapObject>) {
        Handle::<T>::PatchValue(&raw mut (*this).handle_, new_value);
    }

    #[inline(always)]
    pub unsafe fn is_identical_to<S: Copy>(self, other: Handle<S>) -> bool {
        self.handle_.base.is_identical_to(other.base)
    }

    #[inline(always)]
    pub unsafe fn is_identical_to_711<S: Copy>(self, other: DirectHandle<S>) -> bool {
        self.handle_.base.is_identical_to(other.handle_.base)
    }

    #[inline]
    pub unsafe fn new_no_checking_tag(do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        _ = StackAllocated_0::new(do_not_check);
        Self { handle_: Handle::<T>::new(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_T_no_checking_tag(other: Self, do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        _ = StackAllocated_0::new(do_not_check);
        Self { handle_: other.handle_, _of: std::marker::PhantomData }
    }
}

impl DirectHandle<FieldType> {
    #[inline(always)]
    pub unsafe fn new_Tagged_FieldType(
        object: internal_Tagged_c3d49<FieldType, Tagged_Object>,
        isolate: *mut Isolate,
    ) -> Self {
        Self { handle_: Handle::<FieldType>::new_Tagged_FieldType(object, isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_op_deref_const_1055b(self) -> internal_Tagged_c3d49<FieldType, Tagged_Object> {
        self.handle_.internal_op_deref_const_2c754()
    }
}

impl DirectHandle<HeapObject> {
    #[inline(always)]
    pub unsafe fn new_Tagged_HeapObject_Isolate_ptr(object: Tagged_HeapObject, isolate: *mut Isolate) -> Self {
        Self {
            handle_: Handle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(object, isolate),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn new_Tagged_HeapObject_LocalIsolate_ptr(
        object: Tagged_HeapObject,
        isolate: *mut LocalIsolate,
    ) -> Self {
        Self {
            handle_: Handle::<HeapObject>::new_Tagged_HeapObject_LocalIsolate_ptr(object, isolate),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn new_Tagged_HeapObject_LocalHeap_ptr(object: Tagged_HeapObject, local_heap: *mut LocalHeap) -> Self {
        Self {
            handle_: Handle::<HeapObject>::new_Tagged_HeapObject_LocalHeap_ptr(object, local_heap),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn internal_op_deref_const_e170f(self) -> Tagged_HeapObject {
        self.handle_.internal_op_deref_const_34859()
    }
}

impl DirectHandle<Object> {
    #[inline(always)]
    pub unsafe fn new_Tagged_Object_Isolate_ptr(object: Tagged_Object, isolate: *mut Isolate) -> Self {
        Self {
            handle_: Handle::<Object>::new_Tagged_Object_Isolate_ptr(object, isolate),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn new_Tagged_Object_LocalIsolate_ptr(object: Tagged_Object, isolate: *mut LocalIsolate) -> Self {
        Self {
            handle_: Handle::<Object>::new_Tagged_Object_LocalIsolate_ptr(object, isolate),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn internal_op_deref_const_1a7e3(self) -> Tagged_Object { self.handle_.internal_op_deref_const_2e33d() }

    #[inline(always)]
    pub unsafe fn address(self) -> usize { self.handle_.base.address() }

    #[inline(always)]
    pub unsafe fn SetValue_Tagged_Object(this: *mut Self, new_value: Tagged_Object) {
        Handle::<Object>::PatchValue_Tagged_Object(&raw mut (*this).handle_, new_value);
    }
}

impl<T: Copy> DirectHandle<ReadOnly<T>> {
    #[inline(always)]
    pub unsafe fn internal_new_T_Isolate_ptr_00f31(
        object: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
        isolate: *mut Isolate,
    ) -> Self {
        Self {
            handle_: Handle::<ReadOnly<T>>::internal_new_T_Isolate_ptr_0ed17(object, isolate),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<Smi> {
    #[inline(always)]
    pub unsafe fn new_Tagged_Smi_Isolate_ptr(object: Tagged_Smi, isolate: *mut Isolate) -> Self {
        Self { handle_: Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(object, isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_Tagged_Smi_LocalIsolate_ptr(object: Tagged_Smi, isolate: *mut LocalIsolate) -> Self {
        Self { handle_: Handle::<Smi>::new_Tagged_Smi_LocalIsolate_ptr(object, isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_op_deref_const_d0b72(self) -> Tagged_Smi { self.handle_.internal_op_deref_const_dc0a4() }
}

#[inline(always)]
pub unsafe fn indirect_handle<T: Copy>(handle: DirectHandle<T>) -> Handle<T> { handle.handle_ }

#[inline(always)]
pub unsafe fn indirect_handle_Isolate_ptr<T: Copy>(handle: DirectHandle<T>, isolate: *mut Isolate) -> Handle<T> {
    handle.handle_
}

#[inline(always)]
pub unsafe fn indirect_handle_LocalIsolate_ptr<T: Copy>(
    handle: DirectHandle<T>,
    isolate: *mut LocalIsolate,
) -> Handle<T> {
    handle.handle_
}

/// A variant of DirectHandle that is suitable for off-stack allocation.
/// Used internally by DirectHandleVector<T>. Not to be used directly!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleUnchecked<T> {
    pub base: DirectHandle<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> DirectHandleUnchecked<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: DirectHandle::<T>::new_no_checking_tag(StackAllocated_0::do_not_check),
            _of: std::marker::PhantomData,
        }
    }

    /// Implicit conversion from handles.
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn new_T(other: DirectHandle<T>) -> Self {
        Self {
            base: DirectHandle::<T>::new_T_no_checking_tag(other, StackAllocated_0::do_not_check),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVector<T> {
    pub backing_: __Cr_vector_a38e9<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> DirectHandleVector<T> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_a38e9::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::__Cr_dtor_6810b(
            &raw mut (*this).backing_,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self)
    where
        vector__ConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            __Cr_vector_a38e9<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
        >: rt::Destroy,
    {
        __Cr_vector_a38e9::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::__Cr_ctor_T_b7b0f(
            &raw mut (*this).backing_,
            &raw const (*p1).backing_,
        );
    }

    #[inline]
    pub unsafe fn new_T<IsolateT: Copy>(isolate: *mut IsolateT) -> Self {
        Self {
            backing_: __Cr_vector_a38e9::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate, n: usize)
    where
        vector__ConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            __Cr_vector_a38e9<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
        >: rt::Destroy,
    {
        __Cr_vector_a38e9::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::__Cr_ctor_usize_29615(
            &raw mut (*this).backing_,
            n,
        );
    }

    #[inline]
    pub unsafe fn begin(
        this: *mut Self,
    ) -> WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<T>>, DirectHandle<T>> {
        WrappedIterator::<__wrap_iter<*mut DirectHandleUnchecked<T>>, DirectHandle<T>>::new(__Cr_vector_a38e9::<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
        >::begin(
            &raw mut (*this).backing_
        ))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<T>>, DirectHandle<T>> {
        WrappedIterator::<__wrap_iter<*mut DirectHandleUnchecked<T>>, DirectHandle<T>>::new(__Cr_vector_a38e9::<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
        >::end(
            &raw mut (*this).backing_
        ))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __Cr_vector_a38e9::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::size(
            &raw const (*this).backing_,
        )
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, n: usize)
    where
        __Cr___split_buffer_03b59<DirectHandleUnchecked<T>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::__Cr_reserve_usize_4df19(
            &raw mut (*this).backing_,
            n,
        );
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, n: usize) -> *mut DirectHandle<T> {
        __Cr_vector_a38e9::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::op_index(
            &raw mut (*this).backing_,
            n,
        ) as *mut DirectHandle<T>
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut DirectHandle<T> {
        __Cr_vector_a38e9::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::data(
            &raw mut (*this).backing_,
        ) as *mut DirectHandle<T>
    }

    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const DirectHandle<T> {
        __Cr_vector_a38e9::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::data_const(
            &raw const (*this).backing_,
        ) as *const DirectHandle<T>
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: DirectHandle<T>)
    where
        __Cr___split_buffer_03b59<DirectHandleUnchecked<T>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::__Cr_push_back_T_780bf(
            &raw mut (*this).backing_,
            DirectHandleUnchecked::<T>::new_T(x),
        );
    }

    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, args: internal_Tagged_c3d49<T, Tagged_HeapObject>, args_2: *mut Isolate)
    where
        __Cr___split_buffer_03b59<DirectHandleUnchecked<T>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::__Cr_push_back_T_780bf(
            &raw mut (*this).backing_,
            DirectHandleUnchecked::<T>::new_T(DirectHandle::<T>::internal_new_T_Isolate_ptr_439a9(args, args_2)),
        );
    }

    #[inline]
    pub unsafe fn resize(this: *mut Self, n: usize)
    where
        vector__ConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            __Cr_vector_a38e9<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
        >: rt::Destroy,
        __split_buffer__ConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            __Cr___split_buffer_03b59<DirectHandleUnchecked<T>>,
        >: rt::Destroy,
        __Cr___split_buffer_03b59<DirectHandleUnchecked<T>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::__Cr_resize_usize_89393(
            &raw mut (*this).backing_,
            n,
        );
    }
}

impl<T: Copy> rt::Destroy for DirectHandleVector<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DirectHandleVector<T>) { DirectHandleVector::<T>::dtor(this) }
}

impl DirectHandleVector<AccessorPair> {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { backing_: vector_e381::__Cr_new_T_8c437(&raw mut (*p1).backing_), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_e381::__Cr_op_assign_T_3184f(&raw mut (*this).backing_, &raw mut (*p1).backing_);
        this
    }
}

impl DirectHandleVector<JSPromise> {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, n: usize) -> *const DirectHandle<JSPromise> {
        vector_DirectHandleUnchecked_JSPromise::op_index_const(&raw const (*this).backing_, n)
            as *const DirectHandle<JSPromise>
    }
}

impl DirectHandleVector<InternalizedString> {
    #[inline]
    pub unsafe fn emplace_back_DirectHandle_InternalizedString(
        this: *mut Self,
        args: DirectHandle<InternalizedString>,
    ) {
        vector_6a31::__Cr_push_back_T_780bf(
            &raw mut (*this).backing_,
            DirectHandleUnchecked::<InternalizedString>::new_T(args),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleSmallVector<T, const kSize: usize, const N: usize> {
    pub backing_: base_SmallVector_fb147<DirectHandleUnchecked<T>, kSize, N>,
    pub _of: std::marker::PhantomData<T>,
}

pub type DirectHandleSmallVector_HeapNumber_10 = DirectHandleSmallVector<HeapNumber, 10, 80>;

impl<T: Copy, const kSize: usize, const N: usize> rt::Destroy for DirectHandleSmallVector<T, kSize, N> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DirectHandleSmallVector<T, kSize, N>) {
        DirectHandleSmallVector::<T, kSize, N>::dtor(this)
    }
}

impl<T: Copy, const kSize: usize, const N: usize> DirectHandleSmallVector<T, kSize, N> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        base_SmallVector_fb147::<DirectHandleUnchecked<T>, kSize, N>::base_dtor_3888b(&raw mut (*this).backing_);
    }

    #[inline]
    pub unsafe fn ctor<IsolateT: Copy, const M: usize>(this: *mut Self, isolate: *mut IsolateT) {
        (*this).backing_ = rt::zeroed::<base_SmallVector_fb147<DirectHandleUnchecked<T>, kSize, N>>();
        base_SmallVector_fb147::<DirectHandleUnchecked<T>, kSize, N>::ctor::<M>(&raw mut (*this).backing_);
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut DirectHandle<T> {
        base_SmallVector_fb147::<DirectHandleUnchecked<T>, kSize, N>::data(&raw mut (*this).backing_)
            as *mut DirectHandle<T>
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> WrappedIterator<*mut DirectHandleUnchecked<T>, DirectHandle<T>> {
        WrappedIterator::<*mut DirectHandleUnchecked<T>, DirectHandle<T>>::new(base_SmallVector_fb147::<
            DirectHandleUnchecked<T>,
            kSize,
            N,
        >::begin(
            &raw mut (*this).backing_
        ))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator<*mut DirectHandleUnchecked<T>, DirectHandle<T>> {
        WrappedIterator::<*mut DirectHandleUnchecked<T>, DirectHandle<T>>::new(base_SmallVector_fb147::<
            DirectHandleUnchecked<T>,
            kSize,
            N,
        >::end(&raw mut (*this).backing_))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        base_SmallVector_fb147::<DirectHandleUnchecked<T>, kSize, N>::size(&raw const (*this).backing_)
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, n: usize) -> *mut DirectHandle<T> {
        base_SmallVector_fb147::<DirectHandleUnchecked<T>, kSize, N>::op_index(&raw mut (*this).backing_, n)
            as *mut DirectHandle<T>
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: DirectHandle<T>) {
        base_SmallVector_fb147::<DirectHandleUnchecked<T>, kSize, N>::push_back(
            &raw mut (*this).backing_,
            DirectHandleUnchecked::<T>::new_T(x),
        );
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, n: usize) {
        base_SmallVector_fb147::<DirectHandleUnchecked<T>, kSize, N>::base_reserve_usize_1a041(
            &raw mut (*this).backing_,
            n,
        );
    }
}

pub type DirectHandleSmallVector_JSGeneratorObject_4 = DirectHandleSmallVector<JSGeneratorObject, 4, 32>;

pub type MapHandles = DirectHandleSmallVector<Map, 4, 32>;

pub type DirectHandleSmallVector_Object_4 = DirectHandleSmallVector<Object, 4, 32>;

pub type DirectHandleSmallVector_Object_8 = DirectHandleSmallVector<Object, 8, 64>;

pub type DirectHandleSmallVector_String__10 = DirectHandleSmallVector<String_, 10, 80>;

pub type DirectHandleSmallVector_String__8 = DirectHandleSmallVector<String_, 8, 64>;

pub type DirectHandleSmallVector_JSAny_8 = DirectHandleSmallVector<JSAny, 8, 64>;

impl MapHandles {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        SmallVector_DirectHandleUnchecked_Map_4::empty(&raw const (*this).backing_)
    }
}

impl<T: Copy> DirectHandleSmallVector<T, 4, 32> {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, n: usize) -> *const DirectHandle<T> {
        base_SmallVector_fb147::<DirectHandleUnchecked<T>, 4, 32>::op_index_const(&raw const (*this).backing_, n)
            as *const DirectHandle<T>
    }
}

impl<T: Copy> DirectHandleSmallVector<T, 8, 64> {
    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, args: *mut DirectHandle<T>) {
        base_SmallVector_fb147::<DirectHandleUnchecked<T>, 8, 64>::base_emplace_back_T_219_ecff9(
            &raw mut (*this).backing_,
            args,
        );
    }
}

impl DirectHandleSmallVector_Object_8 {
    #[inline]
    pub unsafe fn emplace_back_DirectHandle_String__ref(this: *mut Self, args: *mut DirectHandle<String_>) {
        SmallVector_DirectHandleUnchecked_Object_8::emplace_back_DirectHandle_String__ref(
            &raw mut (*this).backing_,
            args,
        );
    }
}

#[inline(always)]
pub unsafe fn direct_handle<T: Copy>(handle: Handle<T>) -> DirectHandle<T> {
    DirectHandle::<T>::internal_new_T_674_f08ef(handle)
}
