// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/maybe-handles-inl.h, src/handles/maybe-handles.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_maybe::NullMaybeType;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{HeapObjectReferenceType, heap_object_reference_type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleBase, direct_handle_HeapObject, direct_handle_Object, handle_HeapObject,
    handle_HeapObject_LocalHeap_ptr, handle_Object, handle_Object_LocalHeap_ptr,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3, internal_handle_T_Isolate_ptr_72_3c72b, op_shl,
};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_82c5b, internal_Cast_Tagged_Object_SourceLocation_520_3f0e3,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::CodeWrapper;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedByteArray};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_temporal_objects::JSTemporalZonedDateTime;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Null;
use crate::src::objects::shared_function_info::{
    InterpreterData, UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    MakeStrong, MakeWeak_HeapObjectReference, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Weak,
    internal_Tagged_91371, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, internal_Union_e13b5};

impl<T: Copy> MaybeHandle<T> {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn new_T_Isolate_ptr(
        object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        isolate: *mut Isolate,
    ) -> Self {
        Self::new_T_39::<T>(internal_handle_T_Isolate_ptr_72_3c72b::<T>(object, isolate))
    }

    #[inline(always)]
    pub unsafe fn internal_ToHandle_T_const_35_257d1(self, out: *mut DirectHandle<T>) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle::<T>::null();
            false
        } else {
            *out = DirectHandle::<T>::internal_new_T_674_f08ef(Handle::<T>::new_usize_ptr(self.base.location_));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ToHandle_T_const_35_89ab9<S: Copy>(self, out: *mut DirectHandle<S>) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle::<S>::new_T_669::<T>(DirectHandle::<T>::null());
            false
        } else {
            *out = DirectHandle::<S>::new_T_669::<T>(DirectHandle::<T>::internal_new_T_674_f08ef(
                Handle::<T>::new_usize_ptr(self.base.location_),
            ));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn new() -> Self {
        Self { base: HandleBase::new(std::ptr::null_mut::<usize>()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }

    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }

    /// Constructor for handling automatic up casting from Handle.
    /// Ex. Handle<JSArray> can be passed when MaybeHandle<Object> is expected.
    #[inline(always)]
    pub unsafe fn new_T_39<S: Copy>(handle: Handle<S>) -> Self {
        Self { base: handle.base, _of: std::marker::PhantomData }
    }

    /// Constructor for handling automatic up casting.
    /// Ex. MaybeHandle<JSArray> can be passed when MaybeHandle<Object> is
    /// expected.
    #[inline(always)]
    pub unsafe fn new_T_47<S: Copy>(maybe_handle: MaybeHandle<S>) -> Self {
        Self { base: maybe_handle.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }

    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle<T> {
        self.Check();
        Handle::<T>::new_usize_ptr(self.base.location_)
    }

    /// Convert to a Handle with a type that can be upcasted to.
    #[inline(always)]
    pub unsafe fn internal_ToHandle_T_const_64_1503d(self, out: *mut Handle<T>) -> bool {
        if self.base.is_null() {
            *out = Handle::<T>::null();
            false
        } else {
            *out = Handle::<T>::new_usize_ptr(self.base.location_);
            true
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ToHandle_T_const_64_87d7b<S: Copy>(self, out: *mut Handle<S>) -> bool {
        if self.base.is_null() {
            *out = Handle::<S>::new_T_172::<T>(Handle::<T>::null());
            false
        } else {
            *out = Handle::<S>::new_T_172::<T>(Handle::<T>::new_usize_ptr(self.base.location_));
            true
        }
    }

    /// Adapter methods to make error handling macros like
    /// ASSIGN_RETURN_ON_EXCEPTION work with MaybeHandles.
    #[inline(always)]
    pub unsafe fn internal_To_T_const_80_722a3(self, out: *mut Handle<T>) -> bool {
        self.internal_ToHandle_T_const_64_1503d(out)
    }

    #[inline(always)]
    pub unsafe fn internal_To_T_const_80_6436d<S: Copy>(self, out: *mut Handle<S>) -> bool {
        self.internal_ToHandle_T_const_64_87d7b::<S>(out)
    }

    #[inline(always)]
    pub unsafe fn internal_To_T_const_85_50569(self, out: *mut DirectHandle<T>) -> bool {
        self.internal_ToHandle_T_const_35_257d1(out)
    }

    #[inline(always)]
    pub unsafe fn internal_To_T_const_85_94851<S: Copy>(self, out: *mut DirectHandle<S>) -> bool {
        self.internal_ToHandle_T_const_35_89ab9::<S>(out)
    }

    /// Location equality.
    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.base.address() == other.base.address() }

    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: HandleBase::new(location), _of: std::marker::PhantomData }
    }
}

impl MaybeHandle<Object> {
    #[inline(always)]
    pub unsafe fn new_Tagged_Object(object: Tagged_Object, isolate: *mut Isolate) -> Self {
        Self::new_T_39::<Object>(handle_Object(object, isolate))
    }

    #[inline(always)]
    pub unsafe fn Assert(self) {}

    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.base.is_null() }
}

