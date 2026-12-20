// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/debug-helper-internal.cc, tools/debug_helper/debug-helper-internal.h

use crate::gen_::torque_generated::class_debug_readers::{TqObjectVisitor, TqObjectVisitor_vtable};
use crate::include::v8_internal::kPtrComprCageReservationSize;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8, string};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::copies::lib::__vector::vector::vector_const_i8_ptr;
use crate::src::init::isolate_group::IsolateGroup_BasePageTableEntry;
use crate::src::objects::instance_type::InstanceType;
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_module::AddressType;
use crate::tools::debug_helper::copies::lib::__vector::vector::{
    vector_ObjectProperty_ptr, vector_StructProperty_ptr, vector_unique_ptr_ObjectProperty,
    vector_unique_ptr_StructProperty,
};
use crate::tools::debug_helper::copies::lib::tuple::tuple_usize_isize_isize;
use crate::tools::debug_helper::debug_helper::{
    MemoryAccessResult, PropertyKind, TypeCheckResult, memory_access_result, property_kind,
};

pub unsafe fn IsPointerCompressed(address: usize) -> bool { address < kPtrComprCageReservationSize }

pub unsafe fn EnsureDecompressed(address: usize, any_uncompressed_ptr: usize) -> usize {
    if !IsPointerCompressed(address) {
        return address;
    }
    let base = V8HeapCompressionScheme::GetPtrComprCageBaseAddress(any_uncompressed_ptr);
    if base != V8HeapCompressionScheme::base() {
        V8HeapCompressionScheme::InitBase(base);
    }
    // TODO(v8:11880): ExternalCodeCompressionScheme might be needed here for
    // decompressing Code pointers from external code space.
    V8HeapCompressionScheme::DecompressTagged(address as u32)
}

