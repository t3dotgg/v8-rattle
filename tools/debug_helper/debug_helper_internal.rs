// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/debug-helper-internal.cc, tools/debug_helper/debug-helper-internal.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::gen_::torque_generated::class_debug_readers::{TqObjectVisitor, TqObjectVisitorVtable};
use crate::include::v8_internal::PTR_COMPR_CAGE_RESERVATION_SIZE;
use crate::lib::string::{add_str, basic_string};
use crate::lib::vector::{
    VectorObjectPropertyPtrAllocator, VectorObjectPropertyUniquePtrAllocator, VectorStrAllocator,
    VectorStringAllocator, VectorStructPropertyPtrAllocator, VectorStructPropertyUniquePtrAllocator,
};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::tools::debug_helper::debug_helper;
use crate::tools::debug_helper::debug_helper::{MemoryAccessResult, PropertyKind, TypeCheckResult};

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
    pub name: basic_string<i8>,
    pub type_: basic_string<i8>,
}

impl PropertyBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).type_);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *mut basic_string<i8>, type_: *mut basic_string<i8>) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).name, name);
        <basic_string<i8>>::construct_copy(&raw mut (*this).type_, type_);
    }

    #[inline]
    pub unsafe fn set_fields_on_public_view(this: *mut Self, public_view: *mut debug_helper::PropertyBase) {
        (*public_view).name = <basic_string<i8>>::c_str(&raw const (*this).name);
        (*public_view).type_ = <basic_string<i8>>::c_str(&raw const (*this).type_);
    }
}

/// Internal version of API class v8::debug_helper::StructProperty.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructProperty {
    pub base: PropertyBase,
    pub offset: usize,
    pub num_bits: u8,
    pub shift_bits: u8,
    pub public_view: debug_helper::StructProperty,
}

impl StructProperty {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PropertyBase::destroy(this as *mut PropertyBase); }
}

impl Destroy<(), (), (), 0, 0, 0> for StructProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StructProperty::destroy(this) }
}

impl StructProperty {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *mut basic_string<i8>,
        type_: *mut basic_string<i8>,
        offset: usize,
        num_bits: u8,
        shift_bits: u8,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_move(t.p(), name);
            PropertyBase::construct(this as *mut PropertyBase, t.live(), {
                <basic_string<i8>>::construct_move(t_2.p(), type_);
                t_2.live()
            });
        }
        (*this).offset = offset;
        (*this).num_bits = num_bits;
        (*this).shift_bits = shift_bits;
    }

    #[inline]
    pub unsafe fn get_public_view(this: *mut Self) -> *mut debug_helper::StructProperty {
        PropertyBase::set_fields_on_public_view(
            this as *mut PropertyBase,
            &raw mut (*this).public_view as *mut debug_helper::PropertyBase,
        );
        (*this).public_view.offset = (*this).offset;
        (*this).public_view.num_bits = (*this).num_bits;
        (*this).public_view.shift_bits = (*this).shift_bits;
        &raw mut (*this).public_view
    }
}

/// Internal version of API class v8::debug_helper::ObjectProperty.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectProperty {
    pub base: PropertyBase,
    pub address: usize,
    pub num_values: usize,
    pub size: usize,
    pub struct_fields: VectorStructPropertyUniquePtrAllocator,
    pub kind: PropertyKind,
    pub public_view: debug_helper::ObjectProperty,
    pub struct_fields_raw: VectorStructPropertyPtrAllocator,
}

impl ObjectProperty {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStructPropertyPtrAllocator::destroy(&raw mut (*this).struct_fields_raw);
        VectorStructPropertyUniquePtrAllocator::destroy_12(&raw mut (*this).struct_fields);
        PropertyBase::destroy(this as *mut PropertyBase);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for ObjectProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ObjectProperty::destroy(this) }
}