#[inline]
pub unsafe fn UncheckedCast<From: Copy, To: Copy>(value: MaybeHandle<From>) -> MaybeHandle<To> {
    MaybeHandle::<To>::new_usize_ptr(value.base.location())
}

impl MaybeObjectHandle {
    #[inline]
    pub unsafe fn new_Tagged_MaybeObject_Isolate_ptr(object: Tagged_MaybeObject, isolate: *mut Isolate) -> Self {
        let mut this = Self { reference_type_: 0, handle_: MaybeHandle::<Object>::new() };
        let mut heap_object = Tagged_HeapObject::new();
        if object
            .base
            .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object)
        {
            this.handle_ = MaybeHandle::<Object>::new_T_39::<HeapObject>(handle_HeapObject(heap_object, isolate));
            this.reference_type_ = heap_object_reference_type::WEAK;
        } else {
            this.handle_ = MaybeHandle::<Object>::new_T_39::<Object>(handle_Object(
                internal_Cast_T_SourceLocation_520_82c5b::<MaybeObject>(object, SourceLocation::CurrentIfDebug()),
                isolate,
            ));
            this.reference_type_ = heap_object_reference_type::STRONG;
        }
        this
    }

    #[inline]
    pub unsafe fn new_Tagged_MaybeObject_LocalHeap_ptr(object: Tagged_MaybeObject, local_heap: *mut LocalHeap) -> Self {
        let mut this = Self { reference_type_: 0, handle_: MaybeHandle::<Object>::new() };
        let mut heap_object = Tagged_HeapObject::new();
        if object
            .base
            .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object)
        {
            this.handle_ =
                MaybeHandle::<Object>::new_T_39::<HeapObject>(handle_HeapObject_LocalHeap_ptr(heap_object, local_heap));
            this.reference_type_ = heap_object_reference_type::WEAK;
        } else {
            this.handle_ = MaybeHandle::<Object>::new_T_39::<Object>(handle_Object_LocalHeap_ptr(
                internal_Cast_T_SourceLocation_520_82c5b::<MaybeObject>(object, SourceLocation::CurrentIfDebug()),
                local_heap,
            ));
            this.reference_type_ = heap_object_reference_type::STRONG;
        }
        this
    }

    #[inline]
    pub unsafe fn new_Handle_Object(object: Handle<Object>) -> Self {
        Self {
            reference_type_: heap_object_reference_type::STRONG,
            handle_: MaybeHandle::<Object>::new_T_39::<Object>(object),
        }
    }

    #[inline]
    pub unsafe fn new_Tagged_Object_Isolate_ptr(object: Tagged_Object, isolate: *mut Isolate) -> Self {
        Self {
            reference_type_: heap_object_reference_type::STRONG,
            handle_: MaybeHandle::<Object>::new_Tagged_Object(object, isolate),
        }
    }

    #[inline]
    pub unsafe fn new_Tagged_Object_HeapObjectReferenceType_Isolate_p(
        object: Tagged_Object,
        reference_type: HeapObjectReferenceType,
        isolate: *mut Isolate,
    ) -> Self {
        Self {
            reference_type_: reference_type,
            handle_: MaybeHandle::<Object>::new_T_39::<Object>(handle_Object(object, isolate)),
        }
    }

    #[inline]
    pub unsafe fn new_Handle_Object_HeapObjectReferenceType(
        object: Handle<Object>,
        reference_type: HeapObjectReferenceType,
    ) -> Self {
        Self { reference_type_: reference_type, handle_: MaybeHandle::<Object>::new_T_39::<Object>(object) }
    }

    #[inline]
    pub unsafe fn Weak(object: Handle<Object>) -> Self {
        Self::new_Handle_Object_HeapObjectReferenceType(object, heap_object_reference_type::WEAK)
    }

    #[inline]
    pub unsafe fn Weak_Tagged_Object(object: Tagged_Object, isolate: *mut Isolate) -> Self {
        Self::new_Tagged_Object_HeapObjectReferenceType_Isolate_p(object, heap_object_reference_type::WEAK, isolate)
    }

    #[inline]
    pub unsafe fn op_deref(self) -> Tagged_MaybeObject {
        if self.reference_type_ == heap_object_reference_type::WEAK {
            Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObjectReference(
                internal_Cast_Tagged_Object_SourceLocation_520_3f0e3::<HeapObject, Weak<HeapObject>>(
                    self.handle_.ToHandleChecked().internal_op_deref_const_2e33d(),
                    SourceLocation::CurrentIfDebug(),
                ),
            ))
        } else {
            Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(
                self.handle_.ToHandleChecked().internal_op_deref_const_2e33d(),
            )
        }
    }

    #[inline]
    pub unsafe fn object(self) -> Handle<Object> { self.handle_.ToHandleChecked() }
}

