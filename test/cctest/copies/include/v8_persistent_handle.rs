// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-persistent-handle.h

use crate::include::v8_container::{Array, Map};
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{HandleHelper, Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    Local_Array, Local_Function, Local_Map, Local_Object, Local_ObjectTemplate, Local_String_, v8_Local_Script_c65f6,
};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{
    Global_Object, Global_String_, Global_Value, PersistentBase_Function, PersistentBase_Object,
    PersistentBase_ObjectTemplate, PersistentBase_String_, PersistentBase_Value, Persistent_ObjectTemplate,
    v8_PersistentBase_Script_834a7,
};
use crate::include::v8_weak_callback_info::{WeakCallbackInfo_void, WeakCallbackType};
use crate::src::api::api::{ClearWeak, DisposeGlobal, GlobalizeReference, MakeWeak_usize_ptr, MoveGlobalReference};
use crate::test_::cctest::copies::include::v8_weak_callback_info::{
    WeakCallbackInfo_FlagAndPersistent, WeakCallbackInfo_Persistent_Object, WeakCallbackInfo_TwoPassCallbackData,
    WeakCallbackInfo_WeakCallbackDataType, WeakCallbackInfo_WeakData, WeakCallbackInfo_ac86,
};
use crate::test_::cctest::test_api::{
    FlagAndPersistent, PhantomStdMapTraits_i32_Object_WeakCallbackDataType, TwoPassCallbackData,
    WeakCallCounterAndPersistent_Value,
};
use crate::test_::cctest::test_heap_profiler::TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData;
use crate::test_::shared::copies::include::v8_persistent_handle::{Persistent_Object, Persistent_String_};

// *
// An object reference that is independent of any handle scope.  Where
// a Local handle only lives as long as the HandleScope in which it was
// allocated, a PersistentBase handle remains valid until it is explicitly
// disposed using Reset().
//
// A persistent handle contains a reference to a storage cell within
// the V8 engine which holds an object value and which is updated by
// the garbage collector whenever the object is moved.  A new storage
// cell can be created using the constructor or PersistentBase::Reset and
// existing handles can be disposed using PersistentBase::Reset.
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_Array {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_Map {
    pub base: IndirectHandleBase,
}

impl PersistentBase_Array {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Array {
        Local_Array::New_PersistentBase_Array_ref(isolate, this)
    }
}

impl PersistentBase_Map {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Map {
        Local_Map::New_PersistentBase_Map_ref(isolate, this)
    }
}

impl PersistentBase_String_ {
    #[inline(always)]
    pub unsafe fn op_eq_String__PersistentBase_String__ref(this: *const Self, that: *const Self) -> bool {
        HandleHelper::EqualHandles_28ea(this, that)
    }
}

impl PersistentBase_Function {
    #[inline(always)]
    pub unsafe fn op_eq_Function(this: *const Self, that: *const Local_Function) -> bool {
        HandleHelper::EqualHandles_ab3d(this, that)
    }
}

impl PersistentBase_Object {
    #[inline(always)]
    pub unsafe fn op_eq_Object(this: *const Self, that: *const Local_Object) -> bool {
        HandleHelper::EqualHandles_69c2(this, that)
    }
}

impl PersistentBase_String_ {
    #[inline(always)]
    pub unsafe fn op_eq_String_(this: *const Self, that: *const Local_String_) -> bool {
        HandleHelper::EqualHandles_53e9(this, that)
    }

    #[inline(always)]
    pub unsafe fn op_ne_String__PersistentBase_String__ref(this: *const Self, that: *const Self) -> bool {
        !Self::op_eq_String__PersistentBase_String__ref(this, that)
    }

    #[inline(always)]
    pub unsafe fn op_ne_String_(this: *const Self, that: *const Local_String_) -> bool {
        !Self::op_eq_String_(this, that)
    }
}

impl PersistentBase_Array {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: IndirectHandleBase::new_usize_ptr(location) } }
}

impl PersistentBase_Map {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: IndirectHandleBase::new_usize_ptr(location) } }
}

// *
// Default traits for Persistent. This class does not allow
// use of the copy constructor or assignment operator.
// At present kResetInDestructor is not set, but that will change in a future
// version.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonCopyablePersistentTraits_Array {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonCopyablePersistentTraits_Script {
    pub _empty: u8,
}

