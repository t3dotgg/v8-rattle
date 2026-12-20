// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/debug-helper-internal.cc, tools/debug_helper/debug-helper-internal.h

use crate::gen_::torque_generated::class_debug_readers::TqObjectVisitor;
use crate::include::v8_internal::PTR_COMPR_CAGE_RESERVATION_SIZE;
use crate::include::v8_maybe::Destroy;
use crate::lib::memory::{Delete, allocator};
use crate::lib::string::{add_str_copy, string};
use crate::lib::vector::{VectorObjectProperty, VectorStructProperty, vector};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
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
    pub name: string,
    pub type_: string,
}

impl PropertyBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).type_);
        string::destroy(&raw mut (*this).name);
    }

    #[inline]
    pub unsafe fn new(name: *mut string, type_: *mut string) -> Self {
        Self { name: string::new_copy(name), type_: string::new_copy(type_) }
    }

    #[inline]
    pub unsafe fn set_fields_on_public_view(this: *mut Self, public_view: *mut debug_helper::PropertyBase) {
        (*public_view).name = string::c_str(&raw const (*this).name);
        (*public_view).type_ = string::c_str(&raw const (*this).type_);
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

rt::forward!(StructProperty as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl StructProperty {
    #[inline]
    pub unsafe fn new(name: *mut string, type_: *mut string, offset: usize, num_bits: u8, shift_bits: u8) -> Self {
        Self {
            base: {
                PropertyBase::new(&mut rt::scoped(string::new_move(name)).0, &mut rt::scoped(string::new_move(type_)).0)
            },
            offset,
            num_bits,
            shift_bits,
            public_view: rt::room!(debug_helper::StructProperty),
        }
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
    pub struct_fields: VectorStructProperty,
    pub kind: PropertyKind,
    pub public_view: debug_helper::ObjectProperty,
    pub struct_fields_raw: vector<*mut debug_helper::StructProperty, allocator<*mut debug_helper::StructProperty>>,
}

impl ObjectProperty {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut debug_helper::StructProperty, allocator<*mut debug_helper::StructProperty>>::destroy(
            &raw mut (*this).struct_fields_raw,
        );
        VectorStructProperty::destroy_5(&raw mut (*this).struct_fields);
        PropertyBase::destroy(this as *mut PropertyBase);
    }
}

rt::forward!(ObjectProperty as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl ObjectProperty {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *mut string,
        type_: *mut string,
        address: usize,
        num_values: usize,
        size: usize,
        struct_fields: *mut VectorStructProperty,
        kind: PropertyKind,
    ) {
        *(this as *mut PropertyBase) = {
            PropertyBase::new(&mut rt::scoped(string::new_move(name)).0, &mut rt::scoped(string::new_move(type_)).0)
        };
        (*this).address = address;
        (*this).num_values = num_values;
        (*this).size = size;
        (*this).struct_fields = VectorStructProperty::new_move(struct_fields);
        (*this).kind = kind;
        (*this).struct_fields_raw =
            vector::<*mut debug_helper::StructProperty, allocator<*mut debug_helper::StructProperty>>::new();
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
        (*this).public_view.num_struct_fields = VectorStructProperty::size(&raw const (*this).struct_fields);
        vector::<*mut debug_helper::StructProperty, allocator<*mut debug_helper::StructProperty>>::clear(
            &raw mut (*this).struct_fields_raw,
        );
        for property in rt::each(
            VectorStructProperty::begin_mut(&raw mut (*this).struct_fields).__i,
            VectorStructProperty::end_mut(&raw mut (*this).struct_fields).__i,
        ) {
            vector::<*mut debug_helper::StructProperty, allocator<*mut debug_helper::StructProperty>>::push_back_move(
                &raw mut (*this).struct_fields_raw,
                StructProperty::get_public_view((*property).arrow()),
            );
        }
        (*this).public_view.struct_fields = vector::<
            *mut debug_helper::StructProperty,
            allocator<*mut debug_helper::StructProperty>,
        >::data_mut(&raw mut (*this).struct_fields_raw);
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
    pub brief: string,
    pub type_: string,
    pub properties: VectorObjectProperty,
    pub guessed_types: vector<string, allocator<string>>,
    pub public_view: ObjectPropertiesResultExtended,
    pub properties_raw: vector<*mut debug_helper::ObjectProperty, allocator<*mut debug_helper::ObjectProperty>>,
    pub guessed_types_raw: vector<*const i8, allocator<*const i8>>,
}

impl ObjectPropertiesResult {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*const i8, allocator<*const i8>>::destroy(&raw mut (*this).guessed_types_raw);
        vector::<*mut debug_helper::ObjectProperty, allocator<*mut debug_helper::ObjectProperty>>::destroy(
            &raw mut (*this).properties_raw,
        );
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).guessed_types);
        VectorObjectProperty::destroy_5(&raw mut (*this).properties);
        string::destroy(&raw mut (*this).type_);
        string::destroy(&raw mut (*this).brief);
    }
}