impl ObjectProperty {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *mut basic_string<i8>,
        type_: *mut basic_string<i8>,
        address: usize,
        num_values: usize,
        size: usize,
        struct_fields: *mut VectorStructPropertyUniquePtrAllocator,
        kind: PropertyKind,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_move(t.p(), name);
            PropertyBase::construct(this as *mut PropertyBase, t.live(), {
                <basic_string<i8>>::construct_move(t_2.p(), type_);
                t_2.live()
            });
        }
        (*this).address = address;
        (*this).num_values = num_values;
        (*this).size = size;
        (*this).struct_fields = VectorStructPropertyUniquePtrAllocator::new_move(struct_fields);
        (*this).kind = kind;
        (*this).struct_fields_raw = VectorStructPropertyPtrAllocator::new();
    }

    #[inline]
    pub unsafe fn get_public_view(this: *mut Self) -> *mut debug_helper::ObjectProperty {
        PropertyBase::set_fields_on_public_view(
            this as *mut PropertyBase,
            &raw mut (*this).public_view as *mut debug_helper::PropertyBase,
        );
        (*this).public_view.address = (*this).address;
        (*this).public_view.num_values = (*this).num_values;
        (*this).public_view.size = (*this).size;
        (*this).public_view.num_struct_fields =
            VectorStructPropertyUniquePtrAllocator::size(&raw const (*this).struct_fields);
        VectorStructPropertyPtrAllocator::clear(&raw mut (*this).struct_fields_raw);
        for property in rt::each(
            VectorStructPropertyUniquePtrAllocator::begin(&raw mut (*this).struct_fields).__i,
            VectorStructPropertyUniquePtrAllocator::end(&raw mut (*this).struct_fields).__i,
        ) {
            VectorStructPropertyPtrAllocator::push_back_move_move(
                &raw mut (*this).struct_fields_raw,
                StructProperty::get_public_view((*property).arrow()),
            );
        }
        (*this).public_view.struct_fields = VectorStructPropertyPtrAllocator::data(&raw mut (*this).struct_fields_raw);
        (*this).public_view.kind = (*this).kind;
        &raw mut (*this).public_view
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPropertiesResultExtended {
    pub base_: debug_helper::ObjectPropertiesResult,
    /// Back reference for cleanup.
    pub base: *mut ObjectPropertiesResult,
}

/// Internal version of API class v8::debug_helper::ObjectPropertiesResult.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPropertiesResult {
    pub type_check_result: TypeCheckResult,
    pub brief: basic_string<i8>,
    pub type_: basic_string<i8>,
    pub properties: VectorObjectPropertyUniquePtrAllocator,
    pub guessed_types: VectorStringAllocator,
    pub public_view: ObjectPropertiesResultExtended,
    pub properties_raw: VectorObjectPropertyPtrAllocator,
    pub guessed_types_raw: VectorStrAllocator,
}

impl ObjectPropertiesResult {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStrAllocator::destroy(&raw mut (*this).guessed_types_raw);
        VectorObjectPropertyPtrAllocator::destroy(&raw mut (*this).properties_raw);
        VectorStringAllocator::destroy_2(&raw mut (*this).guessed_types);
        VectorObjectPropertyUniquePtrAllocator::destroy_12(&raw mut (*this).properties);
        <basic_string<i8>>::destroy(&raw mut (*this).type_);
        <basic_string<i8>>::destroy(&raw mut (*this).brief);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for ObjectPropertiesResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ObjectPropertiesResult::destroy(this) }
}