pub unsafe fn GetArrayKind(mem_result: MemoryAccessResult) -> PropertyKind {
    let mut indexed_field_kind: PropertyKind = 0;
    match mem_result {
        memory_access_result::kOk => {
            indexed_field_kind = property_kind::kArrayOfKnownSize;
        }
        memory_access_result::kAddressNotValid => {
            indexed_field_kind = property_kind::kArrayOfUnknownSizeDueToInvalidMemory;
        }
        _ => {
            indexed_field_kind = property_kind::kArrayOfUnknownSizeDueToValidButInaccessibleMemory;
        }
    }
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

// A value that was read from the debuggee's memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct debug_helper_internal_Value_u16_76bb2 {
    pub validity: MemoryAccessResult,
    pub value: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_i8 {
    pub validity: MemoryAccessResult,
    pub value: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_const_CanonicalSig_ptr {
    pub validity: MemoryAccessResult,
    pub value: *const CanonicalSig,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_f64 {
    pub validity: MemoryAccessResult,
    pub value: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_i32 {
    pub validity: MemoryAccessResult,
    pub value: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_isize {
    pub validity: MemoryAccessResult,
    pub value: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_i16 {
    pub validity: MemoryAccessResult,
    pub value: i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_tuple_usize_isize_isize {
    pub validity: MemoryAccessResult,
    pub value: tuple_usize_isize_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_u8 {
    pub validity: MemoryAccessResult,
    pub value: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_u32 {
    pub validity: MemoryAccessResult,
    pub value: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_usize {
    pub validity: MemoryAccessResult,
    pub value: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct debug_helper_internal_Value_u16_f457f {
    pub validity: MemoryAccessResult,
    pub value: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_InstanceType {
    pub validity: MemoryAccessResult,
    pub value: InstanceType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_BasePageTableEntry {
    pub validity: MemoryAccessResult,
    pub value: IsolateGroup_BasePageTableEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_AddressType {
    pub validity: MemoryAccessResult,
    pub value: AddressType,
}

// Internal version of API class v8::debug_helper::PropertyBase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyBase {
    pub name_: string,
    pub type_: string,
}

impl PropertyBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).type_);
        string::dtor(&raw mut (*this).name_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *mut string, type_: *mut string) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).name_, name);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).type_, type_);
    }

    #[inline]
    pub unsafe fn SetFieldsOnPublicView(
        this: *mut Self,
        public_view: *mut crate::tools::debug_helper::debug_helper::PropertyBase,
    ) {
        (*public_view).name = string::c_str(&raw const (*this).name_);
        (*public_view).type_ = string::c_str(&raw const (*this).type_);
    }
}

// Internal version of API class v8::debug_helper::StructProperty.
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
        name: *mut string,
        type_: *mut string,
        offset: usize,
        num_bits: u8,
        shift_bits: u8,
    ) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::__Cr_ctor_string_ref_c350e(t_1.p(), name);
            PropertyBase::ctor(this as *mut PropertyBase, t_1.live(), {
                string::__Cr_ctor_string_ref_c350e(t_2.p(), type_);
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

// Internal version of API class v8::debug_helper::ObjectProperty.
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
        vector_StructProperty_ptr::dtor(&raw mut (*this).struct_fields_raw_);
        vector_unique_ptr_StructProperty::dtor(&raw mut (*this).struct_fields_);
        PropertyBase::dtor(this as *mut PropertyBase);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        name: *mut string,
        type_: *mut string,
        address: usize,
        num_values: usize,
        size: usize,
        struct_fields: *mut vector_unique_ptr_StructProperty,
        kind: PropertyKind,
    ) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::__Cr_ctor_string_ref_c350e(t_1.p(), name);
            PropertyBase::ctor(this as *mut PropertyBase, t_1.live(), {
                string::__Cr_ctor_string_ref_c350e(t_2.p(), type_);
                t_2.live()
            });
        }
        (*this).address_ = address;
        (*this).num_values_ = num_values;
        (*this).size_ = size;
        (*this).struct_fields_ =
            vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(struct_fields);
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
        vector_StructProperty_ptr::clear(&raw mut (*this).struct_fields_raw_);
        for property in rt::each(
            vector_unique_ptr_StructProperty::begin(&raw mut (*this).struct_fields_).__i_,
            vector_unique_ptr_StructProperty::end(&raw mut (*this).struct_fields_).__i_,
        ) {
            vector_StructProperty_ptr::push_back(
                &raw mut (*this).struct_fields_raw_,
                &mut StructProperty::GetPublicView((*property).op_arrow()),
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
    // Back reference for cleanup.
    pub base: *mut ObjectPropertiesResult,
}

// Internal version of API class v8::debug_helper::ObjectPropertiesResult.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPropertiesResult {
    pub type_check_result_: TypeCheckResult,
    pub brief_: string,
    pub type_: string,
    pub properties_: vector_unique_ptr_ObjectProperty,
    pub guessed_types_: vector_string,
    pub public_view_: ObjectPropertiesResultExtended,
    pub properties_raw_: vector_ObjectProperty_ptr,
    pub guessed_types_raw_: vector_const_i8_ptr,
}

impl ObjectPropertiesResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_const_i8_ptr::dtor(&raw mut (*this).guessed_types_raw_);
        vector_ObjectProperty_ptr::dtor(&raw mut (*this).properties_raw_);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).guessed_types_);
        vector_unique_ptr_ObjectProperty::dtor(&raw mut (*this).properties_);
        string::dtor(&raw mut (*this).type_);
        string::dtor(&raw mut (*this).brief_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, type_check_result: TypeCheckResult, brief: *mut string, type_: *mut string) {
        (*this).type_check_result_ = type_check_result;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).brief_, brief);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).type_, type_);
        (*this).properties_ = vector_unique_ptr_ObjectProperty::new();
        (*this).guessed_types_ = vector_string::__Cr_new_5aa64();
        (*this).properties_raw_ = vector_ObjectProperty_ptr::new();
        (*this).guessed_types_raw_ = vector_const_i8_ptr::new();
    }

    #[inline]
    pub unsafe fn ctor_vector_unique_ptr_ObjectProperty(
        this: *mut Self,
        type_check_result: TypeCheckResult,
        brief: *mut string,
        type_: *mut string,
        properties: *mut vector_unique_ptr_ObjectProperty,
        guessed_types: *mut vector_string,
    ) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::__Cr_ctor_string_ref_366d5(t_1.p(), brief);
            Self::ctor(this, type_check_result, t_1.live(), {
                string::__Cr_ctor_string_ref_366d5(t_2.p(), type_);
                t_2.live()
            });
        }
        vector_unique_ptr_ObjectProperty::op_assign(&raw mut (*this).properties_, properties);
        vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*this).guessed_types_, guessed_types);
    }

    #[inline]
    pub unsafe fn Prepend(this: *mut Self, prefix: *const i8) {
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8(t_1.p(), prefix, &raw const (*this).brief_);
            string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).brief_, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetPublicView(
        this: *mut Self,
    ) -> *mut crate::tools::debug_helper::debug_helper::ObjectPropertiesResult {
        (*this).public_view_.base_.type_check_result = (*this).type_check_result_;
        (*this).public_view_.base_.brief = string::c_str(&raw const (*this).brief_);
        (*this).public_view_.base_.type_ = string::c_str(&raw const (*this).type_);
        (*this).public_view_.base_.num_properties =
            vector_unique_ptr_ObjectProperty::size(&raw const (*this).properties_);
        vector_ObjectProperty_ptr::clear(&raw mut (*this).properties_raw_);
        for property in rt::each(
            vector_unique_ptr_ObjectProperty::begin(&raw mut (*this).properties_).__i_,
            vector_unique_ptr_ObjectProperty::end(&raw mut (*this).properties_).__i_,
        ) {
            vector_ObjectProperty_ptr::push_back(
                &raw mut (*this).properties_raw_,
                &mut ObjectProperty::GetPublicView((*property).op_arrow()),
            );
        }
        (*this).public_view_.base_.properties = vector_ObjectProperty_ptr::data(&raw mut (*this).properties_raw_);
        (*this).public_view_.base_.num_guessed_types =
            vector_string::__Cr_size_const_b1cb9(&raw const (*this).guessed_types_);
        vector_const_i8_ptr::clear(&raw mut (*this).guessed_types_raw_);
        for guess in rt::each(
            vector_string::__Cr_begin_03773(&raw mut (*this).guessed_types_).__i_,
            vector_string::__Cr_end_a9b74(&raw mut (*this).guessed_types_).__i_,
        ) {
            vector_const_i8_ptr::__Cr_push_back_i8_ptr_ref_1e36c(
                &raw mut (*this).guessed_types_raw_,
                &mut string::c_str(guess),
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
    // Back reference for cleanup.
    pub base: *mut StackFrameResult,
}

// Internal version of API class v8::debug_helper::StackFrameResult.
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
        vector_ObjectProperty_ptr::dtor(&raw mut (*this).properties_raw_);
        vector_unique_ptr_ObjectProperty::dtor(&raw mut (*this).properties_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, properties: *mut vector_unique_ptr_ObjectProperty) {
        (*this).properties_ = vector_unique_ptr_ObjectProperty::new();
        (*this).properties_raw_ = vector_ObjectProperty_ptr::new();
        vector_unique_ptr_ObjectProperty::op_assign(&raw mut (*this).properties_, properties);
    }

    #[inline]
    pub unsafe fn GetPublicView(this: *mut Self) -> *mut crate::tools::debug_helper::debug_helper::StackFrameResult {
        (*this).public_view_.base_.num_properties =
            vector_unique_ptr_ObjectProperty::size(&raw const (*this).properties_);
        vector_ObjectProperty_ptr::clear(&raw mut (*this).properties_raw_);
        for property in rt::each(
            vector_unique_ptr_ObjectProperty::begin(&raw mut (*this).properties_).__i_,
            vector_unique_ptr_ObjectProperty::end(&raw mut (*this).properties_).__i_,
        ) {
            vector_ObjectProperty_ptr::push_back(
                &raw mut (*this).properties_raw_,
                &mut ObjectProperty::GetPublicView((*property).op_arrow()),
            );
        }
        (*this).public_view_.base_.properties = vector_ObjectProperty_ptr::data(&raw mut (*this).properties_raw_);
        (*this).public_view_.base = this;
        &raw mut (*this).public_view_ as *mut crate::tools::debug_helper::debug_helper::StackFrameResult
    }
}

pub static TqObject_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal21debug_helper_internal8TqObjectE"));

// Base class representing a V8 object in the debuggee's address space.
// Subclasses for specific object types are generated by the Torque compiler.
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

// A helpful template so that generated code can be sure that a string type name
// actually resolves to a type, by repeating the name as the template parameter
// and the value.
pub unsafe fn CheckTypeName_bool(name: *const i8) -> *const i8 { name }

pub unsafe fn debug_helper_internal_CheckTypeName_u16_i8_ptr_222_5ca48(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_i8(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_const_CanonicalSig_ptr(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_f64(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_i32(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_i16(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_u8(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_u32(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_usize(name: *const i8) -> *const i8 { name }

pub unsafe fn debug_helper_internal_CheckTypeName_u16_i8_ptr_222_2e250(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_ModuleImportPhase(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_PromiseState(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_SideEffectType(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_BailoutReason(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_CachedTieringDecision(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_FastIterableState(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_DisposableStackState(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_ElementsKind(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_ExtendedMapKind(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_FunctionKind(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_FunctionSyntaxKind(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_InstanceType(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_DateTimeStyle(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_HourCycle(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_Fallback(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_LanguageDisplay(name: *const i8) -> *const i8 { name }

pub unsafe fn debug_helper_internal_CheckTypeName_Style_i8_ptr_222_318b5(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_Display(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_FieldStyle(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_Separator(name: *const i8) -> *const i8 { name }

pub unsafe fn debug_helper_internal_CheckTypeName_Style_i8_ptr_222_0f558(name: *const i8) -> *const i8 { name }

pub unsafe fn debug_helper_internal_CheckTypeName_Style_i8_ptr_222_1c73c(name: *const i8) -> *const i8 { name }

pub unsafe fn debug_helper_internal_CheckTypeName_Type_i8_ptr_222_42612(name: *const i8) -> *const i8 { name }

pub unsafe fn debug_helper_internal_CheckTypeName_Type_i8_ptr_222_a4c66(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_Numeric(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_Granularity(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_LanguageMode(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_HashFieldType(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_PrivateSymbolKind(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_PropertyAttributes(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_ScopeType(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_CompilationKind(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_CompilationState(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_Tagged_JSFunction(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_Tagged_Object(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_TaggedMember_String_(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_VariableAllocationInfo(name: *const i8) -> *const i8 { name }

pub unsafe fn CheckTypeName_AddressType(name: *const i8) -> *const i8 { name }
