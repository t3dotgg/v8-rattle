// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/debug-helper-internal.cc, tools/debug_helper/debug-helper-internal.h

use crate::gen_::torque_generated::class_debug_readers::{TqObjectVisitor, TqObjectVisitor_vtable};
use crate::include::v8_internal::kPtrComprCageReservationSize;
use crate::lib::__vector::vector::{
    vector_ObjectProperty_ptr, vector_StructProperty_ptr, vector_const_i8_ptr, vector_string,
    vector_unique_ptr_ObjectProperty, vector_unique_ptr_StructProperty,
};
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::tools::debug_helper::debug_helper::{
    MemoryAccessResult, PropertyKind, TypeCheckResult, memory_access_result, property_kind,
};

/// In ptr-compr builds, returns whether the address looks like a compressed
/// pointer (zero-extended from 32 bits). Otherwise returns false because no
/// pointers can be compressed.
pub unsafe fn IsPointerCompressed(address: usize) -> bool { address < kPtrComprCageReservationSize }

/// If the given address looks like a compressed pointer, returns a decompressed
/// representation of it. Otherwise returns the address unmodified.
pub unsafe fn EnsureDecompressed(address: usize, any_uncompressed_ptr: usize) -> usize {
    if !IsPointerCompressed(address) {
        return address;
    }
    let base = V8HeapCompressionSchemeImpl::<MainCage>::GetPtrComprCageBaseAddress(any_uncompressed_ptr);
    if base != V8HeapCompressionSchemeImpl::<MainCage>::internal_base_690a9() {
        V8HeapCompressionSchemeImpl::<MainCage>::internal_InitBase_usize_1f7b3(base);
    }
    // TODO(v8:11880): ExternalCodeCompressionScheme might be needed here for
    // decompressing Code pointers from external code space.
    V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(address as u32)
}

/// Converts the MemoryAccessResult from attempting to read an array's length
/// into the corresponding PropertyKind for the array.
pub unsafe fn GetArrayKind(mem_result: MemoryAccessResult) -> PropertyKind {
    let indexed_field_kind: PropertyKind = match mem_result {
        memory_access_result::kOk => property_kind::kArrayOfKnownSize,
        memory_access_result::kAddressNotValid => property_kind::kArrayOfUnknownSizeDueToInvalidMemory,
        _ => property_kind::kArrayOfUnknownSizeDueToValidButInaccessibleMemory,
    };
    indexed_field_kind
}

impl TqObject {
    pub unsafe fn GetProperties(
        ret: *mut vector_unique_ptr_ObjectProperty,
        this: *const Self,
        accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    ) {
        *ret = vector_unique_ptr_ObjectProperty::new();
    }

    pub unsafe fn GetName(this: *const Self) -> *const i8 { c"v8::internal::Object".as_ptr() }

    pub unsafe fn Visit(this: *const Self, visitor: *mut TqObjectVisitor) {
        ((**(visitor as *const *const TqObjectVisitor_vtable)).VisitObject)(visitor, this);
    }

    pub unsafe fn IsSuperclassOf(this: *const Self, other: *const Self) -> bool {
        ((**(this as *const *const TqObject_vtable)).GetName)(this)
            != ((**(other as *const *const TqObject_vtable)).GetName)(other)
    }
}

/// A value that was read from the debuggee's memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value<TValue> {
    pub validity: MemoryAccessResult,
    pub value: TValue,
}

/// Internal version of API class v8::debug_helper::PropertyBase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyBase {
    pub name_: basic_string<i8>,
    pub type_: basic_string<i8>,
}

impl PropertyBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).type_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *mut basic_string<i8>, type_: *mut basic_string<i8>) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).name_, name);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).type_, type_);
    }

    #[inline]
    pub unsafe fn SetFieldsOnPublicView(
        this: *mut Self,
        public_view: *mut crate::tools::debug_helper::debug_helper::PropertyBase,
    ) {
        (*public_view).name = <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).name_);
        (*public_view).type_ = <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).type_);
    }
}

/// Internal version of API class v8::debug_helper::StructProperty.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructProperty {
    pub base: PropertyBase,
    pub offset_: usize,
    pub num_bits_: u8,
    pub shift_bits_: u8,
    pub public_view_: crate::tools::debug_helper::debug_helper::StructProperty,
}