#[inline]
pub unsafe fn handle(object: Tagged_MaybeObject, isolate: *mut Isolate) -> MaybeObjectHandle {
    MaybeObjectHandle::new_Tagged_MaybeObject_Isolate_ptr(object, isolate)
}

#[inline]
pub unsafe fn handle_LocalHeap_ptr(object: Tagged_MaybeObject, local_heap: *mut LocalHeap) -> MaybeObjectHandle {
    MaybeObjectHandle::new_Tagged_MaybeObject_LocalHeap_ptr(object, local_heap)
}

#[inline]
pub unsafe fn op_shl_Map(os: *mut ostream, handle: MaybeHandle<Map>) -> *mut ostream {
    if handle.base.is_null() {
        return op_shl_char_traits_i8_i8_ptr(os, c"null".as_ptr());
    }
    op_shl::<Map>(os, handle.ToHandleChecked())
}

#[inline]
pub unsafe fn UncheckedCast_172<From: Copy>(value: MaybeDirectHandle<From>) -> MaybeDirectHandle<TrustedByteArray> {
    MaybeDirectHandle::<TrustedByteArray>::internal_new_T_271_1b3f5(UncheckedCast::<From, TrustedByteArray>(
        value.handle_,
    ))
}

impl MaybeObjectDirectHandle {
    #[inline]
    pub unsafe fn new_MaybeObject(object: Tagged_MaybeObject, isolate: *mut Isolate) -> Self {
        let mut this = Self { reference_type_: 0, handle_: MaybeDirectHandle::<Object>::new() };
        let mut heap_object = Tagged_HeapObject::new();
        if object
            .base
            .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object)
        {
            this.handle_ =
                MaybeDirectHandle::<Object>::new_T_259::<HeapObject>(direct_handle_HeapObject(heap_object, isolate));
            this.reference_type_ = heap_object_reference_type::WEAK;
        } else {
            this.handle_ = MaybeDirectHandle::<Object>::new_T_259::<Object>(direct_handle_Object(
                internal_Cast_T_SourceLocation_520_82c5b::<MaybeObject>(object, SourceLocation::CurrentIfDebug()),
                isolate,
            ));
            this.reference_type_ = heap_object_reference_type::STRONG;
        }
        this
    }

    #[inline]
    pub unsafe fn new_Weak_CodeWrapper(
        object: internal_Tagged_91371<Weak<CodeWrapper>>,
        isolate: *mut Isolate,
    ) -> Self {
        let mut this = Self { reference_type_: 0, handle_: MaybeDirectHandle::<Object>::new() };
        this.handle_ =
            MaybeDirectHandle::<Object>::new_T_259::<CodeWrapper>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
                CodeWrapper,
            >(
                MakeStrong::<CodeWrapper>(object), isolate
            ));
        this.reference_type_ = heap_object_reference_type::WEAK;
        this
    }

    #[inline]
    pub unsafe fn new_Tagged_Object(
        object: Tagged_Object,
        reference_type: HeapObjectReferenceType,
        isolate: *mut Isolate,
    ) -> Self {
        Self {
            reference_type_: reference_type,
            handle_: MaybeDirectHandle::<Object>::new_Tagged_Object(object, isolate),
        }
    }

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new_MaybeObjectHandle(object: MaybeObjectHandle) -> Self {
        Self {
            reference_type_: object.reference_type_,
            handle_: MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(object.handle_),
        }
    }

    #[inline]
    pub unsafe fn Weak_Tagged_Object(object: Tagged_Object, isolate: *mut Isolate) -> Self {
        Self::new_Tagged_Object(object, heap_object_reference_type::WEAK, isolate)
    }

    #[inline]
    pub unsafe fn is_identical_to(self, other: *const Self) -> bool {
        let mut this_handle = DirectHandle::<Object>::new();
        let mut other_handle = DirectHandle::<Object>::new();
        self.reference_type_ == (*other).reference_type_
            && self.handle_.internal_ToHandle_T_const_282_87837(&raw mut this_handle)
                == (*other).handle_.internal_ToHandle_T_const_282_87837(&raw mut other_handle)
            && this_handle.is_identical_to_711::<Object>(other_handle)
    }

    #[inline]
    pub unsafe fn op_deref(self) -> Tagged_MaybeObject {
        if self.reference_type_ == heap_object_reference_type::WEAK {
            Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObjectReference(
                internal_Cast_Tagged_Object_SourceLocation_520_3f0e3::<HeapObject, Weak<HeapObject>>(
                    self.handle_.ToHandleChecked().internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                ),
            ))
        } else {
            Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(
                self.handle_.ToHandleChecked().internal_op_deref_const_1a7e3(),
            )
        }
    }
}