rt::forward!(ObjectPropertiesResult as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl ObjectPropertiesResult {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        type_check_result: TypeCheckResult,
        brief: *mut string,
        type_: *mut string,
    ) {
        (*this).type_check_result = type_check_result;
        (*this).brief = string::new_copy(brief);
        (*this).type_ = string::new_copy(type_);
        (*this).properties = VectorObjectProperty::new();
        (*this).guessed_types = vector::<string, allocator<string>>::new();
        (*this).properties_raw =
            vector::<*mut debug_helper::ObjectProperty, allocator<*mut debug_helper::ObjectProperty>>::new();
        (*this).guessed_types_raw = vector::<*const i8, allocator<*const i8>>::new();
    }

    #[inline]
    pub unsafe fn construct_with_properties(
        this: *mut Self,
        type_check_result: TypeCheckResult,
        brief: *mut string,
        type_: *mut string,
        properties: *mut VectorObjectProperty,
        guessed_types: *mut vector<string, allocator<string>>,
    ) {
        Self::construct(
            this,
            type_check_result,
            &mut rt::scoped(string::new_copy(brief)).0,
            &mut rt::scoped(string::new_copy(type_)).0,
        );
        VectorObjectProperty::assign_move_object_property(&raw mut (*this).properties, properties);
        vector::<string, allocator<string>>::assign_move_move(&raw mut (*this).guessed_types, guessed_types);
    }

    #[inline]
    pub unsafe fn prepend(this: *mut Self, prefix: *const i8) {
        {
            rt::temp!(t, string);
            add_str_copy(t.p(), prefix, &raw const (*this).brief);
            string::assign_move(&raw mut (*this).brief, t.live());
        }
    }

    #[inline]
    pub unsafe fn get_public_view(this: *mut Self) -> *mut debug_helper::ObjectPropertiesResult {
        (*this).public_view.base_.type_check_result = (*this).type_check_result;
        (*this).public_view.base_.brief = string::c_str(&raw const (*this).brief);
        (*this).public_view.base_.type_ = string::c_str(&raw const (*this).type_);
        (*this).public_view.base_.num_properties = VectorObjectProperty::size(&raw const (*this).properties);
        vector::<*mut debug_helper::ObjectProperty, allocator<*mut debug_helper::ObjectProperty>>::clear(
            &raw mut (*this).properties_raw,
        );
        for property in rt::each(
            VectorObjectProperty::begin_mut(&raw mut (*this).properties).__i,
            VectorObjectProperty::end_mut(&raw mut (*this).properties).__i,
        ) {
            vector::<*mut debug_helper::ObjectProperty, allocator<*mut debug_helper::ObjectProperty>>::push_back_move(
                &raw mut (*this).properties_raw,
                ObjectProperty::get_public_view((*property).arrow()),
            );
        }
        (*this).public_view.base_.properties = vector::<
            *mut debug_helper::ObjectProperty,
            allocator<*mut debug_helper::ObjectProperty>,
        >::data_mut(&raw mut (*this).properties_raw);
        (*this).public_view.base_.num_guessed_types =
            vector::<string, allocator<string>>::size(&raw const (*this).guessed_types);
        vector::<*const i8, allocator<*const i8>>::clear(&raw mut (*this).guessed_types_raw);
        for guess in rt::each(
            vector::<string, allocator<string>>::begin_mut(&raw mut (*this).guessed_types).__i,
            vector::<string, allocator<string>>::end_mut(&raw mut (*this).guessed_types).__i,
        ) {
            vector::<*const i8, allocator<*const i8>>::push_back_move(
                &raw mut (*this).guessed_types_raw,
                string::c_str(guess),
            );
        }
        (*this).public_view.base_.guessed_types =
            vector::<*const i8, allocator<*const i8>>::data_mut(&raw mut (*this).guessed_types_raw);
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
    pub properties: VectorObjectProperty,
    pub public_view: StackFrameResultExtended,
    pub properties_raw: vector<*mut debug_helper::ObjectProperty, allocator<*mut debug_helper::ObjectProperty>>,
}

impl StackFrameResult {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut debug_helper::ObjectProperty, allocator<*mut debug_helper::ObjectProperty>>::destroy(
            &raw mut (*this).properties_raw,
        );
        VectorObjectProperty::destroy_5(&raw mut (*this).properties);
    }
}