impl StructProperty {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PropertyBase::dtor(this as *mut PropertyBase); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        name: *mut basic_string<i8>,
        type_: *mut basic_string<i8>,
        offset: usize,
        num_bits: u8,
        shift_bits: u8,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_1.p(), name);
            PropertyBase::ctor(this as *mut PropertyBase, t_1.live(), {
                <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_2.p(), type_);
                t_2.live()
            });
        }
        (*this).offset_ = offset;
        (*this).num_bits_ = num_bits;
        (*this).shift_bits_ = shift_bits;
    }

    #[inline]
    pub unsafe fn GetPublicView(this: *mut Self) -> *mut crate::tools::debug_helper::debug_helper::StructProperty {
        PropertyBase::SetFieldsOnPublicView(
            this as *mut PropertyBase,
            &raw mut (*this).public_view_ as *mut crate::tools::debug_helper::debug_helper::PropertyBase,
        );
        (*this).public_view_.offset = (*this).offset_;
        (*this).public_view_.num_bits = (*this).num_bits_;
        (*this).public_view_.shift_bits = (*this).shift_bits_;
        &raw mut (*this).public_view_
    }
}

/// Internal version of API class v8::debug_helper::ObjectProperty.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectProperty {
    pub base: PropertyBase,
    pub address_: usize,
    pub num_values_: usize,
    pub size_: usize,
    pub struct_fields_: vector_unique_ptr_StructProperty,
    pub kind_: PropertyKind,
    pub public_view_: crate::tools::debug_helper::debug_helper::ObjectProperty,
    pub struct_fields_raw_: vector_StructProperty_ptr,
}

impl ObjectProperty {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_StructProperty_ptr::__Cr_dtor_6810b(&raw mut (*this).struct_fields_raw_);
        vector_unique_ptr_StructProperty::__Cr_dtor_d36f2(&raw mut (*this).struct_fields_);
        PropertyBase::dtor(this as *mut PropertyBase);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        name: *mut basic_string<i8>,
        type_: *mut basic_string<i8>,
        address: usize,
        num_values: usize,
        size: usize,
        struct_fields: *mut vector_unique_ptr_StructProperty,
        kind: PropertyKind,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_1.p(), name);
            PropertyBase::ctor(this as *mut PropertyBase, t_1.live(), {
                <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_2.p(), type_);
                t_2.live()
            });
        }
        (*this).address_ = address;
        (*this).num_values_ = num_values;
        (*this).size_ = size;
        (*this).struct_fields_ = vector_unique_ptr_StructProperty::__Cr_new_T_8c437(struct_fields);
        (*this).kind_ = kind;
        (*this).struct_fields_raw_ = vector_StructProperty_ptr::new();
    }

    #[inline]
    pub unsafe fn GetPublicView(this: *mut Self) -> *mut crate::tools::debug_helper::debug_helper::ObjectProperty {
        PropertyBase::SetFieldsOnPublicView(
            this as *mut PropertyBase,
            &raw mut (*this).public_view_ as *mut crate::tools::debug_helper::debug_helper::PropertyBase,
        );
        (*this).public_view_.address = (*this).address_;
        (*this).public_view_.num_values = (*this).num_values_;
        (*this).public_view_.size = (*this).size_;
        (*this).public_view_.num_struct_fields =
            vector_unique_ptr_StructProperty::size(&raw const (*this).struct_fields_);
        vector_StructProperty_ptr::__Cr_clear_b473f(&raw mut (*this).struct_fields_raw_);
        for property in rt::each(
            vector_unique_ptr_StructProperty::begin(&raw mut (*this).struct_fields_).__i_,
            vector_unique_ptr_StructProperty::end(&raw mut (*this).struct_fields_).__i_,
        ) {
            vector_StructProperty_ptr::__Cr_push_back_T_780bf(
                &raw mut (*this).struct_fields_raw_,
                StructProperty::GetPublicView((*property).op_arrow()),
            );
        }
        (*this).public_view_.struct_fields = vector_StructProperty_ptr::data(&raw mut (*this).struct_fields_raw_);
        (*this).public_view_.kind = (*this).kind_;
        &raw mut (*this).public_view_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPropertiesResultExtended {
    pub base_: crate::tools::debug_helper::debug_helper::ObjectPropertiesResult,
    /// Back reference for cleanup.
    pub base: *mut ObjectPropertiesResult,
}

/// Internal version of API class v8::debug_helper::ObjectPropertiesResult.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPropertiesResult {
    pub type_check_result_: TypeCheckResult,
    pub brief_: basic_string<i8>,
    pub type_: basic_string<i8>,
    pub properties_: vector_unique_ptr_ObjectProperty,
    pub guessed_types_: vector_string,
    pub public_view_: ObjectPropertiesResultExtended,
    pub properties_raw_: vector_ObjectProperty_ptr,
    pub guessed_types_raw_: vector_const_i8_ptr,
}