impl ObjectPropertiesResult {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        type_check_result: TypeCheckResult,
        brief: *mut basic_string<i8>,
        type_: *mut basic_string<i8>,
    ) {
        (*this).type_check_result = type_check_result;
        <basic_string<i8>>::construct_copy(&raw mut (*this).brief, brief);
        <basic_string<i8>>::construct_copy(&raw mut (*this).type_, type_);
        (*this).properties = VectorObjectPropertyUniquePtrAllocator::new();
        (*this).guessed_types = VectorStringAllocator::new();
        (*this).properties_raw = VectorObjectPropertyPtrAllocator::new();
        (*this).guessed_types_raw = VectorStrAllocator::new();
    }

    #[inline]
    pub unsafe fn construct_with_properties(
        this: *mut Self,
        type_check_result: TypeCheckResult,
        brief: *mut basic_string<i8>,
        type_: *mut basic_string<i8>,
        properties: *mut VectorObjectPropertyUniquePtrAllocator,
        guessed_types: *mut VectorStringAllocator,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_copy(t.p(), brief);
            Self::construct(this, type_check_result, t.live(), {
                <basic_string<i8>>::construct_copy(t_2.p(), type_);
                t_2.live()
            });
        }
        VectorObjectPropertyUniquePtrAllocator::assign_move_object_property(&raw mut (*this).properties, properties);
        VectorStringAllocator::assign_move_move(&raw mut (*this).guessed_types, guessed_types);
    }

    #[inline]
    pub unsafe fn prepend(this: *mut Self, prefix: *const i8) {
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), prefix, &raw const (*this).brief);
            <basic_string<i8>>::assign_move(&raw mut (*this).brief, t.live());
        }
    }

    #[inline]
    pub unsafe fn get_public_view(this: *mut Self) -> *mut debug_helper::ObjectPropertiesResult {
        (*this).public_view.base_.type_check_result = (*this).type_check_result;
        (*this).public_view.base_.brief = <basic_string<i8>>::c_str(&raw const (*this).brief);
        (*this).public_view.base_.type_ = <basic_string<i8>>::c_str(&raw const (*this).type_);
        (*this).public_view.base_.num_properties =
            VectorObjectPropertyUniquePtrAllocator::size(&raw const (*this).properties);
        VectorObjectPropertyPtrAllocator::clear(&raw mut (*this).properties_raw);
        for property in rt::each(
            VectorObjectPropertyUniquePtrAllocator::begin(&raw mut (*this).properties).__i,
            VectorObjectPropertyUniquePtrAllocator::end(&raw mut (*this).properties).__i,
        ) {
            VectorObjectPropertyPtrAllocator::push_back_move_move(
                &raw mut (*this).properties_raw,
                ObjectProperty::get_public_view((*property).arrow()),
            );
        }
        (*this).public_view.base_.properties = VectorObjectPropertyPtrAllocator::data(&raw mut (*this).properties_raw);
        (*this).public_view.base_.num_guessed_types = VectorStringAllocator::size(&raw const (*this).guessed_types);
        VectorStrAllocator::clear(&raw mut (*this).guessed_types_raw);
        for guess in rt::each(
            VectorStringAllocator::begin(&raw mut (*this).guessed_types).__i,
            VectorStringAllocator::end(&raw mut (*this).guessed_types).__i,
        ) {
            VectorStrAllocator::push_back_move_move(
                &raw mut (*this).guessed_types_raw,
                <basic_string<i8>>::c_str(guess),
            );
        }
        (*this).public_view.base_.guessed_types = VectorStrAllocator::data(&raw mut (*this).guessed_types_raw);
        (*this).public_view.base = this;
        &raw mut (*this).public_view as *mut debug_helper::ObjectPropertiesResult
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameResultExtended {
    pub base_: debug_helper::StackFrameResult,
    /// Back reference for cleanup.
    pub base: *mut StackFrameResult,
}

/// Internal version of API class v8::debug_helper::StackFrameResult.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameResult {
    pub properties: VectorObjectPropertyUniquePtrAllocator,
    pub public_view: StackFrameResultExtended,
    pub properties_raw: VectorObjectPropertyPtrAllocator,
}

impl StackFrameResult {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorObjectPropertyPtrAllocator::destroy(&raw mut (*this).properties_raw);
        VectorObjectPropertyUniquePtrAllocator::destroy_12(&raw mut (*this).properties);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for StackFrameResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StackFrameResult::destroy(this) }
}

impl StackFrameResult {
    #[inline]
    pub unsafe fn construct(this: *mut Self, properties: *mut VectorObjectPropertyUniquePtrAllocator) {
        (*this).properties = VectorObjectPropertyUniquePtrAllocator::new();
        (*this).properties_raw = VectorObjectPropertyPtrAllocator::new();
        VectorObjectPropertyUniquePtrAllocator::assign_move_object_property(&raw mut (*this).properties, properties);
    }

    #[inline]
    pub unsafe fn get_public_view(this: *mut Self) -> *mut debug_helper::StackFrameResult {
        (*this).public_view.base_.num_properties =
            VectorObjectPropertyUniquePtrAllocator::size(&raw const (*this).properties);
        VectorObjectPropertyPtrAllocator::clear(&raw mut (*this).properties_raw);
        for property in rt::each(
            VectorObjectPropertyUniquePtrAllocator::begin(&raw mut (*this).properties).__i,
            VectorObjectPropertyUniquePtrAllocator::end(&raw mut (*this).properties).__i,
        ) {
            VectorObjectPropertyPtrAllocator::push_back_move_move(
                &raw mut (*this).properties_raw,
                ObjectProperty::get_public_view((*property).arrow()),
            );
        }
        (*this).public_view.base_.properties = VectorObjectPropertyPtrAllocator::data(&raw mut (*this).properties_raw);
        (*this).public_view.base = this;
        &raw mut (*this).public_view as *mut debug_helper::StackFrameResult
    }
}