impl NonCopyablePersistentTraits_Array {
    pub const kResetInDestructor: bool = false;
}

impl NonCopyablePersistentTraits_Script {
    pub const kResetInDestructor: bool = false;
}

// *
// A PersistentBase which allows copy and assignment.
//
// Copy, assignment and destructor behavior is controlled by the traits
// class M.
//
// CAVEAT: Persistent objects do not have proper destruction behavior by default
// and as such will leak the object without explicit clear. Consider using
// `v8::Global` instead which has proper destruction and move semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Persistent_Array {
    pub base: PersistentBase_Array,
}

impl rt::Destroy for Persistent_Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut Persistent_Array) { Persistent_Array::dtor(this) }
}

impl rt::Destroy for Persistent_ObjectTemplate {
    #[inline(always)]
    unsafe fn destroy(this: *mut Persistent_ObjectTemplate) { Persistent_ObjectTemplate::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Persistent_Script {
    pub base: v8_PersistentBase_Script_834a7,
}

impl rt::Destroy for Persistent_Script {
    #[inline(always)]
    unsafe fn destroy(this: *mut Persistent_Script) { Persistent_Script::dtor(this) }
}

impl Persistent_Object {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_Object::new() } }
}

impl Persistent_Array {
    // *
    // Construct a Persistent from a Local with automatic up casting.
    // When the Local is non-empty, a new storage cell is created
    // pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn new_Array(isolate: *mut Isolate, that: Local_Array) -> Self {
        Self {
            base: PersistentBase_Array::new(PersistentBase_Array::New(
                isolate,
                IndirectHandleBase::value_Array_0(&raw const that.base.base),
            )),
        }
    }
}

impl Persistent_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn new_ObjectTemplate(isolate: *mut Isolate, that: Local_ObjectTemplate) -> Self {
        Self {
            base: PersistentBase_ObjectTemplate::new_usize_ptr(PersistentBase_ObjectTemplate::New(
                isolate,
                IndirectHandleBase::value_ObjectTemplate_0(&raw const that.base.base),
            )),
        }
    }
}

impl Persistent_Script {
    #[inline(always)]
    pub unsafe fn new_Script(isolate: *mut Isolate, that: v8_Local_Script_c65f6) -> Self {
        Self {
            base: v8_PersistentBase_Script_834a7::new_usize_ptr(v8_PersistentBase_Script_834a7::New(
                isolate,
                IndirectHandleBase::api_internal_value_Script_0_const_89_101e2(&raw const that.base.base),
            )),
        }
    }
}

impl Persistent_String_ {
    #[inline(always)]
    pub unsafe fn new_String_(isolate: *mut Isolate, that: Local_String_) -> Self {
        Self {
            base: PersistentBase_String_::new_usize_ptr(PersistentBase_String_::New(
                isolate,
                IndirectHandleBase::value_String__0(&raw const that.base.base),
            )),
        }
    }
}

impl Persistent_Array {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if NonCopyablePersistentTraits_Array::kResetInDestructor {
            PersistentBase_Array::Reset(this as *mut PersistentBase_Array);
        }
    }
}

impl Persistent_Script {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if NonCopyablePersistentTraits_Script::kResetInDestructor {
            v8_PersistentBase_Script_834a7::Reset(this as *mut v8_PersistentBase_Script_834a7);
        }
    }
}

// *
// A PersistentBase which has move semantics.
//
// Note: Persistent class hierarchy is subject to future changes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_Map {
    pub base: PersistentBase_Map,
}

impl rt::Destroy for Global_Map {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_Map) { Global_Map::dtor(this) }
}

impl Global_Map {
    // *
    // Construct a Global from a Local with automatic up casting.
    // When the Local is non-empty, a new storage cell is created
    // pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn new_Map(isolate: *mut Isolate, that: Local_Map) -> Self {
        Self {
            base: PersistentBase_Map::new(PersistentBase_Map::New(
                isolate,
                IndirectHandleBase::value_Map_0(&raw const that.base.base),
            )),
        }
    }
}