impl ObjectPropertiesResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_const_i8_ptr::__Cr_dtor_6810b(&raw mut (*this).guessed_types_raw_);
        vector_ObjectProperty_ptr::__Cr_dtor_6810b(&raw mut (*this).properties_raw_);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).guessed_types_);
        vector_unique_ptr_ObjectProperty::__Cr_dtor_fd458(&raw mut (*this).properties_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).type_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).brief_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        type_check_result: TypeCheckResult,
        brief: *mut basic_string<i8>,
        type_: *mut basic_string<i8>,
    ) {
        (*this).type_check_result_ = type_check_result;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).brief_, brief);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).type_, type_);
        (*this).properties_ = vector_unique_ptr_ObjectProperty::new();
        (*this).guessed_types_ = vector_string::new();
        (*this).properties_raw_ = vector_ObjectProperty_ptr::new();
        (*this).guessed_types_raw_ = vector_const_i8_ptr::new();
    }

    #[inline]
    pub unsafe fn ctor_vector_unique_ptr_ObjectProperty(
        this: *mut Self,
        type_check_result: TypeCheckResult,
        brief: *mut basic_string<i8>,
        type_: *mut basic_string<i8>,
        properties: *mut vector_unique_ptr_ObjectProperty,
        guessed_types: *mut vector_string,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), brief);
            Self::ctor(this, type_check_result, t_1.live(), {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), type_);
                t_2.live()
            });
        }
        vector_unique_ptr_ObjectProperty::op_assign_vector_unique_ptr_ObjectProperty_ref(
            &raw mut (*this).properties_,
            properties,
        );
        vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*this).guessed_types_, guessed_types);
    }

    #[inline]
    pub unsafe fn Prepend(this: *mut Self, prefix: *const i8) {
        {
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_1.p(), prefix, &raw const (*this).brief_);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).brief_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn GetPublicView(
        this: *mut Self,
    ) -> *mut crate::tools::debug_helper::debug_helper::ObjectPropertiesResult {
        (*this).public_view_.base_.type_check_result = (*this).type_check_result_;
        (*this).public_view_.base_.brief = <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).brief_);
        (*this).public_view_.base_.type_ = <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).type_);
        (*this).public_view_.base_.num_properties =
            vector_unique_ptr_ObjectProperty::size(&raw const (*this).properties_);
        vector_ObjectProperty_ptr::__Cr_clear_b473f(&raw mut (*this).properties_raw_);
        for property in rt::each(
            vector_unique_ptr_ObjectProperty::begin(&raw mut (*this).properties_).__i_,
            vector_unique_ptr_ObjectProperty::end(&raw mut (*this).properties_).__i_,
        ) {
            vector_ObjectProperty_ptr::__Cr_push_back_T_780bf(
                &raw mut (*this).properties_raw_,
                ObjectProperty::GetPublicView((*property).op_arrow()),
            );
        }
        (*this).public_view_.base_.properties = vector_ObjectProperty_ptr::data(&raw mut (*this).properties_raw_);
        (*this).public_view_.base_.num_guessed_types = vector_string::size(&raw const (*this).guessed_types_);
        vector_const_i8_ptr::__Cr_clear_b473f(&raw mut (*this).guessed_types_raw_);
        for guess in rt::each(
            vector_string::begin(&raw mut (*this).guessed_types_).__i_,
            vector_string::end(&raw mut (*this).guessed_types_).__i_,
        ) {
            vector_const_i8_ptr::__Cr_push_back_T_780bf(
                &raw mut (*this).guessed_types_raw_,
                <basic_string<i8>>::__Cr_c_str_const_e0295(guess),
            );
        }
        (*this).public_view_.base_.guessed_types = vector_const_i8_ptr::data(&raw mut (*this).guessed_types_raw_);
        (*this).public_view_.base = this;
        &raw mut (*this).public_view_ as *mut crate::tools::debug_helper::debug_helper::ObjectPropertiesResult
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameResultExtended {
    pub base_: crate::tools::debug_helper::debug_helper::StackFrameResult,
    /// Back reference for cleanup.
    pub base: *mut StackFrameResult,
}