/// Base class representing a V8 object in the debuggee's address space.
/// Subclasses for specific object types are generated by the Torque compiler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TqObject {
    pub vptr: *const rt::Table,
    pub address: usize,
}

impl TqObject {
    #[inline]
    pub unsafe fn new(address: usize) -> Self {
        Self { vptr: &raw const TQ_OBJECT_VTABLE.0.0.slots as *const rt::Table, address }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

pub static TQ_OBJECT_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal21debug_helper_internal8TqObjectE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TqObjectVtable {
    pub destroy: unsafe fn(*mut TqObject),
    pub delete: unsafe fn(*mut TqObject),
    pub get_properties: unsafe fn(
        *mut VectorObjectPropertyUniquePtrAllocator,
        *const TqObject,
        Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    ),
    pub get_name: unsafe fn(*const TqObject) -> *const i8,
    pub visit: unsafe fn(*const TqObject, *mut TqObjectVisitor),
    pub is_superclass_of: unsafe fn(*const TqObject, *const TqObject) -> bool,
}

pub static TQ_OBJECT_VTABLE: rt::Const<(rt::VTable<TqObjectVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TQ_OBJECT_TYPE_INFO.p(),
    slots: TqObjectVtable {
        destroy: TqObject::destroy,
        delete: |p0| unsafe {
            TqObject::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_properties: TqObject::get_properties,
        get_name: TqObject::get_name,
        visit: TqObject::visit,
        is_superclass_of: TqObject::is_superclass_of,
    },
},));

/// In ptr-compr builds, returns whether the address looks like a compressed
/// pointer (zero-extended from 32 bits). Otherwise returns false because no
/// pointers can be compressed.
pub unsafe fn is_pointer_compressed(address: usize) -> bool { address < PTR_COMPR_CAGE_RESERVATION_SIZE }

/// If the given address looks like a compressed pointer, returns a decompressed
/// representation of it. Otherwise returns the address unmodified.
pub unsafe fn ensure_decompressed(address: usize, any_uncompressed_ptr: usize) -> usize {
    if !true || !is_pointer_compressed(address) {
        return address;
    }
    let base = V8HeapCompressionSchemeImpl::<MainCage>::get_ptr_compr_cage_base_address(any_uncompressed_ptr);
    if base != V8HeapCompressionSchemeImpl::<MainCage>::base() {
        V8HeapCompressionSchemeImpl::<MainCage>::init_base(base);
    }
    // TODO(v8:11880): ExternalCodeCompressionScheme might be needed here for
    // decompressing Code pointers from external code space.
    V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(address as u32)
}

/// Converts the MemoryAccessResult from attempting to read an array's length
/// into the corresponding PropertyKind for the array.
pub unsafe fn get_array_kind(mem_result: MemoryAccessResult) -> PropertyKind {
    let indexed_field_kind: PropertyKind = match mem_result {
        MemoryAccessResult::Ok => PropertyKind::ArrayOfKnownSize,
        MemoryAccessResult::AddressNotValid => PropertyKind::ArrayOfUnknownSizeDueToInvalidMemory,
        _ => PropertyKind::ArrayOfUnknownSizeDueToValidButInaccessibleMemory,
    };
    indexed_field_kind
}

impl TqObject {
    pub unsafe fn get_properties(
        ret: *mut VectorObjectPropertyUniquePtrAllocator,
        this: *const Self,
        accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    ) {
        *ret = VectorObjectPropertyUniquePtrAllocator::new();
    }

    pub unsafe fn get_name(this: *const Self) -> *const i8 { c"v8::internal::Object".as_ptr() }

    pub unsafe fn visit(this: *const Self, visitor: *mut TqObjectVisitor) {
        ((**(visitor as *const *const TqObjectVisitorVtable)).visit_object)(visitor, this);
    }

    pub unsafe fn is_superclass_of(this: *const Self, other: *const Self) -> bool {
        ((**(this as *const *const TqObjectVtable)).get_name)(this)
            != ((**(other as *const *const TqObjectVtable)).get_name)(other)
    }
}
