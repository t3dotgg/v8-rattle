// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/debug-helper-internal.cc, tools/debug_helper/debug-helper-internal.h

use crate::gen_::torque_generated::class_debug_readers::TqObjectVisitor;
use crate::include::v8_internal::PTR_COMPR_CAGE_RESERVATION_SIZE;
use crate::lib::memory::allocator;
use crate::lib::string::{add_str_copy, string};
use crate::lib::vector::{VectorObjectProperty, VectorStructProperty, vector};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::tools::debug_helper::debug_helper;
use crate::tools::debug_helper::debug_helper::{MemoryAccessResult, PropertyKind, TypeCheckResult};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn destroy(&self) {
        self.type_.destroy();
        self.name.destroy();
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, type_: Ptr<string>) -> Self {
        Self { name: string::new_copy(name), type_: string::new_copy(type_) }
    }

    #[inline]
    pub unsafe fn set_fields_on_public_view(&self, public_view: Ptr<debug_helper::PropertyBase>) {
        public_view.m().name = self.name.c_str();
        public_view.m().type_ = self.type_.c_str();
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

rt::derives!(StructProperty, base: PropertyBase);

impl StructProperty {
    #[inline]
    pub unsafe fn destroy(&self) { PropertyBase::destroy(self); }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, type_: Ptr<string>, offset: usize, num_bits: u8, shift_bits: u8) -> Self {
        Self {
            base: {
                PropertyBase::new(
                    Ptr::to(&mut rt::scoped(string::new_move(name)).0),
                    Ptr::to(&mut rt::scoped(string::new_move(type_)).0),
                )
            },
            offset,
            num_bits,
            shift_bits,
            public_view: rt::room!(debug_helper::StructProperty),
        }
    }

    #[inline]
    pub unsafe fn get_public_view(&self) -> Ptr<debug_helper::StructProperty> {
        self.set_fields_on_public_view(self.public_view.p().cast());
        self.m().public_view.offset = self.offset;
        self.m().public_view.num_bits = self.num_bits;
        self.m().public_view.shift_bits = self.shift_bits;
        self.public_view.p()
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
    pub struct_fields_raw: vector<Ptr<debug_helper::StructProperty>, allocator<Ptr<debug_helper::StructProperty>>>,
}

rt::derives!(ObjectProperty, base: PropertyBase);

impl ObjectProperty {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.struct_fields_raw.destroy();
        self.struct_fields.destroy_2();
        PropertyBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        name: Ptr<string>,
        type_: Ptr<string>,
        address: usize,
        num_values: usize,
        size: usize,
        struct_fields: Ptr<VectorStructProperty>,
        kind: PropertyKind,
    ) {
        *self.p().cast::<PropertyBase>().m() = {
            PropertyBase::new(
                Ptr::to(&mut rt::scoped(string::new_move(name)).0),
                Ptr::to(&mut rt::scoped(string::new_move(type_)).0),
            )
        };
        self.m().address = address;
        self.m().num_values = num_values;
        self.m().size = size;
        self.m().struct_fields = VectorStructProperty::new_move(struct_fields);
        self.m().kind = kind;
        self.m().struct_fields_raw =
            vector::<Ptr<debug_helper::StructProperty>, allocator<Ptr<debug_helper::StructProperty>>>::new();
    }

    #[inline]
    pub unsafe fn get_public_view(&self) -> Ptr<debug_helper::ObjectProperty> {
        self.set_fields_on_public_view(self.public_view.p().cast());
        self.m().public_view.address = self.address;
        self.m().public_view.num_values = self.num_values;
        self.m().public_view.size = self.size;
        self.m().public_view.num_struct_fields = self.struct_fields.size();
        self.struct_fields_raw.clear();
        for property in rt::each(self.struct_fields.begin_mut().__i, self.struct_fields.end_mut().__i) {
            self.struct_fields_raw.push_back_move(property.get_public_view());
        }
        self.m().public_view.struct_fields = self.struct_fields_raw.data_mut();
        self.m().public_view.kind = self.kind;
        self.public_view.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPropertiesResultExtended {
    pub base_: debug_helper::ObjectPropertiesResult,
    /// Back reference for cleanup.
    pub base: Ptr<ObjectPropertiesResult>,
}

rt::derives!(ObjectPropertiesResultExtended, base_: debug_helper::ObjectPropertiesResult);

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
    pub properties_raw: vector<Ptr<debug_helper::ObjectProperty>, allocator<Ptr<debug_helper::ObjectProperty>>>,
    pub guessed_types_raw: vector<Ptr<i8>, allocator<Ptr<i8>>>,
}

impl ObjectPropertiesResult {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.guessed_types_raw.destroy();
        self.properties_raw.destroy();
        self.guessed_types.destroy_2();
        self.properties.destroy_2();
        self.type_.destroy();
        self.brief.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, type_check_result: TypeCheckResult, brief: Ptr<string>, type_: Ptr<string>) {
        self.m().type_check_result = type_check_result;
        self.m().brief = string::new_copy(brief);
        self.m().type_ = string::new_copy(type_);
        self.m().properties = VectorObjectProperty::new();
        self.m().guessed_types = vector::<string, allocator<string>>::new();
        self.m().properties_raw =
            vector::<Ptr<debug_helper::ObjectProperty>, allocator<Ptr<debug_helper::ObjectProperty>>>::new();
        self.m().guessed_types_raw = vector::<Ptr<i8>, allocator<Ptr<i8>>>::new();
    }

    #[inline]
    pub unsafe fn construct_with_properties(
        &self,
        type_check_result: TypeCheckResult,
        brief: Ptr<string>,
        type_: Ptr<string>,
        properties: Ptr<VectorObjectProperty>,
        guessed_types: Ptr<vector<string, allocator<string>>>,
    ) {
        self.construct(
            type_check_result,
            Ptr::to(&mut rt::scoped(string::new_copy(brief)).0),
            Ptr::to(&mut rt::scoped(string::new_copy(type_)).0),
        );
        self.properties.assign_move_move(properties);
        self.guessed_types.assign_move_move(guessed_types);
    }

    #[inline]
    pub unsafe fn prepend(&self, prefix: Ptr<i8>) {
        rt::object!(string, t = add_str_copy(prefix, self.brief.p()));
        self.brief.assign_move(t);
    }

    #[inline]
    pub unsafe fn get_public_view(&self) -> Ptr<debug_helper::ObjectPropertiesResult> {
        self.m().public_view.type_check_result = self.type_check_result;
        self.m().public_view.brief = self.brief.c_str();
        self.m().public_view.type_ = self.type_.c_str();
        self.m().public_view.num_properties = self.properties.size();
        self.properties_raw.clear();
        for property in rt::each(self.properties.begin_mut().__i, self.properties.end_mut().__i) {
            self.properties_raw.push_back_move(property.get_public_view());
        }
        self.m().public_view.properties = self.properties_raw.data_mut();
        self.m().public_view.num_guessed_types = self.guessed_types.size();
        self.guessed_types_raw.clear();
        for guess in rt::each(self.guessed_types.begin_mut().__i, self.guessed_types.end_mut().__i) {
            self.guessed_types_raw.push_back_move(guess.c_str());
        }
        self.m().public_view.guessed_types = self.guessed_types_raw.data_mut();
        self.m().public_view.base = self.p();
        self.public_view.p().cast()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameResultExtended {
    pub base_: debug_helper::StackFrameResult,
    /// Back reference for cleanup.
    pub base: Ptr<StackFrameResult>,
}

rt::derives!(StackFrameResultExtended, base_: debug_helper::StackFrameResult);

/// Internal version of API class v8::debug_helper::StackFrameResult.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameResult {
    pub properties: VectorObjectProperty,
    pub public_view: StackFrameResultExtended,
    pub properties_raw: vector<Ptr<debug_helper::ObjectProperty>, allocator<Ptr<debug_helper::ObjectProperty>>>,
}

impl StackFrameResult {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.properties_raw.destroy();
        self.properties.destroy_2();
    }

    #[inline]
    pub unsafe fn construct(&self, properties: Ptr<VectorObjectProperty>) {
        self.m().properties = VectorObjectProperty::new();
        self.m().properties_raw =
            vector::<Ptr<debug_helper::ObjectProperty>, allocator<Ptr<debug_helper::ObjectProperty>>>::new();
        self.properties.assign_move_move(properties);
    }

    #[inline]
    pub unsafe fn get_public_view(&self) -> Ptr<debug_helper::StackFrameResult> {
        self.m().public_view.num_properties = self.properties.size();
        self.properties_raw.clear();
        for property in rt::each(self.properties.begin_mut().__i, self.properties.end_mut().__i) {
            self.properties_raw.push_back_move(property.get_public_view());
        }
        self.m().public_view.properties = self.properties_raw.data_mut();
        self.m().public_view.base = self.p();
        self.public_view.p().cast()
    }
}