impl Global_String_ {
    // *
    // Construct a Global from a PersistentBase with automatic up casting.
    // When the Persistent is non-empty, a new storage cell is created
    // pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn new_String__PersistentBase_String__ref(
        isolate: *mut Isolate,
        that: *const PersistentBase_String_,
    ) -> Self {
        Self {
            base: PersistentBase_String_::new_usize_ptr(PersistentBase_String_::New(
                isolate,
                IndirectHandleBase::value_String__0(that as *const IndirectHandleBase),
            )),
        }
    }
}

impl Global_Map {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { PersistentBase_Map::Reset(this as *mut PersistentBase_Map); }
}

impl Global_Object {
    // *
    // Pass allows returning uniques from functions, etc.
    #[inline]
    pub unsafe fn Pass(ret: *mut Self, this: *mut Self) { Self::ctor(ret, this); }
}

impl Global_String_ {
    #[inline]
    pub unsafe fn Pass(ret: *mut Self, this: *mut Self) { Self::ctor(ret, this); }
}

impl Global_Value {
    #[inline]
    pub unsafe fn Pass(ret: *mut Self, this: *mut Self) { Self::ctor(ret, this); }
}

impl PersistentBase_Array {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Array) -> *mut usize {
        if ValueHelper::IsEmpty_Array(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Array(that),
        )
    }
}

impl PersistentBase_Map {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Map) -> *mut usize {
        if ValueHelper::IsEmpty_Map(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Map(that),
        )
    }
}

impl PersistentBase_Object {
    #[inline(always)]
    pub unsafe fn IsWeak(this: *const Self) -> bool {
        if (*this).base.IsEmpty() {
            return false;
        }
        Internals::GetNodeState(*IndirectHandleBase::slot_const(this as *const IndirectHandleBase)) as i32
            == Internals::kNodeStateIsWeakValue
    }
}

impl PersistentBase_Value {
    #[inline(always)]
    pub unsafe fn IsWeak(this: *const Self) -> bool {
        if (*this).base.IsEmpty() {
            return false;
        }
        Internals::GetNodeState(*IndirectHandleBase::slot_const(this as *const IndirectHandleBase)) as i32
            == Internals::kNodeStateIsWeakValue
    }
}

impl PersistentBase_Array {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_Map {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_Object {
    #[inline(always)]
    pub unsafe fn Reset_Function(this: *mut Self, isolate: *mut Isolate, other: *const Local_Function) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_Function::op_deref(other) as *mut Object);
    }