/// Internal version of API class v8::debug_helper::StackFrameResult.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameResult {
    pub properties_: vector_unique_ptr_ObjectProperty,
    pub public_view_: StackFrameResultExtended,
    pub properties_raw_: vector_ObjectProperty_ptr,
}

impl StackFrameResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ObjectProperty_ptr::__Cr_dtor_6810b(&raw mut (*this).properties_raw_);
        vector_unique_ptr_ObjectProperty::__Cr_dtor_fd458(&raw mut (*this).properties_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, properties: *mut vector_unique_ptr_ObjectProperty) {
        (*this).properties_ = vector_unique_ptr_ObjectProperty::new();
        (*this).properties_raw_ = vector_ObjectProperty_ptr::new();
        vector_unique_ptr_ObjectProperty::op_assign_vector_unique_ptr_ObjectProperty_ref(
            &raw mut (*this).properties_,
            properties,
        );
    }

    #[inline]
    pub unsafe fn GetPublicView(this: *mut Self) -> *mut crate::tools::debug_helper::debug_helper::StackFrameResult {
        (*this).public_view_.base_.num_properties =
            vector_unique_ptr_ObjectProperty::size(&raw const (*this).properties_);
        vector_ObjectProperty_ptr::__Cr_clear_b473f(&raw mut (*this).properties_raw_);
        for property in rt::each(
            vector_unique_ptr_ObjectProperty::begin(&raw mut (*this).properties_).__i_,
            vector_unique_ptr_ObjectProperty::end(&raw mut (*this).properties_).__i_,
        ) {
            vector_ObjectProperty_ptr::__Cr_push_back_T_780bf(
                &raw mut (*this).properties_raw_,
                ObjectProperty::GetPublicView((*property).op_arrow()),
            );
        }
        (*this).public_view_.base_.properties = vector_ObjectProperty_ptr::data(&raw mut (*this).properties_raw_);
        (*this).public_view_.base = this;
        &raw mut (*this).public_view_ as *mut crate::tools::debug_helper::debug_helper::StackFrameResult
    }
}

pub static TqObject_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal21debug_helper_internal8TqObjectE"));

/// Base class representing a V8 object in the debuggee's address space.
/// Subclasses for specific object types are generated by the Torque compiler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TqObject_vtable {
    pub destroy: unsafe fn(*mut TqObject),
    pub delete: unsafe fn(*mut TqObject),
    pub GetProperties: unsafe fn(
        *mut vector_unique_ptr_ObjectProperty,
        *const TqObject,
        Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    ),
    pub GetName: unsafe fn(*const TqObject) -> *const i8,
    pub Visit: unsafe fn(*const TqObject, *mut TqObjectVisitor),
    pub IsSuperclassOf: unsafe fn(*const TqObject, *const TqObject) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TqObject {
    pub vptr: *const rt::Table,
    pub address_: usize,
}

pub static TqObject_VTABLE: rt::Const<(rt::VTable<TqObject_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TqObject_TYPE_INFO.p(),
    slots: TqObject_vtable {
        destroy: TqObject::dtor,
        delete: |p0| unsafe {
            TqObject::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetProperties: TqObject::GetProperties,
        GetName: TqObject::GetName,
        Visit: TqObject::Visit,
        IsSuperclassOf: TqObject::IsSuperclassOf,
    },
},));

impl TqObject {
    #[inline]
    pub unsafe fn new(address: usize) -> Self {
        Self { vptr: &raw const TqObject_VTABLE.0.0.slots as *const rt::Table, address_: address }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}