/// Base class representing a V8 object in the debuggee's address space.
/// Subclasses for specific object types are generated by the Torque compiler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TqObject {
    pub vptr: Ptr<rt::Table>,
    pub address: usize,
}

impl TqObject {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { vptr: Ptr::new(rt::table!(TQ_OBJECT_VTABLE)), address } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TqObjectVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn dyn_get_properties(
        &self,
        ret: Ptr<VectorObjectProperty>,
        accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    ) {
        ((*self.p().cast::<Ptr<TqObjectVtable>>()).get_properties)(ret.raw(), self.p().raw(), accessor)
    }

    #[inline(always)]
    pub unsafe fn dyn_get_name(&self) -> Ptr<i8> {
        Ptr::new(((*self.p().cast::<Ptr<TqObjectVtable>>()).get_name)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn dyn_visit(&self, visitor: Ptr<TqObjectVisitor>) {
        ((*self.p().cast::<Ptr<TqObjectVtable>>()).visit)(self.p().raw(), visitor.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_is_superclass_of(&self, other: Ptr<Self>) -> bool {
        ((*self.p().cast::<Ptr<TqObjectVtable>>()).is_superclass_of)(self.p().raw(), other.raw())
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
    type_info: TQ_OBJECT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: TqObjectVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_properties: |p0, p1, p2| unsafe { (*p1).get_properties(Ptr::new(p0), p2) },
        get_name: |p0| unsafe { (*p0).get_name().raw() as *const i8 },
        visit: |p0, p1| unsafe { (*p0).visit(Ptr::new(p1)) },
        is_superclass_of: |p0, p1| unsafe { (*p0).is_superclass_of(Ptr::new(p1)) },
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
        &self,
        ret: Ptr<VectorObjectProperty>,
        accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    ) {
        *ret.m() = VectorObjectProperty::new();
    }

    pub unsafe fn get_name(&self) -> Ptr<i8> { c"v8::internal::Object".p() }

    pub unsafe fn visit(&self, visitor: Ptr<TqObjectVisitor>) { visitor.dyn_visit_object(self.p()); }

    pub unsafe fn is_superclass_of(&self, other: Ptr<Self>) -> bool { self.dyn_get_name() != other.dyn_get_name() }
}