    #[inline(always)]
    pub unsafe fn Reset_Object_PersistentBase_Object_ref(this: *mut Self, isolate: *mut Isolate, other: *const Self) {
        Self::Reset(this);
        if (*other).base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, IndirectHandleBase::value_Object_0(other as *const IndirectHandleBase));
    }

    #[inline(always)]
    pub unsafe fn SetWeak_WeakCallbackDataType(
        this: *mut Self,
        parameter: *mut PhantomStdMapTraits_i32_Object_WeakCallbackDataType,
        callback: Option<unsafe fn(*const WeakCallbackInfo_WeakCallbackDataType)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(
            *IndirectHandleBase::slot(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::bit_cast(callback),
            type_,
        );
    }

    #[inline(always)]
    pub unsafe fn SetWeak_FlagAndPersistent(
        this: *mut Self,
        parameter: *mut FlagAndPersistent,
        callback: Option<unsafe fn(*const WeakCallbackInfo_FlagAndPersistent)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(
            *IndirectHandleBase::slot(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::bit_cast(callback),
            type_,
        );
    }

    #[inline(always)]
    pub unsafe fn SetWeak_WeakData(
        this: *mut Self,
        parameter: *mut TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData,
        callback: Option<unsafe fn(*const WeakCallbackInfo_WeakData)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(
            *IndirectHandleBase::slot(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::bit_cast(callback),
            type_,
        );
    }

    #[inline(always)]
    pub unsafe fn SetWeak_Persistent_Object(
        this: *mut Self,
        parameter: *mut Persistent_Object,
        callback: Option<unsafe fn(*const WeakCallbackInfo_Persistent_Object)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(
            *IndirectHandleBase::slot(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::bit_cast(callback),
            type_,
        );
    }

    #[inline(always)]
    pub unsafe fn SetWeak_void(
        this: *mut Self,
        parameter: *mut rt::c_void,
        callback: Option<unsafe fn(*const WeakCallbackInfo_void)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(*IndirectHandleBase::slot(this as *mut IndirectHandleBase), parameter, callback, type_);
    }
}

impl PersistentBase_String_ {
    #[inline(always)]
    pub unsafe fn SetWeak_TwoPassCallbackData(
        this: *mut Self,
        parameter: *mut TwoPassCallbackData,
        callback: Option<unsafe fn(*const WeakCallbackInfo_TwoPassCallbackData)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(
            *IndirectHandleBase::slot(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::bit_cast(callback),
            type_,
        );
    }
}

impl PersistentBase_Value {
    #[inline(always)]
    pub unsafe fn SetWeak_de57(
        this: *mut Self,
        parameter: *mut WeakCallCounterAndPersistent_Value,
        callback: Option<unsafe fn(*const WeakCallbackInfo_ac86)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(
            *IndirectHandleBase::slot(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::bit_cast(callback),
            type_,
        );
    }

    #[inline(always)]
    pub unsafe fn SetWeak_void(
        this: *mut Self,
        parameter: *mut rt::c_void,
        callback: Option<unsafe fn(*const WeakCallbackInfo_void)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(*IndirectHandleBase::slot(this as *mut IndirectHandleBase), parameter, callback, type_);
    }
}

impl PersistentBase_Object {
    #[inline(always)]
    pub unsafe fn ClearWeak_WeakCallbackDataType(
        this: *mut Self,
    ) -> *mut PhantomStdMapTraits_i32_Object_WeakCallbackDataType {
        ClearWeak(*IndirectHandleBase::slot(this as *mut IndirectHandleBase))
            as *mut PhantomStdMapTraits_i32_Object_WeakCallbackDataType
    }

    #[inline(always)]
    pub unsafe fn ClearWeak_void(this: *mut Self) -> *mut rt::c_void {
        ClearWeak(*IndirectHandleBase::slot(this as *mut IndirectHandleBase))
    }
}

impl PersistentBase_Value {
    #[inline(always)]
    pub unsafe fn ClearWeak_void(this: *mut Self) -> *mut rt::c_void {
        ClearWeak(*IndirectHandleBase::slot(this as *mut IndirectHandleBase))
    }
}

impl PersistentBase_Object {
    #[inline(always)]
    pub unsafe fn SetWrapperClassId(this: *mut Self, class_id: u16) {
        if (*this).base.IsEmpty() {
            return;
        }
        let addr: *mut u8 = (*IndirectHandleBase::slot(this as *mut IndirectHandleBase) as *mut u8)
            .offset(Internals::kNodeClassIdOffset as isize);
        *(addr as *mut u16) = class_id;
    }
}

impl PersistentBase_String_ {
    #[inline(always)]
    pub unsafe fn SetWrapperClassId(this: *mut Self, class_id: u16) {
        if (*this).base.IsEmpty() {
            return;
        }
        let addr: *mut u8 = (*IndirectHandleBase::slot(this as *mut IndirectHandleBase) as *mut u8)
            .offset(Internals::kNodeClassIdOffset as isize);
        *(addr as *mut u16) = class_id;
    }
}

impl PersistentBase_Object {
    #[inline(always)]
    pub unsafe fn WrapperClassId(this: *const Self) -> u16 {
        if (*this).base.IsEmpty() {
            return 0;
        }
        let addr: *mut u8 = (*IndirectHandleBase::slot_const(this as *const IndirectHandleBase) as *mut u8)
            .offset(Internals::kNodeClassIdOffset as isize);
        *(addr as *mut u16)
    }
}

impl Global_String_ {
    #[inline(always)]
    pub unsafe fn op_assign_String_(this: *mut Self, rhs: *mut Self) -> *mut Self {
        if this != rhs {
            PersistentBase_String_::Reset(this as *mut PersistentBase_String_);
            if !(*rhs).base.base.IsEmpty() {
                *IndirectHandleBase::slot(&raw mut (*this).base.base) =
                    *IndirectHandleBase::slot(&raw mut (*rhs).base.base);
                MoveGlobalReference(
                    IndirectHandleBase::slot(&raw mut (*rhs).base.base),
                    IndirectHandleBase::slot(&raw mut (*this).base.base),
                );
                IndirectHandleBase::Clear(&raw mut (*rhs).base.base);
            }
        }
        this
    }
}