#[inline(always)]
pub unsafe fn indirect_handle_String_(
    maybe_handle: MaybeDirectHandle<String_>,
    isolate: *mut Isolate,
) -> MaybeHandle<String_> {
    maybe_handle.handle_
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullMaybeHandleType {
    pub _empty: u8,
}

pub const kNullMaybeHandle: NullMaybeHandleType = NullMaybeHandleType { _empty: 0 };

pub static kNullMaybeHandle_: rt::Const<NullMaybeHandleType> = rt::Const::new(kNullMaybeHandle);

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

pub type MaybeHandle_Union_ByteArray_FixedArray = MaybeHandle<internal_Union_e13b5<ByteArray, FixedArray>>;

pub type MaybeHandle_3b26 = MaybeHandle<internal_Union_e13b5<BytecodeArray, InterpreterData>>;

pub type MaybeHandle_JSPrototype = MaybeHandle<internal_Union_e13b5<JSReceiver, Null>>;

pub type MaybeHandle_f728 = MaybeHandle<internal_Union_e13b5<JSTemporalZonedDateTime, Null>>;

pub type MaybeHandle_Union_Smi_Cell = MaybeHandle<internal_Union_e13b5<Smi, Cell>>;

pub type MaybeHandle_Number = MaybeHandle<internal_Union_e13b5<Smi, HeapNumber>>;

pub type MaybeHandle_0424 =
    MaybeHandle<internal_Union_e13b5<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>>;

/// A handle which contains a potentially weak pointer. Keeps it alive (strongly)
/// while the MaybeObjectHandle is alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeObjectHandle {
    pub reference_type_: HeapObjectReferenceType,
    pub handle_: MaybeHandle<Object>,
}

impl MaybeObjectHandle {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { reference_type_: heap_object_reference_type::STRONG, handle_: MaybeHandle::<Object>::new() }
    }

    #[inline]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle<T> {
    pub handle_: MaybeHandle<T>,
    pub _of: std::marker::PhantomData<T>,
}

pub type MaybeDirectHandle_Union_ByteArray_FixedArray = MaybeDirectHandle<internal_Union_e13b5<ByteArray, FixedArray>>;

pub type MaybeDirectHandle_JSPrototype = MaybeDirectHandle<internal_Union_e13b5<JSReceiver, Null>>;

pub type MaybeDirectHandle_cb1e = MaybeDirectHandle<internal_Union_e13b5<JSTemporalZonedDateTime, Null>>;

pub type MaybeDirectHandle_Union_Smi_Cell = MaybeDirectHandle<internal_Union_e13b5<Smi, Cell>>;

pub type MaybeDirectHandle_Number = MaybeDirectHandle<internal_Union_e13b5<Smi, HeapNumber>>;