rt::forward!(StackFrameResult as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl StackFrameResult {
    #[inline]
    pub unsafe fn construct(this: *mut Self, properties: *mut VectorObjectProperty) {
        (*this).properties = VectorObjectProperty::new();
        (*this).properties_raw =
            vector::<*mut debug_helper::ObjectProperty, allocator<*mut debug_helper::ObjectProperty>>::new();
        VectorObjectProperty::assign_move_object_property(&raw mut (*this).properties, properties);
    }

    #[inline]
    pub unsafe fn get_public_view(this: *mut Self) -> *mut debug_helper::StackFrameResult {
        (*this).public_view.base_.num_properties = VectorObjectProperty::size(&raw const (*this).properties);
        vector::<*mut debug_helper::ObjectProperty, allocator<*mut debug_helper::ObjectProperty>>::clear(
            &raw mut (*this).properties_raw,
        );
        for property in rt::each(
            VectorObjectProperty::begin_mut(&raw mut (*this).properties).__i,
            VectorObjectProperty::end_mut(&raw mut (*this).properties).__i,
        ) {
            vector::<*mut debug_helper::ObjectProperty, allocator<*mut debug_helper::ObjectProperty>>::push_back_move(
                &raw mut (*this).properties_raw,
                ObjectProperty::get_public_view((*property).arrow()),
            );
        }
        (*this).public_view.base_.properties = vector::<
            *mut debug_helper::ObjectProperty,
            allocator<*mut debug_helper::ObjectProperty>,
        >::data_mut(&raw mut (*this).properties_raw);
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
    pub unsafe fn new(address: usize) -> Self { Self { vptr: rt::table!(TQ_OBJECT_VTABLE), address } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TqObjectVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn dyn_get_properties(
        ret: *mut VectorObjectProperty,
        this: *const Self,
        accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    ) {
        ((**(this as *const *const TqObjectVtable)).get_properties)(ret, this, accessor)
    }

    #[inline(always)]
    pub unsafe fn dyn_get_name(this: *const Self) -> *const i8 {
        ((**(this as *const *const TqObjectVtable)).get_name)(this)
    }

    #[inline(always)]
    pub unsafe fn dyn_visit(this: *const Self, visitor: *mut TqObjectVisitor) {
        ((**(this as *const *const TqObjectVtable)).visit)(this, visitor)
    }

    #[inline(always)]
    pub unsafe fn dyn_is_superclass_of(this: *const Self, other: *const Self) -> bool {
        ((**(this as *const *const TqObjectVtable)).is_superclass_of)(this, other)
    }
}

pub static TQ_OBJECT_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal21debug_helper_internal8TqObjectE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TqObjectVtable {
    pub destroy: unsafe fn(*mut TqObject),
    pub delete: unsafe fn(*mut TqObject),
    pub get_properties:
        unsafe fn(*mut VectorObjectProperty, *const TqObject, Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>),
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

rt::forward!(TqObject as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
    let base = V8HeapCompressionScheme::get_ptr_compr_cage_base_address(any_uncompressed_ptr);
    if base != V8HeapCompressionScheme::base() {
        V8HeapCompressionScheme::init_base(base);
    }
    // TODO(v8:11880): ExternalCodeCompressionScheme might be needed here for
    // decompressing Code pointers from external code space.
    V8HeapCompressionScheme::decompress_tagged(address as u32)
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
        ret: *mut VectorObjectProperty,
        this: *const Self,
        accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    ) {
        *ret = VectorObjectProperty::new();
    }

    pub unsafe fn get_name(this: *const Self) -> *const i8 { c"v8::internal::Object".as_ptr() }

    pub unsafe fn visit(this: *const Self, visitor: *mut TqObjectVisitor) {
        TqObjectVisitor::dyn_visit_object(visitor, this);
    }

    pub unsafe fn is_superclass_of(this: *const Self, other: *const Self) -> bool {
        Self::dyn_get_name(this) != Self::dyn_get_name(other)
    }
}