impl<T: Copy> MaybeDirectHandle<T> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle::<T>::new(), _of: std::marker::PhantomData } }

    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self {
        Self { handle_: MaybeHandle::<T>::new(), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self {
        Self { handle_: MaybeHandle::<T>::new(), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_T_259<S: Copy>(handle: DirectHandle<S>) -> Self {
        Self { handle_: MaybeHandle::<T>::new_T_39::<S>(handle.handle_), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_T_263<S: Copy>(handle: Handle<S>) -> Self {
        Self { handle_: MaybeHandle::<T>::new_T_39::<S>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_T_267<S: Copy>(handle: MaybeDirectHandle<S>) -> Self {
        Self { handle_: MaybeHandle::<T>::new_T_47::<S>(handle.handle_), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_271_1b3f5(handle: MaybeHandle<T>) -> Self {
        Self { handle_: handle, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_271_572d7<S: Copy>(handle: MaybeHandle<S>) -> Self {
        Self { handle_: MaybeHandle::<T>::new_T_47::<S>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle<T> {
        DirectHandle::<T>::internal_new_T_674_f08ef(self.handle_.ToHandleChecked())
    }

    #[inline(always)]
    pub unsafe fn internal_ToHandle_T_const_282_87837(self, out: *mut DirectHandle<T>) -> bool {
        self.handle_.internal_ToHandle_T_const_35_257d1(out)
    }

    #[inline(always)]
    pub unsafe fn internal_ToHandle_T_const_282_02e1b<S: Copy>(self, out: *mut DirectHandle<S>) -> bool {
        self.handle_.internal_ToHandle_T_const_35_89ab9::<S>(out)
    }

    /// Adapter methods to make error handling macros like
    /// ASSIGN_RETURN_ON_EXCEPTION work with MaybeDirectHandles.
    #[inline(always)]
    pub unsafe fn internal_To_T_const_289_0bbc7(self, out: *mut DirectHandle<T>) -> bool {
        self.internal_ToHandle_T_const_282_87837(out)
    }

    #[inline(always)]
    pub unsafe fn internal_To_T_const_289_76f8d<S: Copy>(self, out: *mut DirectHandle<S>) -> bool {
        self.internal_ToHandle_T_const_282_02e1b::<S>(out)
    }

    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.is_null() }

    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle<FixedArray> {
    #[inline(always)]
    pub unsafe fn new_Tagged_FixedArray(
        object: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        isolate: *mut Isolate,
    ) -> Self {
        Self { handle_: MaybeHandle::<FixedArray>::new_T_Isolate_ptr(object, isolate), _of: std::marker::PhantomData }
    }
}

impl MaybeDirectHandle<Object> {
    #[inline(always)]
    pub unsafe fn new_Tagged_Object(object: Tagged_Object, isolate: *mut Isolate) -> Self {
        Self { handle_: MaybeHandle::<Object>::new_Tagged_Object(object, isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn Assert(self) {}

    #[inline(always)]
    pub unsafe fn Check(self) { self.handle_.Check(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeObjectDirectHandle {
    pub reference_type_: HeapObjectReferenceType,
    pub handle_: MaybeDirectHandle<Object>,
}

impl MaybeObjectDirectHandle {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { reference_type_: heap_object_reference_type::STRONG, handle_: MaybeDirectHandle::<Object>::new() }
    }

    #[inline]
    pub unsafe fn new_DirectHandle_Object(object: DirectHandle<Object>) -> Self {
        Self {
            reference_type_: heap_object_reference_type::STRONG,
            handle_: MaybeDirectHandle::<Object>::new_T_259::<Object>(object),
        }
    }

    #[inline]
    pub unsafe fn Weak(object: DirectHandle<Object>) -> Self {
        Self::new_DirectHandle_Object_HeapObjectReferenceType(object, heap_object_reference_type::WEAK)
    }

    #[inline]
    pub unsafe fn object(self) -> DirectHandle<Object> { self.handle_.ToHandleChecked() }

    #[inline]
    pub unsafe fn is_null(self) -> bool { self.handle_.is_null() }

    #[inline]
    pub unsafe fn reference_type(self) -> HeapObjectReferenceType { self.reference_type_ }

    #[inline]
    pub unsafe fn new_DirectHandle_Object_HeapObjectReferenceType(
        object: DirectHandle<Object>,
        reference_type: HeapObjectReferenceType,
    ) -> Self {
        Self { reference_type_: reference_type, handle_: MaybeDirectHandle::<Object>::new_T_259::<Object>(object) }
    }
}
